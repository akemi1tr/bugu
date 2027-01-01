//! Ada sayfasi: dosya rafi. Adaya birakilan dosyalar burada bekler, buradan disari suruklenir.

use super::Page;
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Item};
use crate::text::Weight;
use crate::ui::center;
use std::time::{Duration, Instant};

/// Bir bakista gorunen dosya sayisi
const SEEN: usize = 5;
const ALL: usize = 1000;
const CLEAR: usize = 1001;
/// `n + CLOSE`: n. dosyanin carpisi
const CLOSE: usize = 2000;
/// Suruklemenin baslamasi icin gereken hareket
const PULL: f32 = 5.0;

pub struct Shelf {
    scroll: Spring,
    grab: Option<(usize, (f32, f32))>,
    last: Option<(usize, Instant)>,
}

fn tile(r: Rect, n: f32) -> Rect {
    let w = (r.w - 18.0) / SEEN as f32;
    Rect::new(r.x + 10.0 + n * w, r.y + 8.0, w, 84.0)
}

fn close(q: Rect) -> (f32, f32) {
    (q.x + q.w - 13.0, q.y + 11.0)
}

fn all(r: Rect) -> Rect {
    Rect::new(r.x + r.w - 182.0, r.y + 96.0, 104.0, 24.0)
}

fn clear(r: Rect) -> Rect {
    Rect::new(r.x + r.w - 72.0, r.y + 96.0, 62.0, 24.0)
}

impl Shelf {
    pub fn new() -> Self {
        Self { scroll: Spring::new(0.0, 0.28, 0.0), grab: None, last: None }
    }

    fn at(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        let first = self.scroll.target as usize;
        (first..ctx.state.shelf.len().min(first + SEEN)).find(|n| tile(r, *n as f32 - first as f32).has(p))
    }
}

/// Dosyanin resmini orani bozulmadan `q` icine cizer.
fn picture(c: &mut Canvas, f: &Item, q: Rect) {
    let Some(i) = &f.icon else {
        return c.icon(Icon::File, (q.cx(), q.cy()), q.h * 0.8, WHITE.a(0.8));
    };
    let (w, h) = (i.width() as f32, i.height() as f32);
    let k = (q.w / w).min(q.h / h);
    let b = Rect::new(q.cx() - w * k / 2.0, q.cy() - h * k / 2.0, w * k, h * k);
    c.image(i.as_ref().as_ref(), b, 4.0);
}

impl Page for Shelf {
    fn icon(&self) -> Icon {
        Icon::Tray
    }

