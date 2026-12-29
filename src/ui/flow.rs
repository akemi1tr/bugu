//! Arama ve pano kutusunun hareketi: kutu ortadan acilir, boyu sonuc sayisina akar, satirlar sirayla
//! suzulur, secim satirdan satira kayar. Hareket bitince hicbir sey calismaz.

use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, WHITE};

/// Bir satirin yerine oturmasi, saniye
const RISE: f32 = 0.24;
/// Acilista camin ustunden gecen isik
const SHEEN: f32 = 0.7;

pub struct Flow {
    age: f32,
    open: Spring,
    tall: Spring,
    pick: Spring,
    /// Satirin kimligi ve gorunmeye basladigi an
    rows: Vec<(u64, f32)>,
    drawn: bool,
}

impl Flow {
    pub fn new() -> Self {
        let mut open = Spring::new(0.0, 0.36, 0.26);
        open.to(1.0);
        Self { age: 0.0, open, tall: Spring::new(0.0, 0.26, 0.14), pick: Spring::new(0.0, 0.18, 0.12), rows: Vec::new(), drawn: false }
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        let busy = self.age < SHEEN || self.rows.iter().any(|r| self.age < r.1 + RISE);
        if busy {
            self.age += dt;
        }
        busy | self.open.step(dt) | self.tall.step(dt) | self.pick.step(dt)
    }

    /// Kutunun o anki hali; `r` duracagi yer, `head` arama satirinin boyu.
    pub fn frame(&mut self, r: Rect, head: f32) -> Rect {
        if !self.drawn {
            self.tall.jump(head);
        }
        self.tall.to(r.h);
        let w = r.w * (0.84 + 0.16 * self.open.x);
        Rect::new(r.cx() - w / 2.0, r.y, w, self.tall.x.max(head * 0.9))
    }

    /// Acilista soldan saga gecen parilti
    pub fn sheen(&self, c: &mut Canvas, r: Rect, corner: f32) {
        let t = self.age / SHEEN;
        if t < 1.0 {
            let a = (t * std::f32::consts::PI).sin();
            c.on_dark(|c| c.glow_in(r, corner, (r.x + r.w * (1.3 * t - 0.15), r.y + 8.0), 150.0, WHITE.a(0.30 * a)));
        }
    }

    /// Secili satirin arka plani; `q` onun yeri.
    pub fn pick(&mut self, q: Rect) -> Rect {
        if !self.drawn || self.rows.is_empty() {
            self.pick.jump(q.y);
        }
        self.pick.to(q.y);
        Rect { y: self.pick.x, ..q }
    }

    /// `n`. siradaki satirin gorunurlugu ve asagi kaymasi.
    pub fn row(&mut self, id: u64, n: usize) -> (f32, f32) {
        let from = match self.rows.iter().find(|r| r.0 == id) {
            Some(r) => r.1,
            None => {
                // Acilista tek tek, yazarken neredeyse birlikte gelirler.
                let gap = if self.age < 0.12 { 0.035 } else { 0.012 };
                let at = self.age + n as f32 * gap;
                self.rows.push((id, at));
                at
            }
        };
        let t = ((self.age - from) / RISE).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - t).powi(3);
        (e, (1.0 - e) * 16.0)
    }

    /// Cizim bitti: gorunmeyen satirlar unutulur, yeniden gelirlerse yine suzulurler.
    pub fn done(&mut self, alive: &[u64]) {
        self.drawn = true;
        self.rows.retain(|r| alive.contains(&r.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acilir_yerlesir_ve_durur() {
        let mut f = Flow::new();
        let r = Rect::new(10.0, 10.0, 500.0, 300.0);
        let a = f.frame(r, 50.0);
        assert!(a.w < 450.0 && a.h < 60.0 && (a.cx() - r.cx()).abs() < 0.01);
        assert!(f.row(1, 0).0 < 0.01 && f.row(2, 3).0 < 0.01);
        f.done(&[1, 2]);
        let mut n = 0;
        while f.tick(1.0 / 60.0) {
            n += 1;
            f.frame(r, 50.0);
            assert!(n < 300, "hareket bitmedi");
        }
        let b = f.frame(r, 50.0);
        assert!((b.w - 500.0).abs() < 0.5 && (b.h - 300.0).abs() < 0.5 && f.row(1, 0) == (1.0, 0.0));
        // Yeni sonuc gelince yine hareketlenir, eskisi yerinde kalir.
        assert!(f.row(3, 1).0 < 0.01 && f.row(2, 0).0 > 0.99 && f.tick(0.0));
    }
}
