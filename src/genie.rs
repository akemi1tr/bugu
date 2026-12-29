//! macOS'un "cin lambasi" efekti: kuculen pencere dock'taki simgesine akar. Iki hareket ust uste biner:
//! once iki yan kenar simgeye dogru kivrilir, sonra goruntu o kivrimin arasindan asagi kayar. Bir
//! satirin eni yalnizca ekranda nerede olduguna baglidir; goruntu ilerledikce huniden akar gibi daralir.
//! Yontem icin bkz. Ciechan/BCGenieEffect ve crafter-station/Muelle (ikisi de MIT); kod burada bastan yazildi.

use crate::gfx::{spread, Rect};
use tiny_skia::Pixmap;

/// Kenarlarin kivrilmasi bu ana kadar surer, kayma bu anda baslar (0..1).
const BENT: f32 = 0.45;
const SLIDE: f32 = 0.18;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Pencerenin goruntusu ve daralan yerler icin eni yarilanmis halleri.
pub struct Sheet(Vec<Pixmap>);

impl Sheet {
    pub fn new(m: Pixmap) -> Self {
        let mut v = vec![m];
        while v.last().is_some_and(|m| m.width() > 24) {
            let a = v.last().unwrap();
            let (w, h) = (a.width() as usize, a.height());
            let Some(mut b) = Pixmap::new((w / 2) as u32, h) else { break };
            let row = b.width() as usize * 4;
            let src = a.data();
            spread(b.data_mut(), row, 8, |first, block| {
                for (n, o) in block.chunks_exact_mut(row).enumerate() {
                    let i = &src[(first + n) * w * 4..][..w * 4];
                    for (o, i) in o.chunks_exact_mut(4).zip(i.chunks_exact(8)) {
                        // Iki pikselin ortalamasi, dort kanal birden
                        let (a, b) = (u32::from_le_bytes(i[..4].try_into().unwrap()), u32::from_le_bytes(i[4..].try_into().unwrap()));
                        o.copy_from_slice(&((a | b) - (((a ^ b) >> 1) & 0x7f7f_7f7f)).to_le_bytes());
                    }
                }
            });
            v.push(b);
        }
        Self(v)
    }

    /// Yari boyu: pencere geri gelirken kullanilmak uzere saklanir.
    pub fn small(&self) -> Option<Pixmap> {
        let a = self.0.get(1)?;
        let mut b = Pixmap::new(a.width(), a.height() / 2)?;
        let row = a.width() as usize * 4;
        for (o, i) in b.data_mut().chunks_exact_mut(row).zip(a.data().chunks_exact(row * 2)) {
            for x in 0..row {
                o[x] = ((i[x] as u32 + i[x + row] as u32 + 1) / 2) as u8;
            }
        }
        Some(b)
    }
}

pub struct Flight {
    pub window: Rect,
    pub slot: Rect,
}

impl Flight {
    /// Ekranin `y` yuksekliginde goruntunun sol ve sag kenari.
    fn sides(&self, y: f32, t: f32) -> (f32, f32) {
        let (w, s) = (&self.window, &self.slot);
        let span = (s.y - w.y).max(1.0);
        let k = smooth((y - w.y) / span) * smooth(t / BENT);
        (w.x + (s.x - w.x) * k, w.x + w.w + (s.x + s.w - w.x - w.w) * k)
    }

    /// `t` anindaki goruntunun ekranda kapladigi satirlar.
    fn span(&self, t: f32, h: usize) -> (usize, usize) {
        let end = self.slot.y + self.slot.h;
        let top = self.window.y + Self::fall(t) * (end - self.window.y);
        let low = (top + self.window.h).min(end);
        ((top.max(0.0) as usize).min(h), (low.max(0.0).ceil() as usize).min(h))
    }
    /// Kaymanin ne kadari bitti? Iceri cekiliyormus gibi hizlanir.
    fn fall(t: f32) -> f32 {
        let k = ((t - SLIDE) / (1.0 - SLIDE)).clamp(0.0, 1.0);
        k * k * (1.45 - 0.45 * k)
    }

