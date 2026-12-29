//! Dock stili ve fare oku: karta bas, hemen uygulansin.

use super::{center, corner, mark, panel_glass, quick, squeeze, Button, Key, Spot, Surface, PAD};
use crate::config::Shape;
use crate::gfx::{Canvas, Rect, Rgba, BLACK, WHITE};
use crate::icons::Icon;
use crate::pointer::{self, Role};
use crate::state::{Action, Ctx};
use crate::text::Weight;
use tiny_skia::Pixmap;

const W: f32 = 372.0;
const IN: f32 = 14.0;
const HEAD: f32 = 42.0;
const GAP: f32 = 8.0;
const DOCK: f32 = 78.0;
const ARROW: f32 = 78.0;
const SECOND: f32 = HEAD + 2.0 * (DOCK + GAP) + 32.0;
const H: f32 = SECOND + 2.0 * (ARROW + GAP) + 40.0 + IN;
/// Ok boyu, yuzde
pub const SIZE: (f32, f32) = (100.0, 250.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Dock(usize),
    Arrow(usize),
    Size(f32),
}

pub struct Style {
    mouse: Option<(f32, f32)>,
    grab: Option<f32>,
    /// Her stil icin ok, el ve yazi oku
    shots: Vec<Vec<Pixmap>>,
}

impl Style {
    pub fn new(ctx: &Ctx) -> Self {
        let px = (26.0 * ctx.scale).round().max(16.0) as u32;
        let one = |key: &str| {
            let k = pointer::paint(key, ctx.cfg.accent)?;
            Some([Role::Arrow, Role::Hand, Role::Text].iter().filter_map(|r| pointer::draw(*r, &k, px, 0.0).map(|d| d.0)).collect())
        };
        Self { mouse: None, grab: None, shots: pointer::ALL.iter().map(|s| one(s.0).unwrap_or_default()).collect() }
    }
    fn panel() -> Rect {
        Rect::new(PAD, 6.0, W, H)
    }
    fn dock(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN - 2.0 * GAP) / 3.0;
        Rect::new(r.x + IN + (n % 3) as f32 * (w + GAP), r.y + HEAD + (n / 3) as f32 * (DOCK + GAP), w, DOCK)
    }
    fn arrow(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN - 3.0 * GAP) / 4.0;
        Rect::new(r.x + IN + (n % 4) as f32 * (w + GAP), r.y + SECOND + (n / 4) as f32 * (ARROW + GAP), w, ARROW)
    }
    fn slider() -> Rect {
        let r = Self::panel();
        Rect::new(r.x + IN, r.y + SECOND + 2.0 * (ARROW + GAP), W - 2.0 * IN, 40.0)
    }
    fn size(x: f32) -> f32 {
        (SIZE.0 + quick::value(Self::slider(), x) * (SIZE.1 - SIZE.0)).round()
    }
    fn hit(p: (f32, f32)) -> Option<Hit> {
        if let Some(n) = (0..Shape::ALL.len()).find(|n| Self::dock(*n).has(p)) {
            return Some(Hit::Dock(n));
        }
        if let Some(n) = (0..pointer::ALL.len()).find(|n| Self::arrow(*n).has(p)) {
            return Some(Hit::Arrow(n));
        }
        Self::slider().has(p).then(|| Hit::Size(Self::size(p.0)))
    }
}

/// Stilin kucuk resmi
fn mini(c: &mut Canvas, q: Rect, s: Shape, accent: Rgba) {
    let r = Rect::new(q.cx() - 43.0, q.y + 17.0, 86.0, 24.0);
    let dots: Vec<f32> = (0..5).map(|n| r.x + 7.0 + n as f32 * 15.2).collect();
    match s {
        Shape::Glass => {
            c.fill(r, 8.0, WHITE.a(0.20));
            c.outline(r, 8.0, 1.0, WHITE.a(0.35));
        }
        Shape::Black => c.fill(r, 8.0, Rgba(6, 6, 9, 1.0)),
        Shape::Islands => {
            for (a, b) in [(0, 1), (2, 4)] {
                let q = Rect::new(dots[a] - 1.0, r.y, dots[b] - dots[a] + 13.0, r.h);
                c.fill(q, 8.0, WHITE.a(0.20));
                c.outline(q, 8.0, 1.0, WHITE.a(0.35));
            }
        }
        Shape::Bubbles => dots.iter().for_each(|x| c.fill(Rect::new(x - 1.9, r.y + 5.0, 14.8, 14.8), 7.4, WHITE.a(0.24))),
        Shape::Neon => {
            c.glow((r.cx(), r.cy()), 46.0, accent.a(0.30));
            c.fill(r, 8.0, Rgba(10, 9, 16, 1.0));
            c.outline(r, 8.0, 1.6, accent);
        }
        Shape::Bare => {}
    }
    for (n, x) in dots.iter().enumerate() {
        let d = if s == Shape::Bubbles { 7.0 } else { 10.0 };
        let col = if n == 2 { accent } else { WHITE.a(0.72) };
        let col = if matches!(s, Shape::Black | Shape::Neon) { col } else { c.ink(col) };
        c.fill(Rect::new(x + 5.5 - d / 2.0, r.cy() + 0.4 - d / 2.0, d, d), 3.2, col);
    }
}

