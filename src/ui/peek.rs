//! Pencere onizleme karti: dock simgesinin ustunde bekleyince acilir.
//! Canli goruntuyu Windows'un kendisi (DWM) ekran kartinda cizer; burada yalnizca cerceve,
//! baslik ve goruntunun yeri (`holes`) belirlenir.

use super::{dock, panel_glass, Button, Surface, PAD};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Peek};
use crate::text::Weight;

const IN: f32 = 8.0;
const HEAD: f32 = 28.0;
const THUMB: f32 = 116.0;
const EDGE: f32 = 6.0;

pub struct Card {
    data: Peek,
    x: Spring,
    w: Spring,
    /// Icerik degisince kisa bir gecis.
    fade: Spring,
    /// Gecis bitene kadar pencerenin eni; her karede yeniden boyutlanmasin.
    room: f32,
    k: f32,
    hot: Option<(usize, bool)>,
    holes: Vec<(isize, Rect, f32)>,
}

impl Card {
    pub fn new(ctx: &Ctx, data: Peek) -> Self {
        let mut c = Self {
            x: Spring::new(data.x, 0.26, 0.08),
            w: Spring::new(0.0, 0.26, 0.08),
            fade: Spring::new(1.0, 0.2, 0.0),
            room: 0.0,
            k: 1.0,
            hot: None,
            holes: Vec::new(),
            data,
        };
        c.fit(ctx);
        c.w.jump(c.w.target);
        c.x.jump(c.x.target);
        c.room = c.w.x;
        c.place(ctx);
        c
    }

    fn size(p: &crate::state::PeekWin, k: f32) -> f32 {
        ((THUMB * p.ratio).clamp(THUMB * 0.95, THUMB * 1.9) + 2.0 * EDGE) * k
    }
    fn fit(&mut self, ctx: &Ctx) {
        let sum: f32 = self.data.wins.iter().map(|w| Self::size(w, 1.0)).sum();
        let max = ctx.screen.0 - 2.0 * PAD - 24.0 - 2.0 * IN;
        self.k = (max / sum.max(1.0)).min(1.0);
        let w = sum * self.k + 2.0 * IN;
        let half = w / 2.0 + 12.0;
        self.w.to(w);
        self.x.to(self.data.x.clamp(half, (ctx.screen.0 - half).max(half)));
    }
    fn height(&self) -> f32 {
        2.0 * IN + HEAD + THUMB * self.k + EDGE
    }
    /// Pencere icindeki kart.
    fn panel(&self) -> Rect {
        Rect::new((self.room - self.w.x) / 2.0 + PAD, PAD, self.w.x, self.height())
    }
    fn tile(&self, n: usize) -> Rect {
        let r = self.panel();
        // Ilerleme sirasinda da ortali kalsin.
        let sum: f32 = self.data.wins.iter().map(|w| Self::size(w, self.k)).sum();
        let x = r.cx() - sum / 2.0 + self.data.wins[..n].iter().map(|w| Self::size(w, self.k)).sum::<f32>();
        Rect::new(x, r.y + IN, Self::size(&self.data.wins[n], self.k), r.h - 2.0 * IN)
    }
    fn thumb(&self, n: usize) -> Rect {
        let q = self.tile(n);
        let area = Rect::new(q.x + EDGE, q.y + HEAD, q.w - 2.0 * EDGE, q.h - HEAD - EDGE);
        let ratio = self.data.wins[n].ratio.max(0.05);
        // Cok genis ya da cok uzun pencere ezilmesin, ortaya sigsin.
        let (w, h) = if area.w / area.h > ratio { (area.h * ratio, area.h) } else { (area.w, area.w / ratio) };
        Rect::new(area.cx() - w / 2.0, area.cy() - h / 2.0, w, h)
    }
    fn close(q: Rect) -> Rect {
        Rect::new(q.x + q.w - 25.0, q.y + 4.0, 21.0, 21.0)
    }
    fn hit(&self, p: (f32, f32)) -> Option<(usize, bool)> {
        let n = (0..self.data.wins.len()).find(|n| self.tile(*n).has(p))?;
        Some((n, Self::close(self.tile(n)).has(p)))
    }
    fn place(&mut self, ctx: &Ctx) {
        let b = self.bounds(ctx);
        let a = self.fade.x.clamp(0.0, 1.0);
        self.holes.clear();
        for (n, w) in self.data.wins.iter().enumerate().filter(|w| w.1.live) {
            let q = self.thumb(n);
            self.holes.push((w.id, Rect::new(b.x + q.x, b.y + q.y, q.w, q.h), a));
        }
    }
}

