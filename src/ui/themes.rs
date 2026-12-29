//! Hazir temalar: bir karta bas, butun ekran yumusakca o renge gecsin.

use super::decor::{Kind, Style};
use super::{center, corner, mark, panel_glass, quick, squeeze, Button, Key, Spot, Surface, PAD};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::Weight;
use crate::theme::{self, Look, ALL, WALLPAPER};

const W: f32 = 340.0;
const IN: f32 = 14.0;
const HEAD: f32 = 40.0;
const CARD: f32 = 72.0;
const GAP: f32 = 10.0;
const COUNT: usize = ALL.len() + 1;
const ROWS: f32 = 5.0;
const H: f32 = HEAD + ROWS * (CARD + GAP) + 3.0 * 40.0 + 2.0 * GAP + IN;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Card(usize),
    Clear(f32),
    Island,
    /// Sus: onceki (-1) ya da sonraki (1)
    Decor(i32),
}

/// Suslerin sirasi: mevsim, tek tek hepsi, yok.
fn turn(now: Style, by: i32) -> Style {
    let all: Vec<Style> = [Style::Auto].into_iter().chain(Kind::ALL.iter().map(|k| Style::Only(k.0))).chain([Style::Off]).collect();
    let n = all.iter().position(|s| *s == now).unwrap_or(0) as i32;
    all[(n + by).rem_euclid(all.len() as i32) as usize]
}

pub struct Themes {
    mouse: Option<(f32, f32)>,
    grab: bool,
}

impl Themes {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, grab: false }
    }
    fn panel() -> Rect {
        Rect::new(PAD, 6.0, W, H)
    }
    fn card(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN - GAP) / 2.0;
        Rect::new(r.x + IN + (n % 2) as f32 * (w + GAP), r.y + HEAD + (n / 2) as f32 * (CARD + GAP), w, CARD)
    }
    fn line(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + IN, r.y + HEAD + ROWS * (CARD + GAP) + n as f32 * (40.0 + GAP), W - 2.0 * IN, 40.0)
    }
    /// Kaydiricinin yeri 0..1, saydamlik 0..0.9
    fn clear_at(r: Rect, x: f32) -> f32 {
        quick::value(Self::line(r, 0), x) * 0.9
    }
    fn hit(p: (f32, f32)) -> Option<Hit> {
        let r = Self::panel();
        if let Some(n) = (0..COUNT).find(|n| Self::card(r, *n).has(p)) {
            return Some(Hit::Card(n));
        }
        if Self::line(r, 0).has(p) {
            return Some(Hit::Clear(Self::clear_at(r, p.0)));
        }
        let q = Self::line(r, 2);
        if q.has(p) {
            return Some(Hit::Decor(if p.0 < q.x + 44.0 { -1 } else { 1 }));
        }
        Self::line(r, 1).has(p).then_some(Hit::Island)
    }
    fn look(ctx: &Ctx, n: usize) -> (&'static str, Look) {
        match ALL.get(n) {
            Some(t) => (t.name, t.look),
            None => (WALLPAPER, Look::from_wallpaper(ctx.back.hue, ALL[0].look)),
        }
    }
}

/// Kucuk masaustu resmi: ustte ada, altta dock, temanin kendi renkleriyle.
fn mini(c: &mut Canvas, q: Rect, l: &Look, mac: bool) {
    let dark = Rgba(l.tint.0, l.tint.1, l.tint.2, 1.0);
    let top = theme::mix(dark, l.accent, 0.62);
    c.fill_gradient(q, 12.0, top, theme::mix(dark, l.accent, 0.10));
    let glass = dark.a(0.30 + l.tint.3 * 0.7);
    let isl = Rect::new(q.cx() - 19.0, q.y + if mac { 0.0 } else { 6.0 }, 38.0, 9.0);
    c.fill(isl, 4.5, if mac { Rgba(0, 0, 0, 1.0) } else { glass });
    c.fill(Rect::new(q.x + q.w - 37.0, q.y + 6.0, 31.0, 9.0), 4.5, glass);
    c.fill(Rect::new(q.x + 6.0, q.y + 6.0, 24.0, 9.0), 4.5, glass);
    let dock = Rect::new(q.cx() - 39.0, q.y + q.h - 19.0, 78.0, 14.0);
    c.fill(dock, 6.0, glass);
    for i in 0..6 {
        let col = if i == 2 { l.accent } else { WHITE.a(0.55) };
        c.fill(Rect::new(dock.x + 6.0 + i as f32 * 11.6, dock.y + 3.0, 8.0, 8.0), 2.6, col);
    }
}

