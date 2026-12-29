//! Pano gecmisi: son kopyalananlar. Yaz, ara, Enter'a bas; calistigin yere yapissin.
//! Liste yalnizca bellektedir; parola yoneticilerinin gizli isaretledigi yazilar hic alinmaz.

use super::field::{hint, Field, Ink, Typed};
use super::launcher::fold;
use super::{mark, panel_glass, Button, Key, Surface, PAD};
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::Weight;

const W: f32 = 560.0;
const HEAD: f32 = 58.0;
const ROW: f32 = 50.0;
const SHOW: usize = 8;
const FOOT: f32 = 34.0;

pub struct Clips {
    query: Field,
    /// Uyan kayitlarin `state.clips` icindeki sirasi
    found: Vec<usize>,
    sel: usize,
    top: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Row(usize),
    Drop(usize),
    Clear,
}

impl Clips {
    pub fn new(ctx: &Ctx) -> Self {
        let mut s = Self { query: Field::new(60), found: Vec::new(), sel: 0, top: 0 };
        s.refresh(ctx);
        s
    }
    fn refresh(&mut self, ctx: &Ctx) {
        let q = fold(self.query.text().trim());
        self.found = (0..ctx.state.clips.len()).filter(|n| q.is_empty() || fold(&ctx.state.clips[*n]).contains(&q)).collect();
        self.sel = self.sel.min(self.found.len().saturating_sub(1));
        self.follow();
    }
    /// Secili satir gorunur kalsin.
    fn follow(&mut self) {
        self.top = self.top.min(self.found.len().saturating_sub(SHOW)).min(self.sel).max((self.sel + 1).saturating_sub(SHOW));
    }
    fn shown(&self) -> usize {
        self.found.len().min(SHOW)
    }
    fn panel(&self) -> Rect {
        Rect::new(PAD, PAD, W, HEAD + self.shown().max(1) as f32 * ROW + FOOT)
    }
    fn row(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + 8.0, r.y + HEAD + n as f32 * ROW, r.w - 16.0, ROW - 4.0)
    }
    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if let Some(n) = (0..self.shown()).find(|n| Self::row(r, *n).has(p)) {
            let q = Self::row(r, n);
            return Some(if p.0 > q.x + q.w - 36.0 { Hit::Drop(n + self.top) } else { Hit::Row(n + self.top) });
        }
        (!self.found.is_empty() && Rect::new(r.x + r.w - 130.0, r.y + r.h - FOOT, 120.0, FOOT).has(p)).then_some(Hit::Clear)
    }
}