    fn badge(&self, ctx: &Ctx) -> bool {
        !ctx.state.shelf.is_empty()
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let end = ctx.state.shelf.len().saturating_sub(SEEN) as f32;
        if self.scroll.target > end {
            self.scroll.to(end);
        }
        false
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.scroll.step(dt)
    }

    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        if ctx.state.shelf.is_empty() {
            return None;
        }
        if clear(r).has(p) {
            return Some(CLEAR);
        }
        if ctx.state.shelf.len() > 1 && all(r).has(p) {
            return Some(ALL);
        }
        let n = self.at(ctx, r, p)?;
        let k = close(tile(r, n as f32 - self.scroll.target));
        Some(if (p.0 - k.0).abs() < 9.0 && (p.1 - k.1).abs() < 9.0 { n + CLOSE } else { n })
    }

    fn press(&mut self, ctx: &Ctx, r: Rect, p: (f32, f32)) {
        self.grab = self.spot(ctx, r, p).filter(|n| *n <= ALL).map(|n| (n, p));
    }

    fn release(&mut self) -> Option<Action> {
        self.grab = None;
        None
    }

    fn drag(&mut self, _: &Ctx, _: Rect, p: (f32, f32)) -> Option<Action> {
        let (n, from) = self.grab?;
        if (p.0 - from.0).abs().max((p.1 - from.1).abs()) < PULL {
            return None;
        }
        self.grab = None;
        Some(Action::DragOut((n != ALL).then_some(n)))
    }

    fn click(&mut self, _: &Ctx, _: Rect, _: (f32, f32), spot: usize) -> Option<Action> {
        self.grab = None;
        match spot {
            CLEAR => Some(Action::ShelfRemove(None)),
            ALL => None,
            n if n >= CLOSE => Some(Action::ShelfRemove(Some(n - CLOSE))),
            // Yanlislikla dosya acilmasin: masaustundeki gibi cift tik ister.
            n => {
                let twice = self.last.take().is_some_and(|(m, t)| m == n && t.elapsed() < Duration::from_millis(500));
                if twice {
                    return Some(Action::ShelfOpen(n));
                }
                self.last = Some((n, Instant::now()));
                None
            }
        }
    }

    fn rolls(&self, ctx: &Ctx) -> bool {
        ctx.state.shelf.len() > SEEN
    }
    fn wheel(&mut self, ctx: &Ctx, steps: i32) -> Option<Action> {
        let end = ctx.state.shelf.len().saturating_sub(SEEN) as f32;
        self.scroll.to((self.scroll.target - steps as f32).clamp(0.0, end));
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let list = &ctx.state.shelf;
        if list.is_empty() {
            c.icon(Icon::Tray, (r.cx(), r.y + 44.0), 28.0, WHITE.a(0.55));
            center(c, "Raf boş", r.cx(), r.y + 74.0, 14.0, Weight::Bold, WHITE);
            let s = "Dosyayı adanın üstüne sürükle, burada beklesin";
            return center(c, s, r.cx(), r.y + 94.0, 12.0, Weight::Medium, WHITE.a(0.62));
        }
        let over = hot.map(|n| if n >= CLOSE { n - CLOSE } else { n }).filter(|n| *n < list.len());
        for (n, f) in list.iter().enumerate() {
            let at = n as f32 - self.scroll.x;
            // Kenardan cikan dosyalar solarak kaybolur.
            let a = 1.0 - (-at).max(at - (SEEN - 1) as f32).clamp(0.0, 1.0) * 1.6;
            if a <= 0.0 {
                continue;
            }
            let q = tile(r, at);
            c.with_alpha(a, |c| {
                if over == Some(n) {
                    c.fill(q.inset(1.5), 13.0, WHITE.a(0.12));
                }
                picture(c, f, Rect::new(q.cx() - 24.0, q.y + 9.0, 48.0, 46.0));
                let l = c.own(|c| c.text.line_fit(&f.name, 11.0 * c.s, Weight::Medium, (q.w - 10.0) * c.s));
                c.draw(&l, q.cx() - l.width / c.s / 2.0, q.y + 70.0, WHITE.a(0.86));
                if over == Some(n) {
                    let k = close(q);
                    let red = hot == Some(n + CLOSE);
                    c.fill(Rect::new(k.0 - 8.5, k.1 - 8.5, 17.0, 17.0), 8.5, if red { crate::gfx::Rgba(230, 70, 85, 1.0) } else { crate::gfx::Rgba(60, 58, 70, 0.95) });
                    c.on_dark(|c| c.icon(Icon::Close, k, 8.5, WHITE));
                }
            });
        }
        let s = match over {
            Some(n) => list[n].name.clone(),
            None if list.len() > SEEN => format!("{} dosya, tekerlekle kaydır", list.len()),
            None => format!("{} dosya", list.len()),
        };
        let left = r.x + 16.0;
        let end = if list.len() > 1 { all(r).x } else { clear(r).x };
        c.label_fit(&s, left, r.y + 108.0, 12.0, Weight::Medium, WHITE.a(0.66), end - left - 8.0);
        if list.len() > 1 {
            let q = all(r);
            c.fill(q, 12.0, ctx.cfg.accent.a(if hot == Some(ALL) { 1.0 } else { 0.88 }));
            center(c, "Hepsini sürükle", q.cx(), q.cy(), 11.5, Weight::SemiBold, crate::gfx::Rgba(20, 16, 30, 1.0));
        }
        let q = clear(r);
        c.fill(q, 12.0, WHITE.a(if hot == Some(CLEAR) { 0.2 } else { 0.1 }));
        center(c, "Boşalt", q.cx(), q.cy(), 11.5, Weight::SemiBold, WHITE);
    }
}