impl Surface for Style {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, H + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, H + 30.0)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let key = |h: Option<Hit>| if let Some(Hit::Size(_)) = h { Some(Hit::Size(0.0)) } else { h };
        let old = key(self.mouse.and_then(Self::hit));
        self.mouse = p;
        old != key(p.and_then(Self::hit))
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::Back)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&Self::hit(p))
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        let cards = (0..Shape::ALL.len()).map(Self::dock).chain((0..pointer::ALL.len()).map(Self::arrow)).map(Spot::button);
        cards.chain([Spot::slide(Self::slider())]).collect()
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        matches!(Self::hit(p), Some(Hit::Size(_))).then(|| Action::SetArrowSize((ctx.cfg.arrow_size as i32 + steps * 10).clamp(SIZE.0 as i32, SIZE.1 as i32) as u32))
    }
    fn press(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = if let Some(Hit::Size(v)) = Self::hit(p) { Some(v) } else { None };
        None
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        if self.grab.is_some() {
            self.grab = Some(Self::size(p.0));
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.grab.is_some()
    }
    fn cancel(&mut self, _: &Ctx) {
        self.grab = None;
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let at = Self::panel();
        if super::backs(ctx, at, at.y + 22.0, p, b) {
            return Some(Action::Back);
        }
        if let Some(v) = self.grab.take() {
            return Some(Action::SetArrowSize(v as u32));
        }
        match Self::hit(p).filter(|_| b == Button::Left)? {
            Hit::Dock(n) => Some(Action::SetDock(Shape::ALL[n].0)),
            Hit::Arrow(n) => Some(Action::SetArrow(pointer::ALL[n].0)),
            Hit::Size(_) => None,
        }
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(Self::hit);
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 22.0, self.mouse);
        c.label("Dock stili", r.x + IN + 4.0 + back, r.y + 22.0, 15.0, Weight::Bold, WHITE);
        let card = |c: &mut Canvas, q: Rect, on: bool, over: bool, name: &str| {
            c.fill(q, 14.0, if on { accent.a(0.28) } else { WHITE.a(if over { 0.14 } else { 0.07 }) });
            if on {
                c.outline(q.inset(0.8), 13.2, 1.6, accent);
            }
            center(c, name, q.cx(), q.y + q.h - 14.0, 12.0, Weight::SemiBold, WHITE.a(if on { 1.0 } else { 0.86 }));
        };
        for (n, (s, _, name)) in Shape::ALL.into_iter().enumerate() {
            let q = Self::dock(n);
            card(c, q, ctx.cfg.dock_shape == s, hot == Some(Hit::Dock(n)), name);
            mini(c, q, s, accent);
        }
        c.label("Fare oku", r.x + IN + 4.0, r.y + SECOND - 16.0, 15.0, Weight::Bold, WHITE);
        for (n, (key, name)) in pointer::ALL.into_iter().enumerate() {
            let q = Self::arrow(n);
            let on = ctx.cfg.arrow == key || (n == 0 && pointer::ALL.iter().all(|a| a.0 != ctx.cfg.arrow));
            card(c, q, on, hot == Some(Hit::Arrow(n)), name);
            let shots = &self.shots[n];
            if shots.is_empty() {
                c.icon(Icon::Windows, (q.cx(), q.y + 31.0), 24.0, WHITE.a(0.85));
            } else {
                // Koyu ve acik oklar ayni zeminde gorunsun.
                c.fill_gradient(Rect::new(q.x + 6.0, q.y + 7.0, q.w - 12.0, 43.0), 9.0, Rgba(150, 152, 176, 0.55), Rgba(96, 98, 124, 0.55));
                for (k, m) in shots.iter().enumerate() {
                    let d = m.width() as f32 / c.s;
                    c.image(m.as_ref(), Rect::new(q.cx() + (k as f32 - 1.0) * 23.0 - d / 2.0, q.y + 28.5 - d / 2.0, d, d), 0.0);
                }
            }
        }
        let v = self.grab.unwrap_or(ctx.cfg.arrow_size as f32);
        let q = Self::slider();
        let on = ctx.cfg.arrow != "yok";
        let f = (v - SIZE.0) / (SIZE.1 - SIZE.0);
        c.fill(q, 14.0, WHITE.a(0.08));
        c.fill(Rect::new(q.x, q.y, (16.0 + (q.w - 16.0) * f).max(34.0), q.h), 14.0, accent.a(if on { 1.0 } else { 0.35 }));
        c.icon(Icon::Click, (q.x + 17.5, q.cy()), 15.0, BLACK.a(0.8));
        c.label("Ok boyu", q.x + 42.0, q.cy(), 12.5, Weight::SemiBold, if f > 0.28 { BLACK.a(0.85) } else { WHITE });
        let l = c.text.line_tabular(&format!("%{v:.0}"), 12.5 * c.s, Weight::Bold);
        c.draw(&l, q.x + q.w - 14.0 - l.width / c.s, q.cy(), if f > 0.95 { BLACK.a(0.85) } else { WHITE });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kart_ve_boy() {
        let c = Ctx::empty((1920.0, 1080.0));
        let mut s = Style::new(&c);
        assert_eq!(s.shots.iter().filter(|v| v.len() == 3).count(), pointer::ALL.len() - 1);
        let at = |q: Rect| (q.cx(), q.cy());
        assert_eq!(s.click(&c, at(Style::dock(4)), Button::Left), Some(Action::SetDock(Shape::Neon)));
        assert_eq!(s.click(&c, at(Style::arrow(3)), Button::Left), Some(Action::SetArrow("tema")));
        s.press(&c, at(Style::slider()));
        s.drag(&c, (9999.0, 0.0));
        assert_eq!(s.click(&c, (0.0, 0.0), Button::Left), Some(Action::SetArrowSize(250)));
    }
}