impl Surface for Clips {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let (w, h) = (W + 2.0 * PAD, HEAD + SHOW as f32 * ROW + FOOT + 2.0 * PAD);
        Rect::new((ctx.screen.0 - w) / 2.0, (ctx.screen.1 * 0.18).min((ctx.screen.1 - h).max(0.0)), w, h)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        if let Some(Hit::Row(n) | Hit::Drop(n)) = p.and_then(|p| self.hit(p)) {
            return std::mem::replace(&mut self.sel, n) != n;
        }
        false
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(p))
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        let max = self.found.len().saturating_sub(SHOW) as i32;
        self.top = (self.top as i32 - steps).clamp(0, max) as usize;
        self.sel = self.sel.clamp(self.top, (self.top + SHOW).min(self.found.len()).saturating_sub(1).max(self.top));
        None
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b != Button::Left {
            return None;
        }
        match self.hit(p)? {
            Hit::Row(n) => self.found.get(n).map(|i| Action::PasteClip(*i)),
            Hit::Drop(n) => self.found.get(n).map(|i| Action::DropClip(Some(*i))),
            Hit::Clear => Some(Action::DropClip(None)),
        }
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        let n = self.found.len();
        match k {
            Key::Esc => return Some(Action::ClosePanel),
            Key::Enter => return self.found.get(self.sel).map(|i| Action::PasteClip(*i)),
            Key::Down | Key::Tab(false) if n > 0 => self.sel = (self.sel + 1) % n,
            Key::Up | Key::Tab(true) if n > 0 => self.sel = (self.sel + n - 1) % n,
            k => match self.query.key(k) {
                Some(Typed::Copy(t, _)) => return Some(Action::Clip(t)),
                Some(Typed::Changed) => {
                    (self.sel, self.top) = (0, 0);
                    self.refresh(ctx);
                }
                _ => {}
            },
        }
        self.follow();
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        let accent = ctx.cfg.accent;
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let y = r.y + HEAD / 2.0;
        c.icon(Icon::Clipboard, (r.x + 30.0, y), 20.0, accent);
        let k = Ink { size: 17.0, weight: Weight::SemiBold, col: WHITE, accent, focus: true };
        if self.query.is_empty() {
            hint(c, &k, "Kopyaladıklarında ara…", r.x + 54.0, y, r.w - 80.0);
        } else {
            self.query.paint(c, &k, r.x + 54.0, y, r.w - 84.0);
        }
        if self.found.is_empty() {
            let t = match (ctx.cfg.clips, ctx.state.clips.is_empty()) {
                (false, _) => "Pano geçmişi kapalı, Ayarlar'dan açabilirsin",
                (_, true) => "Henüz bir şey kopyalamadın",
                _ => "Bulamadım",
            };
            c.label(t, r.x + 24.0, r.y + HEAD + ROW / 2.0 - 2.0, 13.5, Weight::Medium, WHITE.a(0.6));
        }
        for n in 0..self.shown() {
            let q = Self::row(r, n);
            let i = n + self.top;
            let on = i == self.sel;
            let t = &ctx.state.clips[self.found[i]];
            c.fill(q, 13.0, WHITE.a(if on { 0.14 } else { 0.05 }));
            // Renk kodu kopyalandiysa rengin kendisi de gorunur.
            let col = t.trim().strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
            let x = match col {
                Some(v) => {
                    c.fill(Rect::new(q.x + 12.0, q.cy() - 11.0, 22.0, 22.0), 7.0, crate::gfx::Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 1.0));
                    q.x + 44.0
                }
                None => q.x + 14.0,
            };
            let one: String = t.split_whitespace().take(60).collect::<Vec<_>>().join(" ");
            let lines = t.lines().filter(|l| !l.trim().is_empty()).count();
            let sub = if lines > 1 { format!("{lines} satır, {} harf", t.chars().count()) } else { String::new() };
            c.label_fit(&one, x, q.cy() - if sub.is_empty() { 0.0 } else { 7.0 }, 13.5, Weight::SemiBold, WHITE.a(if on { 1.0 } else { 0.85 }), q.x + q.w - 44.0 - x);
            if !sub.is_empty() {
                c.label(&sub, x, q.cy() + 10.0, 11.0, Weight::Medium, WHITE.a(0.5));
            }
            if on {
                c.icon(Icon::Close, (q.x + q.w - 19.0, q.cy()), 11.0, WHITE.a(0.6));
            }
        }
        let y = r.y + r.h - FOOT / 2.0 - 1.0;
        c.label("Enter ya da tıkla: yapıştır", r.x + 20.0, y, 11.5, Weight::Medium, WHITE.a(0.5));
        if !self.found.is_empty() {
            let l = c.text.line("Hepsini sil", 11.5 * c.s, Weight::SemiBold);
            c.draw(&l, r.x + r.w - 20.0 - l.width / c.s, y, WHITE.a(0.75));
        }
    }
}

/// Yeni kopyalanani basa koyar; ayni yazi listede bir kez durur.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn remember(list: &mut Vec<String>, t: String) -> bool {
    const MOST: usize = 50;
    const LONG: usize = 100_000;
    if t.trim().is_empty() || t.len() > LONG || list.first() == Some(&t) {
        return false;
    }
    list.retain(|x| *x != t);
    list.insert(0, t);
    list.truncate(MOST);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hatirlar_arar_yapistirir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        for t in ["bir", "iki", "bir", "", "  ", "üç"] {
            remember(&mut c.state.clips, t.into());
        }
        assert_eq!(c.state.clips, ["üç", "bir", "iki"]);
        let mut p = Clips::new(&c);
        p.key(&c, Key::Down);
        assert_eq!(p.key(&c, Key::Enter), Some(Action::PasteClip(1)));
        "UC".chars().for_each(|x| drop(p.key(&c, Key::Char(x))));
        assert_eq!(p.key(&c, Key::Enter), Some(Action::PasteClip(0)));
        for n in 0..70 {
            remember(&mut c.state.clips, format!("yazi {n}"));
        }
        assert_eq!(c.state.clips.len(), 50);
        let mut p = Clips::new(&c);
        (0..12).for_each(|_| drop(p.key(&c, Key::Down)));
        assert!(p.top > 0 && p.sel == 12 && p.sel < p.top + SHOW);
    }
}
