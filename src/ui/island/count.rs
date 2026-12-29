//! Ada sayfasi: geri sayim ve odak (calis / mola) dongusu.

use super::Page;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::Weight;
use crate::timer::{Kind, Timer};
use crate::ui::center;

/// Tek tikla baslayan hazir sureler, dakika.
const READY: [u32; 6] = [1, 5, 10, 15, 30, 60];
const FOCUS: usize = 6;
// Sayarken
const TOGGLE: usize = 10;
const MORE: usize = 11;
const STOP: usize = 12;

const DARK: Rgba = Rgba(20, 16, 30, 1.0);

pub struct Count;

pub fn glyph(k: Kind) -> Icon {
    match k {
        Kind::Count => Icon::Timer,
        Kind::Focus => Icon::Target,
        Kind::Rest => Icon::Coffee,
    }
}

fn chip(r: Rect, n: usize) -> Rect {
    let w = (r.w - 14.0 - 8.0 - 5.0 * 7.0) / 6.0;
    Rect::new(r.x + 14.0 + n as f32 * (w + 7.0), r.y + 40.0, w, 32.0)
}

fn focus(r: Rect) -> Rect {
    Rect::new(r.x + 14.0, r.y + 82.0, r.w - 22.0, 34.0)
}

fn button(r: Rect, n: usize) -> Rect {
    Rect::new(r.x + 126.0 + n as f32 * 80.0, r.y + 74.0, 72.0, 34.0)
}

impl Page for Count {
    fn icon(&self) -> Icon {
        Icon::Timer
    }

    fn badge(&self, ctx: &Ctx) -> bool {
        ctx.state.timer.is_some()
    }

    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        if ctx.state.timer.is_some() {
            return (0..3).find(|n| button(r, *n).has(p)).map(|n| TOGGLE + n);
        }
        (0..6).find(|n| chip(r, *n).has(p)).or_else(|| focus(r).has(p).then_some(FOCUS))
    }

    fn click(&mut self, ctx: &Ctx, _: Rect, _: (f32, f32), spot: usize) -> Option<Action> {
        Some(match spot {
            TOGGLE => Action::TimerToggle,
            MORE => match ctx.state.timer {
                Some(Timer { kind: Kind::Count, .. }) => Action::TimerAdd(1),
                _ => Action::TimerSkip,
            },
            STOP => Action::TimerStop,
            FOCUS => Action::StartTimer(Kind::Focus, ctx.cfg.focus),
            n => Action::StartTimer(Kind::Count, *READY.get(n)?),
        })
    }

    fn rolls(&self, ctx: &Ctx) -> bool {
        ctx.state.timer.is_some()
    }
    fn wheel(&mut self, ctx: &Ctx, steps: i32) -> Option<Action> {
        ctx.state.timer.map(|_| Action::TimerAdd(steps))
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let accent = ctx.cfg.accent;
        let Some(t) = &ctx.state.timer else {
            c.label("Sayaç", r.x + 16.0, r.y + 23.0, 14.5, Weight::Bold, WHITE);
            c.label("dakikaya bas, başlasın", r.x + 66.0, r.y + 23.5, 12.0, Weight::Medium, WHITE.a(0.6));
            for (n, m) in READY.into_iter().enumerate() {
                let q = chip(r, n);
                c.fill(q, 12.0, WHITE.a(if hot == Some(n) { 0.2 } else { 0.1 }));
                center(c, &m.to_string(), q.cx(), q.cy(), 14.0, Weight::SemiBold, WHITE);
            }
            let q = focus(r);
            c.fill(q, 13.0, accent.a(if hot == Some(FOCUS) { 1.0 } else { 0.88 }));
            c.icon(Icon::Target, (q.x + 20.0, q.cy()), 16.0, DARK);
            c.label("Odak", q.x + 36.0, q.cy(), 13.5, Weight::Bold, DARK);
            let s = format!("{} dk çalış, {} dk mola", ctx.cfg.focus, ctx.cfg.rest);
            let l = c.text.line(&s, 12.0 * c.s, Weight::SemiBold);
            return c.draw(&l, q.x + q.w - 14.0 - l.width / c.s, q.cy(), DARK.a(0.8));
        };
        let on = t.running();
        let m = (r.x + 64.0, r.y + 64.0);
        c.ring(m, 45.0, 6.0, t.fraction(ctx.now), WHITE.a(0.14), if on { accent } else { WHITE.a(0.5) });
        let s = t.text(ctx.now);
        let size = if s.len() > 5 { 15.5 } else { 21.0 };
        let l = c.text.line_tabular(&s, size * c.s, Weight::Bold);
        c.draw(&l, m.0 - l.width / c.s / 2.0, m.1, WHITE.a(if on { 1.0 } else { 0.7 }));
        let (name, sub) = match t.kind {
            Kind::Count => ("Geri sayım", "tekerlekle 1 dk ekle, çıkar".to_string()),
            Kind::Focus => ("Odak", format!("{}. tur, sonra mola", t.round)),
            Kind::Rest => ("Mola", format!("sonra {}. tur", t.round + 1)),
        };
        let x = r.x + 128.0;
        c.icon(glyph(t.kind), (x + 7.0, r.y + 27.0), 16.0, accent);
        c.label(if on { name } else { "Duraklatıldı" }, x + 22.0, r.y + 27.0, 15.0, Weight::Bold, WHITE);
        c.label_fit(&sub, x, r.y + 48.0, 12.5, Weight::Medium, WHITE.a(0.64), r.w - 140.0);
        let more = if t.kind == Kind::Count { "+1 dk" } else { "Geç" };
        for n in 0..3 {
            let q = button(r, n);
            let over = hot == Some(TOGGLE + n);
            c.fill(q, 13.0, if n == 0 { accent.a(if over { 1.0 } else { 0.88 }) } else { WHITE.a(if over { 0.2 } else { 0.1 }) });
            match n {
                0 => c.icon(if on { Icon::Pause } else { Icon::Play }, (q.cx(), q.cy()), 17.0, DARK),
                1 => center(c, more, q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE),
                _ => center(c, "Bitir", q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE),
            }
        }
    }
}