impl Surface for Card {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let (w, h) = (self.room + 2.0 * PAD, self.height() + 2.0 * PAD);
        let dock = ctx.screen.1 - dock::MARGIN - dock::height(ctx);
        let bottom = dock - ctx.cfg.icon * (ctx.cfg.zoom - 1.0) - 6.0;
        Rect::new(self.x.x - w / 2.0, bottom + PAD - h, w, h)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        let Some(p) = &ctx.state.peek else { return false };
        if p.key == self.data.key && p.wins == self.data.wins {
            return false;
        }
        self.data = p.clone();
        self.hot = None;
        self.fit(ctx);
        self.room = self.w.x.max(self.w.target);
        self.fade.jump(0.25);
        self.fade.to(1.0);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let dt = dt * ctx.cfg.speed;
        let m = self.x.step(dt) | self.w.step(dt) | self.fade.step(dt);
        if !m && self.room != self.w.x {
            self.room = self.w.x;
            self.place(ctx);
            return true;
        }
        if m {
            // Yay hedefi hafifce asar; kart penceresinden tasmasin.
            self.room = self.room.max(self.w.x);
            self.place(ctx);
        }
        m
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let hot = p.and_then(|p| self.hit(p));
        std::mem::replace(&mut self.hot, hot) != hot
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let (n, close) = self.hit(p)?;
        let id = self.data.wins[n].id;
        match b {
            Button::Left if !close => Some(Action::Focus(id)),
            Button::Left | Button::Middle => Some(Action::CloseWindow(id)),
            Button::Right => None,
        }
    }
    fn holes(&self) -> &[(isize, Rect, f32)] {
        &self.holes
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        c.glass(self.panel(), 20.0, &ctx.back, &panel_glass(ctx));
        c.with_alpha(self.fade.x, |c| {
            for (n, w) in self.data.wins.iter().enumerate() {
                let q = self.tile(n);
                let hot = self.hot.filter(|h| h.0 == n);
                if hot.is_some() {
                    c.fill(q, 13.0, WHITE.a(0.13));
                }
                let mut x = q.x + 9.0;
                if let Some(i) = &self.data.icon {
                    c.image(i.as_ref().as_ref(), Rect::new(x, q.y + 6.5, 15.0, 15.0), 0.0);
                    x += 21.0;
                }
                let room = q.x + q.w - x - if hot.is_some() { 30.0 } else { 9.0 };
                c.label_fit(&w.title, x, q.y + 14.0, 12.0, Weight::SemiBold, WHITE.a(0.92), room);
                if let Some((_, on)) = hot {
                    let k = Self::close(q);
                    c.fill(k, 10.5, if on { Rgba(255, 95, 105, 0.95) } else { WHITE.a(0.14) });
                    c.icon(Icon::Close, (k.cx(), k.cy()), 10.0, WHITE);
                }
                let t = self.thumb(n);
                c.fill(t, 8.0, WHITE.a(0.07));
                if !w.live {
                    let z = 44.0 * self.k;
                    match &self.data.icon {
                        Some(i) => c.image(i.as_ref().as_ref(), Rect::new(t.cx() - z / 2.0, t.cy() - z / 2.0, z, z), 0.0),
                        None => c.icon(Icon::App, (t.cx(), t.cy()), z, WHITE.a(0.5)),
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::PeekWin;

    fn data(n: usize, x: f32) -> Peek {
        let win = |i: usize| PeekWin { id: i as isize + 1, title: format!("Pencere {i}"), ratio: 16.0 / 9.0, live: i % 2 == 0 };
        Peek { key: "a.exe".into(), icon: None, x, wins: (0..n).map(win).collect() }
    }

    #[test]
    fn kart_ekranda_kalir() {
        let c = Ctx::empty((1366.0, 768.0));
        for n in 1..=12 {
            for x in [0.0, 30.0, 683.0, 1360.0] {
                let k = Card::new(&c, data(n, x));
                let (b, r) = (k.bounds(&c), k.panel());
                assert!(b.x + r.x >= 0.0 && b.x + r.x + r.w <= 1366.0, "{n} pencere, x={x}");
                assert!(b.y > 0.0);
                assert_eq!(k.holes.len(), n.div_ceil(2));
                for (id, h, _) in &k.holes {
                    let t = k.tile(*id as usize - 1);
                    assert!(h.x >= b.x + t.x && h.x + h.w <= b.x + t.x + t.w + 0.01);
                    assert!((h.w / h.h - 16.0 / 9.0).abs() < 0.01, "goruntu ezilmemeli");
                }
            }
        }
    }

    #[test]
    fn pencere_secilir_kapatilir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let mut k = Card::new(&c, data(3, 900.0));
        let q = k.tile(1);
        assert_eq!(k.click(&c, (q.cx(), q.cy()), Button::Left), Some(Action::Focus(2)));
        let x = Card::close(q);
        assert_eq!(k.click(&c, (x.cx(), x.cy()), Button::Left), Some(Action::CloseWindow(2)));
        // Pencere kapandi: kart yumusakca daralir ve sonunda durur.
        c.state.peek = Some(data(2, 900.0));
        assert!(k.changed(&c));
        assert!(!k.changed(&c));
        let mut n = 0;
        while k.tick(&c, 1.0 / 120.0) {
            n += 1;
            let r = k.panel();
            assert!(r.x >= PAD - 0.1 && r.x + r.w <= k.bounds(&c).w - PAD + 0.1);
            assert!(n < 2000);
        }
        assert_eq!(k.room, k.w.x);
    }
}
