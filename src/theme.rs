//! Hazir temalar. Yeni tema eklemek icin `ALL` listesine bir satir yeterli.

use crate::anim::lerp;
use crate::config::Config;
use crate::gfx::Rgba;

/// Bir temanin degistirdigi her sey.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub tint: Rgba,
    pub clear: f32,
    pub accent: Rgba,
}

pub struct Theme {
    pub name: &'static str,
    pub look: Look,
}

const fn t(name: &'static str, tint: (u8, u8, u8), dark: f32, clear: f32, accent: (u8, u8, u8)) -> Theme {
    Theme {
        name,
        look: Look { tint: Rgba(tint.0, tint.1, tint.2, dark), clear, accent: Rgba(accent.0, accent.1, accent.2, 1.0) },
    }
}

pub const ALL: [Theme; 8] = [
    // Renksiz cam, sistem mavisi
    t("macOS", (28, 28, 30), 0.45, 0.85, (64, 156, 255)),
    t("Gece Moru", (18, 17, 26), 0.45, 0.85, (196, 160, 255)),
    t("Okyanus", (9, 20, 32), 0.48, 0.83, (118, 196, 255)),
    t("Orman", (11, 23, 17), 0.48, 0.83, (140, 222, 164)),
    t("Gün Batımı", (31, 16, 14), 0.46, 0.84, (255, 168, 118)),
    t("Sakura", (30, 16, 25), 0.42, 0.86, (255, 172, 206)),
    t("Buz", (24, 34, 44), 0.28, 0.90, (190, 234, 255)),
    t("Mono", (12, 12, 14), 0.62, 0.70, (240, 240, 243)),
];

pub const WALLPAPER: &str = "Duvar kâğıdı";

impl Look {
    pub fn of(c: &Config) -> Self {
        Self { tint: c.tint, clear: c.clear, accent: c.accent }
    }
    pub fn put(self, c: &mut Config) {
        (c.tint, c.clear, c.accent) = (self.tint, self.clear, self.accent);
    }
    pub fn mix(a: Look, b: Look, t: f32) -> Look {
        Look { tint: mix(a.tint, b.tint, t), clear: lerp(a.clear, b.clear, t), accent: mix(a.accent, b.accent, t) }
    }
    /// Duvar kagidinin baskin renginden tema. Saydamlik kullanicinin sectigi gibi kalir.
    pub fn from_wallpaper(hue: Option<f32>, now: Look) -> Self {
        let (tint, accent) = match hue {
            Some(h) => (hsl(h, 0.32, 0.085), hsl(h, 0.92, 0.80)),
            // Renksiz duvar kagidi
            None => (Rgba(15, 15, 18, 1.0), Rgba(228, 231, 238, 1.0)),
        };
        Look { tint: tint.a(now.tint.3), clear: now.clear, accent }
    }
}

/// Su an hangi tema secili?
pub fn current(c: &Config) -> &'static str {
    if c.wallpaper_colors {
        return WALLPAPER;
    }
    // Saydamlik ve koyuluk elle degismis olabilir; temayi renkleri belirler.
    let same = |a: Rgba, b: Rgba| (a.0, a.1, a.2) == (b.0, b.1, b.2);
    ALL.iter().find(|t| same(t.look.tint, c.tint) && same(t.look.accent, c.accent)).map_or("Kendi ayarın", |t| t.name)
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| lerp(x as f32, y as f32, t).round() as u8;
    Rgba(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2), lerp(a.3, b.3, t))
}

/// Vurgu rengi soluk bir tondur (simge ve yazi icin); cami boyarken daha canlisi gerekir.
pub fn vivid(c: Rgba) -> Rgba {
    let l = c.0 as f32 * 0.3 + c.1 as f32 * 0.59 + c.2 as f32 * 0.11;
    let f = |v: u8| (l + (v as f32 - l) * 1.7).round().clamp(0.0, 255.0) as u8;
    Rgba(f(c.0), f(c.1), f(c.2), c.3)
}

/// Bu tonun parlak ve doygun hali.
pub fn bright(hue: f32) -> Rgba {
    hsl(hue, 0.72, 0.5)
}

/// `h` 0..1
fn hsl(h: f32, s: f32, l: f32) -> Rgba {
    let a = s * l.min(1.0 - l);
    let f = |n: f32| {
        let k = (n + h * 12.0) % 12.0;
        ((l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u8
    };
    Rgba(f(0.0), f(8.0), f(4.0), 1.0)
}

/// Resmin baskin renk tonu, 0..1. Neredeyse griyse None.
pub fn dominant(pixels: impl Iterator<Item = (u8, u8, u8)>) -> Option<f32> {
    const N: usize = 36;
    let mut bins = [0.0f32; N];
    let mut count = 0u32;
    for (r, g, b) in pixels {
        let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        let d = hi - lo;
        count += 1;
        if d < 0.04 {
            continue;
        }
        let h = if hi == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if hi == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        // Canli ve parlak yerler gozun gordugu renktir; karanlik kose rengi belirlemesin.
        bins[(h / 6.0 * N as f32) as usize % N] += d * hi.sqrt();
    }
    let sum = |i: usize| bins[(i + N - 1) % N] * 0.5 + bins[i] + bins[(i + 1) % N] * 0.5;
    let best = (0..N).max_by(|a, b| sum(*a).total_cmp(&sum(*b)))?;
    if sum(best) <= 0.012 * count as f32 {
        return None;
    }
    // Komsu kutularla agirlikli ortalama: ton kutu sinirina yapismasin.
    let (l, m, r) = (bins[(best + N - 1) % N], bins[best], bins[(best + 1) % N]);
    let off = (r - l) / (l + m + r).max(1e-6);
    Some(((best as f32 + 0.5 + off * 0.5) / N as f32).rem_euclid(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duvar_kagidi_rengi() {
        let h = |c: (u8, u8, u8)| dominant(std::iter::repeat_n(c, 200));
        let near = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 0.03;
        assert!(near(h((200, 60, 20)), 0.037));
        assert!(near(h((30, 90, 200)), 0.608));
        assert_eq!(h((90, 91, 90)), None);
        assert_eq!(dominant(std::iter::empty()), None);
        // Buyuk karanlik alan + kucuk canli alan: canli olan kazanir.
        let mixed = std::iter::repeat_n((12, 12, 20), 800).chain(std::iter::repeat_n((250, 120, 40), 200));
        assert!(near(dominant(mixed), 0.063));
        // Vurgu her tonda acik kalir: koyu simge ve beyaz yazi yaninda okunur.
        for i in 0..36 {
            let a = Look::from_wallpaper(Some(i as f32 / 36.0), ALL[0].look).accent;
            assert!(a.0 as u32 + a.1 as u32 + a.2 as u32 > 520, "{a:?}");
        }
    }

    #[test]
    fn secili_tema_taninir() {
        let mut c = Config::default();
        assert_eq!(current(&c), "macOS", "varsayilan ayarlar ilk temayla ayni olmali");
        assert_eq!(Look::of(&c), ALL[0].look);
        ALL[2].look.put(&mut c);
        c.clear = 0.7;
        assert_eq!(current(&Config::parse(&c.render())), "Okyanus");
        c.accent = Rgba(1, 2, 3, 1.0);
        assert_eq!(current(&c), "Kendi ayarın");
        c.wallpaper_colors = true;
        assert_eq!(current(&c), WALLPAPER);
    }
}
