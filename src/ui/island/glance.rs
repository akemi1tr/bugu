//! Ada sayfasi: gunun ozeti. Tarih, hava, sistem ve sayac tek bakista; her kutu kendi yerini acar.

use super::Page;
use crate::date;
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel};
use crate::text::Weight;
use crate::timer::Kind;
use crate::ui::quick::RED;
use crate::weather;

pub struct Glance;

/// 0 tarih, 1 hava, 2 sistem, 3 sayac
fn cell(r: Rect, n: usize) -> Rect {
    let (w, h) = ((r.w - 12.0 - 6.0 - 8.0) / 2.0, 53.0);
    Rect::new(r.x + 12.0 + (n % 2) as f32 * (w + 8.0), r.y + 7.0 + (n / 2) as f32 * (h + 8.0), w, h)
}

impl Page for Glance {
    fn icon(&self) -> Icon {
        Icon::Home
    }
    fn vitals(&self) -> bool {
        true
    }
    fn spot(&self, _: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        (0..4).find(|n| cell(r, *n).has(p))
    }
    fn click(&mut self, ctx: &Ctx, _: Rect, _: (f32, f32), spot: usize) -> Option<Action> {
        Some(match spot {
            0 | 1 => Action::Panel(Panel::Calendar),
            2 => Action::Panel(Panel::System),
            _ if ctx.state.timer.is_some() => Action::TimerToggle,
            _ => Action::StartTimer(Kind::Focus, ctx.cfg.focus),
        })
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        for n in 0..4 {
            c.fill(cell(r, n), 14.0, WHITE.a(if hot == Some(n) { 0.15 } else { 0.08 }));
        }
        let t = &s.clock;
        let q = cell(r, 0);
        let l = c.text.line_tabular(&t.day.to_string(), 30.0 * c.s, Weight::Bold);
        c.draw(&l, q.x + 13.0, q.cy(), WHITE);
        let x = q.x + 21.0 + l.width / c.s;
        c.label_fit(date::DAYS[t.monday() as usize], x, q.y + 19.0, 13.0, Weight::Bold, accent, q.x + q.w - 8.0 - x);
        // Alt satir: tatil, yoksa ay
        let sub = date::holiday(t.year as i32, t.month, t.day).map(String::from).unwrap_or_else(|| format!("{} {}", date::month(t.month), t.year));
        c.label_fit(&sub, x, q.y + 35.0, 11.5, Weight::Medium, WHITE.a(0.68), q.x + q.w - 8.0 - x);

        let q = cell(r, 1);
        match &s.weather {
            Some(w) => {
                let (i, k) = weather::look(w.code, w.day);
                c.icon(i, (q.x + 26.0, q.cy()), 30.0, k);
                let l = c.text.line(&weather::degrees(w.temp), 21.0 * c.s, Weight::Bold);
                c.draw(&l, q.x + 48.0, q.cy(), WHITE);
                let x = q.x + 56.0 + l.width / c.s;
                let max = q.x + q.w - 8.0 - x;
                c.label_fit(weather::describe(w.code), x, q.y + 19.0, 11.5, Weight::SemiBold, WHITE, max);
                if let Some(d) = w.days.first() {
                    c.label_fit(&format!("{} / {}", weather::degrees(d.hi), weather::degrees(d.lo)), x, q.y + 35.0, 11.5, Weight::Medium, WHITE.a(0.62), max);
                }
            }
            None => {
                c.icon(Icon::CloudSun, (q.x + 26.0, q.cy()), 24.0, WHITE.a(0.6));
                let t = if ctx.cfg.city.is_none() { "Şehrini seç" } else { "Bakılıyor…" };
                c.label_fit(t, q.x + 48.0, q.cy(), 12.5, Weight::SemiBold, WHITE.a(0.8), q.w - 56.0);
            }
        }

        let q = cell(r, 2);
        for (n, (name, f)) in [("CPU", s.vitals.cpu), ("RAM", s.vitals.mem)].into_iter().enumerate() {
            let y = q.y + 18.0 + n as f32 * 18.0;
            c.label(name, q.x + 13.0, y, 11.0, Weight::Bold, WHITE.a(0.66));
            let b = Rect::new(q.x + 45.0, y - 2.5, q.w - 90.0, 5.0);
            c.fill(b, 2.5, WHITE.a(0.16));
            c.fill(Rect { w: (b.w * f).max(5.0), ..b }, 2.5, if f > 0.88 { RED } else { accent });
            let l = c.text.line_tabular(&format!("%{:.0}", f * 100.0), 11.5 * c.s, Weight::Bold);
            c.draw(&l, q.x + q.w - 11.0 - l.width / c.s, y, WHITE);
        }

        let q = cell(r, 3);
        let m = (q.x + 27.0, q.cy());
        let (f, icon, head, sub) = match &s.timer {
            Some(t) => {
                let name = match t.kind {
                    Kind::Count => "Geri sayım",
                    Kind::Focus => "Odak",
                    Kind::Rest => "Mola",
                };
                (t.fraction(ctx.now), if t.running() { Icon::Pause } else { Icon::Play }, t.text(ctx.now), name.to_string())
            }
            None => (0.0, Icon::Play, "Odak".to_string(), format!("{} dk çalış", ctx.cfg.focus)),
        };
        c.ring(m, 16.0, 3.2, f, WHITE.a(0.18), accent);
        c.icon(icon, m, 12.0, WHITE);
        let l = c.text.line_tabular(&head, 15.0 * c.s, Weight::Bold);
        c.draw(&l, q.x + 54.0, q.y + 19.0, WHITE);
        c.label_fit(&sub, q.x + 54.0, q.y + 36.0, 11.5, Weight::Medium, WHITE.a(0.62), q.w - 62.0);
    }
}
