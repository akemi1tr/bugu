//! Sag tik menusu: Windows'un kendi menusu yerine ayni camdan yapilmis bir pencere. Acikken geri
//! kalan her sey calismaya devam eder. Fareyle ya da ok tuslari, Enter ve Esc ile kullanilir.

use super::{mark, panel_glass, Button, Key, Surface, PAD};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::Weight;

const ROW: f32 = 28.0;
const LINE: f32 = 9.0;
const EDGE: f32 = 6.0;
/// Isaretli satir varsa yazilar bu kadar iceriden baslar.
const CHECK: f32 = 20.0;
pub const FONT: f32 = 13.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// 0 = ayrac
    pub id: usize,
    pub text: String,
    pub checked: bool,
}

pub struct Menu {
    items: Vec<Item>,
    /// Farenin ekrandaki yeri, mantiksal
    at: (f32, f32),
    w: f32,
    left: f32,
    hot: Option<usize>,
}

impl Menu {
    /// `wide`: en uzun yazinin eni
    pub fn new(mut items: Vec<Item>, at: (f32, f32), wide: f32) -> Self {
        // Bosta kalan ayraclar (basta, sonda, ust uste) cizilmez.
        while items.last().is_some_and(|i| i.id == 0) {
            items.pop();
        }
        let mut before = 0;
        items.retain(|i| std::mem::replace(&mut before, i.id) != 0 || i.id != 0);
        let left = 14.0 + if items.iter().any(|i| i.checked) { CHECK } else { 0.0 };
        Self { items, at, w: (wide + left + 22.0).max(168.0), left, hot: None }
    }
    fn height(&self) -> f32 {
        2.0 * EDGE + self.items.iter().map(|i| if i.id == 0 { LINE } else { ROW }).sum::<f32>()
    }
    fn panel(&self) -> Rect {
        Rect::new(PAD, PAD, self.w, self.height())
    }
    fn rows(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let r = self.panel();
        let mut y = r.y + EDGE;
        self.items.iter().enumerate().map(move |(n, i)| {
            let h = if i.id == 0 { LINE } else { ROW };
            y += h;
            (n, Rect::new(r.x + EDGE, y - h, r.w - 2.0 * EDGE, h))
        })
    }
    fn hit(&self, p: (f32, f32)) -> Option<usize> {
        self.rows().find(|(n, r)| self.items[*n].id != 0 && r.has(p)).map(|r| r.0)
    }
    fn pick(&self) -> Option<Action> {
        self.hot.map(|n| Action::MenuPick(self.items[n].id))
    }
}

impl Surface for Menu {
    fn menu(&self) -> bool {
        true
    }
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let (w, h) = (self.w, self.height());
        // Sigmiyorsa farenin obur yanina acilir, Windows'un menusu gibi.
        let x = if self.at.0 + w + 4.0 > ctx.screen.0 { self.at.0 - w } else { self.at.0 };
        let y = if self.at.1 + h + 4.0 > ctx.screen.1 { self.at.1 - h } else { self.at.1 };
        let fit = |v: f32, size: f32, max: f32| v.min(max - size - 4.0).max(4.0);
        Rect::new(fit(x, w, ctx.screen.0) - PAD, fit(y, h, ctx.screen.1) - PAD, w + 2.0 * PAD, h + 2.0 * PAD)
    }
    fn reserves(&self) -> bool {
        false
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        false
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let hot = p.and_then(|p| self.hit(p));
        std::mem::replace(&mut self.hot, hot) != hot
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(p))
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        self.hot = self.hit(p);
        if b == Button::Middle { None } else { self.pick() }
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        let n = self.items.len();
        let by = match k {
            Key::Esc => return Some(Action::MenuClose),
            Key::Enter | Key::Char(' ') => return self.pick(),
            Key::Down | Key::Tab(false) => 1,
            Key::Up | Key::Tab(true) => n - 1,
            _ => return None,
        };
        let mut at = self.hot.unwrap_or(if by == 1 { n - 1 } else { 0 });
        for _ in 0..n {
            at = (at + by) % n;
            if self.items[at].id != 0 {
                self.hot = Some(at);
                break;
            }
        }
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        c.glass(self.panel(), 14.0, &ctx.back, &panel_glass(ctx));
        for (n, q) in self.rows() {
            let i = &self.items[n];
            if i.id == 0 {
                c.fill(Rect::new(q.x + 8.0, q.cy() - 0.5, q.w - 16.0, 1.0), 0.0, WHITE.a(0.14));
                continue;
            }
            let hot = self.hot == Some(n);
            if hot {
                c.fill(q, 9.0, ctx.cfg.accent);
            }
            let ink = if hot { Rgba(20, 16, 30, 1.0) } else { WHITE.a(0.96) };
            if i.checked {
                c.icon(Icon::Check, (q.x + 15.0, q.cy()), 12.0, ink);
            }
            c.label(&i.text, q.x + self.left - EDGE + 2.0, q.cy(), FONT, Weight::SemiBold, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: usize) -> Item {
        Item { id, text: format!("Satır {id}"), checked: false }
    }

    #[test]
    fn fare_ve_klavyeyle_secilir() {
        let c = Ctx::empty((1920.0, 1080.0));
        let mut m = Menu::new([0, 1, 2, 0, 0, 3, 0].map(item).to_vec(), (100.0, 100.0), 90.0);
        assert_eq!(m.items.iter().map(|i| i.id).collect::<Vec<_>>(), [1, 2, 0, 3], "bos ayrac kalmaz");
        let mid = |m: &Menu, n: usize| m.rows().nth(n).map(|r| (r.1.cx(), r.1.cy())).unwrap();
        let (p, line) = (mid(&m, 3), mid(&m, 2));
        assert_eq!(m.click(&c, p, Button::Left), Some(Action::MenuPick(3)));
        assert_eq!(m.click(&c, line, Button::Left), None, "ayraca basinca bir sey olmaz");
        for want in [1, 2, 3, 1] {
            m.key(&c, Key::Down);
            assert_eq!(m.key(&c, Key::Enter), Some(Action::MenuPick(want)));
        }
        m.key(&c, Key::Up);
        assert_eq!((m.key(&c, Key::Enter), m.key(&c, Key::Esc)), (Some(Action::MenuPick(3)), Some(Action::MenuClose)));
    }

    #[test]
    fn ekrandan_tasmaz() {
        let c = Ctx::empty((1920.0, 1080.0));
        for at in [(0.0, 0.0), (1915.0, 1075.0), (900.0, 1040.0), (1900.0, 5.0)] {
            let m = Menu::new((1..20).map(item).collect(), at, 200.0);
            let (b, r) = (m.bounds(&c), m.panel());
            let (x, y) = (b.x + r.x, b.y + r.y);
            assert!(x >= 0.0 && y >= 0.0 && x + r.w <= 1920.0 && y + r.h <= 1080.0, "{at:?}");
        }
        let m = Menu::new(vec![item(1)], (900.0, 1070.0), 100.0);
        assert!(m.bounds(&c).y + PAD + m.panel().h <= 1070.0, "altta yer yoksa farenin ustune acilir");
    }
}