    /// `t` 0 = pencere yerinde, 1 = tamamen simgenin icinde. `px`: `w` x `h` BGRA, sol ustu ekranin (0, 0)'i.
    /// `old`: onceki karenin satirlari; yalnizca onlar ve yenileri yazilir. Donen: yeni karenin satirlari.
    pub fn draw(&self, t: f32, sheet: &Sheet, px: &mut [u8], w: usize, h: usize, old: (usize, usize)) -> (usize, usize) {
        let (end, top) = (self.slot.y + self.slot.h, self.window.y);
        let shift = Self::fall(t) * (end - top);
        let new = self.span(t, h);
        let (from, to) = (old.0.min(new.0), old.1.max(new.1));
        if to <= from {
            return new;
        }
        let row = w * 4;
        spread(&mut px[row * from..row * to], row, 8, |first, block| {
            for (n, line) in block.chunks_exact_mut(row).enumerate() {
                let y = (from + first + n) as f32 + 0.5;
                let v = (y - shift - top) / self.window.h;
                // Simgenin icine girerken soner.
                let fade = 1.0 - smooth((y - self.slot.y) / self.slot.h);
                let (l, r) = self.sides(y, t);
                if !(0.0..1.0).contains(&v) || y >= end || r - l < 1.0 || fade < 0.01 {
                    line.fill(0);
                    continue;
                }
                let full = sheet.0[0].width() as f32;
                let m = sheet.0.iter().rev().find(|m| m.width() as f32 >= (r - l).min(full)).unwrap_or(&sheet.0[0]);
                let (mw, mh) = (m.width() as usize, m.height() as usize);
                let src = &m.data()[((v * mh as f32) as usize).min(mh - 1) * mw * 4..][..mw * 4];
                let (a, b) = (l.floor().max(0.0) as usize, (r.ceil().max(0.0) as usize).min(w));
                line[..a.min(w) * 4].fill(0);
                line[b * 4..].fill(0);
                stretch(src, &mut line[a.min(b) * 4..b * 4], a as f32 - l, mw as f32 / (r - l), r - a as f32, fade);
            }
        });
        new
    }
}