impl Surface for Themes {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        corner(ctx, w, H + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let key = |h: Option<Hit>| if let Some(Hit::Clear(_)) = h { Some(Hit::Clear(0.0)) } else { h };
        let was = key(self.mouse.and_then(Self::hit));
        self.mouse = p;
        was != key(p.and_then(Self::hit))
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::Back)
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, H + 30.0)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&Self::hit(p))
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        let r = Self::panel();
        let mut v: Vec<Spot> = (0..COUNT).map(|n| Spot::button(Self::card(r, n))).collect();
        let q = Self::line(r, 2);
        let end = |x: f32| Spot::button(Rect::new(x, q.y, 40.0, q.h));
        v.extend([Spot::slide(Self::line(r, 0)), Spot::button(Self::line(r, 1)), end(q.x), end(q.x + q.w - 40.0)]);
        v
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        if let Some(Hit::Decor(_)) = Self::hit(p) {
            return Some(Action::SetDecor(turn(ctx.cfg.decor, -steps.signum())));
        }
        matches!(Self::hit(p), Some(Hit::Clear(_)))
            .then(|| Action::SetClear((ctx.cfg.clear + steps as f32 * 0.03).clamp(0.0, 0.9), true))
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = matches!(Self::hit(p), Some(Hit::Clear(_)));
        self.drag(ctx, p)
    }
    fn moved(&mut self) -> bool {
        self.grab
    }
    fn cancel(&mut self, _: &Ctx) {
        self.grab = false;
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab.then(|| Action::SetClear(Self::clear_at(Self::panel(), p.0), false))
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let at = Self::panel();
        if super::backs(ctx, at, at.y + 21.0, p, b) {
            return Some(Action::Back);
        }
        if std::mem::take(&mut self.grab) {
            return Some(Action::SetClear(Self::clear_at(Self::panel(), p.0), true));
        }
        if b != Button::Left {
            return None;
        }
        match Self::hit(p)? {
            Hit::Card(n) if n < ALL.len() => Some(Action::SetLook(Self::look(ctx, n).1)),
            Hit::Card(_) => Some(Action::WallpaperColors),
            Hit::Island => Some(Action::ToggleIsland),
            Hit::Decor(n) => Some(Action::SetDecor(turn(ctx.cfg.decor, n))),
            Hit::Clear(_) => None,
        }
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        let hot = self.mouse.and_then(Self::hit);
        let now = theme::current(&ctx.cfg);
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 21.0, self.mouse);
        c.label("Temalar", r.x + IN + 4.0 + back, r.y + 21.0, 15.0, Weight::Bold, WHITE);
        for n in 0..COUNT {
            let q = Self::card(r, n);
            let (name, l) = Self::look(ctx, n);
            let on = now == name;
            if on {
                c.fill(q, 16.0, ctx.cfg.accent.a(0.30));
            } else if hot == Some(Hit::Card(n)) {
                c.fill(q, 16.0, WHITE.a(0.15));
            } else {
                c.fill(q, 16.0, WHITE.a(0.06));
            }
            c.on_dark(|c| mini(c, Rect::new(q.x + 5.0, q.y + 5.0, q.w - 10.0, 42.0), &l, ctx.cfg.mac_island));
            let y = q.y + 59.5;
            c.label_fit(name, q.x + 11.0, y, 12.5, Weight::SemiBold, WHITE.a(if on { 1.0 } else { 0.86 }), q.w - 38.0);
            if on {
                c.icon(Icon::Check, (q.x + q.w - 16.0, y), 13.0, ctx.cfg.accent);
            }
        }
        quick::slider(c, Self::line(r, 0), Icon::Drop, "Saydamlık", ctx.cfg.clear / 0.9, ctx.cfg.accent);
        let q = Self::line(r, 1);
        let mac = ctx.cfg.mac_island;
        c.fill(q, 14.0, WHITE.a(if hot == Some(Hit::Island) { 0.14 } else { 0.08 }));
        let half = (q.w - 6.0) / 2.0;
        c.fill(Rect::new(q.x + 3.0 + if mac { 0.0 } else { half }, q.y + 3.0, half, q.h - 6.0), 11.5, WHITE.a(0.16));
        center(c, "Siyah ada", q.x + 3.0 + half * 0.5, q.cy(), 12.5, Weight::SemiBold, WHITE.a(if mac { 1.0 } else { 0.6 }));
        center(c, "Cam ada", q.x + 3.0 + half * 1.5, q.cy(), 12.5, Weight::SemiBold, WHITE.a(if mac { 0.6 } else { 1.0 }));
        let q = Self::line(r, 2);
        c.fill(q, 14.0, WHITE.a(0.08));
        for (n, i, x) in [(-1, Icon::CaretLeft, q.x + 20.0), (1, Icon::CaretRight, q.x + q.w - 20.0)] {
            if hot == Some(Hit::Decor(n)) {
                c.fill(Rect::new(x - 15.0, q.cy() - 15.0, 30.0, 30.0), 11.0, WHITE.a(0.14));
            }
            c.icon(i, (x, q.cy()), 13.0, WHITE.a(0.9));
        }
        let name = match (ctx.cfg.decor, ctx.decor()) {
            (Style::Off, _) => "Süs yok".to_string(),
            (Style::Auto, Some(k)) => format!("Süs: mevsime göre ({})", k.name()),
            (_, k) => format!("Süs: {}", k.map_or("", |k| k.name())),
        };
        center(c, &name, q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karta_basinca_tema_secilir() {
        let c = Ctx::empty((1920.0, 1080.0));
        let mut t = Themes::new(&c);
        let r = Themes::panel();
        let at = |q: Rect| (q.cx(), q.cy());
        assert_eq!(t.click(&c, at(Themes::card(r, 1)), Button::Left), Some(Action::SetLook(ALL[1].look)));
        assert_eq!(t.click(&c, at(Themes::card(r, 8)), Button::Left), Some(Action::WallpaperColors));
        assert_eq!(t.click(&c, at(Themes::line(r, 1)), Button::Left), Some(Action::ToggleIsland));
        let q = Themes::line(r, 2);
        assert_eq!(t.click(&c, (q.x + q.w - 9.0, q.cy()), Button::Left), Some(Action::SetDecor(Style::Only(Kind::Snow))));
        assert_eq!(t.click(&c, (q.x + 9.0, q.cy()), Button::Left), Some(Action::SetDecor(Style::Off)));
        // Kaydirici: surukle, disari tasir, birak.
        let q = Themes::line(r, 0);
        assert!(matches!(t.press(&c, at(q)), Some(Action::SetClear(v, false)) if (v - 0.45).abs() < 0.01));
        assert_eq!(t.drag(&c, (q.x + 900.0, 0.0)), Some(Action::SetClear(0.9, false)));
        assert_eq!(t.click(&c, (q.x - 50.0, 0.0), Button::Left), Some(Action::SetClear(0.0, true)));
        assert!(t.press(&c, at(Themes::card(r, 0))).is_none() && t.drag(&c, at(q)).is_none(), "baska yerden gelen fare kaydiriciyi tutmaz");
    }
}
