//! Ada sayfasi: calan sarki.

use super::Page;
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Media};
use crate::text::Weight;
use crate::ui::center;

const BARS: usize = 34;
const LEFT: f32 = 122.0;

const PREV: usize = 0;
const TOGGLE: usize = 1;
const NEXT: usize = 2;
const SEEK: usize = 3;

pub struct Music {
    key: String,
    bars: [f32; BARS],
}

fn key(m: &Option<Media>) -> String {
    m.as_ref().map(|m| format!("{}\n{}", m.title, m.artist)).unwrap_or_default()
}

fn time(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

fn track(r: Rect) -> Rect {
    Rect::new(r.x + LEFT, r.y + 60.0, r.w - LEFT - 14.0, 22.0)
}

fn button(r: Rect, n: usize) -> (f32, f32) {
    (r.x + LEFT + (r.w - LEFT - 14.0) / 2.0 + (n as f32 - 1.0) * 42.0, r.y + 102.0)
}

impl Music {
    pub fn new() -> Self {
        Self { key: "\0".into(), bars: [0.5; BARS] }
    }
}

impl Page for Music {
    fn icon(&self) -> Icon {
        Icon::Music
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let k = key(&ctx.state.media);
        if k == self.key {
            return false;
        }
        // Sarkiya ozgu, her seferinde ayni cikan dalga bicimi.
        let mut h = k.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        for (n, b) in self.bars.iter_mut().enumerate() {
            h ^= h << 13;
            h ^= h >> 7;
            h ^= h << 17;
            let wave = 0.5 + 0.5 * (n as f32 * 0.55).sin();
            *b = 0.2 + 0.8 * (0.45 * wave + 0.55 * ((h >> 40) as f32 / (1u64 << 24) as f32));
        }
        self.key = k;
        true
    }

    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        let m = ctx.state.media.as_ref()?;
        for n in [PREV, TOGGLE, NEXT] {
            let b = button(r, n);
            if (p.0 - b.0).abs() < 18.0 && (p.1 - b.1).abs() < 16.0 {
                return Some(n);
            }
        }
        (m.can_seek && m.dur > 0.5 && track(r).has(p)).then_some(SEEK)
    }

    fn click(&mut self, _: &Ctx, r: Rect, p: (f32, f32), spot: usize) -> Option<Action> {
        let t = track(r);
        Some(match spot {
            PREV => Action::MediaPrev,
            TOGGLE => Action::MediaToggle,
            NEXT => Action::MediaNext,
            _ => Action::MediaSeek(((p.0 - t.x) / t.w).clamp(0.0, 1.0)),
        })
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let Some(m) = &ctx.state.media else {
            c.icon(Icon::Music, (r.cx(), r.y + 52.0), 26.0, WHITE.a(0.5));
            return center(c, "Şu an çalan bir şey yok", r.cx(), r.y + 84.0, 13.0, Weight::Medium, WHITE.a(0.66));
        };
        art(c, m, Rect::new(r.x + 14.0, r.y + 14.0, 94.0, 100.0), 14.0);
        let x = r.x + LEFT;
        let w = r.w - LEFT - 14.0;
        c.label_fit(&m.title, x, r.y + 24.0, 16.0, Weight::Bold, WHITE, w);
        let by = if m.artist.is_empty() { "Bilinmeyen sanatçı" } else { &m.artist };
        c.label_fit(by, x, r.y + 44.0, 13.0, Weight::Medium, WHITE.a(0.66), w);

        let t = track(r);
        let f = m.fraction(ctx.now);
        let step = t.w / BARS as f32;
        for (n, h) in self.bars.iter().enumerate() {
            let bh = 4.0 + 14.0 * h;
            let q = Rect::new(t.x + n as f32 * step, t.cy() - bh / 2.0, (step - 2.6).max(1.5), bh);
            let done = ((f * BARS as f32) - n as f32).clamp(0.0, 1.0);
            c.fill(q, 2.0, WHITE.a(0.24));
            if done > 0.0 {
                c.fill(q, 2.0, ctx.cfg.accent.a(done));
            }
        }
        let ink = WHITE.a(0.62);
        let size = 11.5 * c.s;
        let y = r.y + 102.0;
        let a = c.text.line_tabular(&time(m.position(ctx.now)), size, Weight::SemiBold);
        c.draw(&a, x, y, ink);
        if m.dur > 0.5 {
            let b = c.text.line_tabular(&time(m.dur), size, Weight::SemiBold);
            c.draw(&b, x + w - b.width / c.s, y, ink);
        }
        for (n, i) in [Icon::Prev, if m.playing { Icon::Pause } else { Icon::Play }, Icon::Next].into_iter().enumerate() {
            let p = button(r, n);
            if hot == Some(n) {
                c.fill(Rect::new(p.0 - 15.0, p.1 - 15.0, 30.0, 30.0), 15.0, WHITE.a(0.15));
            }
            c.icon(i, p, if n == TOGGLE { 21.0 } else { 17.0 }, WHITE.a(0.95));
        }
    }
}

pub fn art(c: &mut Canvas, m: &Media, q: Rect, radius: f32) {
    match &m.art {
        Some(a) => c.image(a.as_ref().as_ref(), q, radius),
        None => {
            c.fill_gradient(q, radius, WHITE.a(0.26), WHITE.a(0.10));
            c.icon(Icon::Music, (q.cx(), q.cy()), q.w * 0.5, WHITE.a(0.9));
        }
    }
}