/// Bir satiri `step` adimiyla yeniden ornekler. Tam sayiyla, iki kanal birden: genis pencerede de
/// kare hizina yetisir. `lead`: ilk pikselin satir basina uzakligi, `len`: satirin sonu.
fn stretch(src: &[u8], out: &mut [u8], lead: f32, step: f32, len: f32, fade: f32) {
    let n = src.len() / 4;
    let get = |i: usize| u32::from_le_bytes(src[i * 4..][..4].try_into().unwrap());
    let count = out.len() / 4;
    let last = ((n - 1) as i64) << 16;
    let mut u = (((lead + 0.5) * step - 0.5) * 65536.0) as i64;
    let add = (step * 65536.0) as i64;
    let all = (fade * 256.0) as u32;
    for (x, o) in out.chunks_exact_mut(4).enumerate() {
        let at = u.clamp(0, last);
        u += add;
        let (i, f) = ((at >> 16) as usize, (at >> 8 & 255) as u32);
        let a = get(i);
        let mut p = if f < 4 {
            a
        } else {
            let b = get((i + 1).min(n - 1));
            let even = ((a & 0x00ff_00ff) * (256 - f) + (b & 0x00ff_00ff) * f) >> 8 & 0x00ff_00ff;
            let odd = ((a >> 8 & 0x00ff_00ff) * (256 - f) + (b >> 8 & 0x00ff_00ff) * f) & 0xff00_ff00;
            even | odd
        };
        // Yalnizca iki uctaki piksel yarimdir.
        let edge = if x < 2 || x + 3 > count {
            let c = x as f32 + 0.5;
            ((c + lead + 0.5).clamp(0.0, 1.0) * (len - c + 0.5).clamp(0.0, 1.0) * all as f32) as u32
        } else {
            all
        };
        if edge < 256 {
            p = ((p & 0x00ff_00ff) * edge >> 8 & 0x00ff_00ff) | ((p >> 8 & 0x00ff_00ff) * edge & 0xff00_ff00);
        }
        o.copy_from_slice(&p.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(w: u32, h: u32) -> Sheet {
        let mut m = Pixmap::new(w, h).unwrap();
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            let (x, y) = (n as u32 % w, n as u32 / w);
            p.copy_from_slice(&[(x * 255 / w) as u8, (y * 255 / h) as u8, if (x / 20 + y / 20) % 2 == 0 { 230 } else { 90 }, 255]);
        }
        Sheet::new(m)
    }
    fn flight() -> Flight {
        Flight { window: Rect::new(100.0, 40.0, 400.0, 260.0), slot: Rect::new(520.0, 420.0, 30.0, 30.0) }
    }
    fn at(t: f32) -> Vec<u8> {
        let mut px = vec![9u8; 640 * 480 * 4];
        flight().draw(t, &sheet(400, 260), &mut px, 640, 480, (0, 480));
        px
    }

    #[test]
    fn pencereden_baslar_simgede_biter() {
        let (a, z) = (at(0.0), at(1.0));
        let i = |x: usize, y: usize| (y * 640 + x) * 4;
        // Basta goruntu pencerenin tam yerindedir, piksel piksel.
        assert_eq!(a[i(300, 170)..][..4], sheet(400, 260).0[0].data()[(130 * 400 + 200) * 4..][..4]);
        assert!(a[i(101, 41) + 3] == 255 && a[i(498, 298) + 3] == 255 && a[i(98, 100) + 3] == 0 && a[i(300, 302) + 3] == 0);
        assert!(z.iter().all(|v| *v == 0), "sonda ekranda hicbir sey kalmaz");
    }

    /// Ortada bir huni olur: asagi indikce daralir, hic kopmaz, simgenin altina gecmez.
    #[test]
    fn huni_gibi_akar() {
        for t in [0.3, 0.5, 0.7, 0.85] {
            let px = at(t);
            let wide: Vec<(usize, usize)> = (0..480).map(|y| (y, (0..640).filter(|x| px[(y * 640 + x) * 4 + 3] > 40).count())).filter(|r| r.1 > 0).collect();
            assert!(!wide.is_empty() && wide.last().unwrap().0 < 450, "{t}");
            assert!(wide.windows(2).all(|p| p[1].0 == p[0].0 + 1), "{t}: arada bosluk");
            assert!(wide.windows(2).all(|p| p[1].1 <= p[0].1 + 1), "{t}: asagi dogru genisliyor");
        }
    }

    /// `BUGU_RESIM` klasorune ara kareleri yazar; sureyi de olcer.
    #[test]
    #[ignore]
    fn kareler() {
        let dir = std::env::var("BUGU_RESIM").unwrap();
        // Gercek bir resimle: 400x260 ham BGRA
        let real = |t: f32| {
            let m = Pixmap::from_vec(std::fs::read(format!("{dir}/pencere.raw")).unwrap(), tiny_skia::IntSize::from_wh(400, 260).unwrap()).unwrap();
            let mut px = vec![0u8; 640 * 480 * 4];
            flight().draw(t, &Sheet::new(m), &mut px, 640, 480, (0, 480));
            px
        };
        for n in 0..6 {
            std::fs::write(format!("{dir}/genie{n}.raw"), real([0.0, 0.2, 0.4, 0.6, 0.75, 0.9][n])).unwrap();
        }
        let (s, f) = (sheet(1920, 1040), Flight { window: Rect::new(0.0, 0.0, 1920.0, 1040.0), slot: Rect::new(900.0, 1030.0, 30.0, 30.0) });
        let mut px = vec![0u8; 1920 * 1080 * 4];
        let t = std::time::Instant::now();
        (0..30).for_each(|n| { f.draw(n as f32 / 30.0, &s, &mut px, 1920, 1080, (0, 1080)); });
        println!("tam ekran kare: {:.2} ms", t.elapsed().as_secs_f32() * 1000.0 / 30.0);
    }

    /// Yalnizca degisen satirlari yazmak, her seyi yeniden cizmekle ayni sonucu verir.
    #[test]
    fn degisen_satirlar_yeter() {
        let s = sheet(400, 260);
        let mut px = vec![0u8; 640 * 480 * 4];
        let mut old = (0, 480);
        for i in 0..=20 {
            let t = i as f32 / 20.0;
            old = flight().draw(t, &s, &mut px, 640, 480, old);
            assert!(px == at(t), "{t}");
        }
    }

    /// Buyutulmus 1440p pencerede bir kare ne kadar surer?
    #[test]
    #[ignore]
    fn sure() {
        let s = Sheet::new({ let mut m = Pixmap::new(2560, 1390).unwrap(); m.data_mut().fill(200); m });
        let f = Flight { window: Rect::new(0.0, 0.0, 2560.0, 1390.0), slot: Rect::new(1300.0, 1380.0, 40.0, 40.0) };
        let mut px = vec![0u8; 2560 * 1440 * 4];
        let (mut worst, mut old) = (0.0f64, (0, 1440));
        let all = std::time::Instant::now();
        for i in 0..=60 {
            let t = std::time::Instant::now();
            old = f.draw(i as f32 / 60.0, &s, &mut px, 2560, 1440, old);
            worst = worst.max(t.elapsed().as_secs_f64());
        }
        println!("sure: ortalama {:.2} ms, en kotu {:.2} ms", all.elapsed().as_secs_f64() * 1000.0 / 61.0, worst * 1000.0);
    }
}
