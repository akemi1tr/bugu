//! Buğu'nun kendi arka planlari. Resim dosyasi yoktur: her piksel hesapla cizilir, bu yuzden her
//! ekranda bire bir boydadir ve programi buyutmez. Yalnizca secilince bir kez calisir.
//! Yeni sahne eklemek icin: `Scene`e bir ad, `Scene::ALL`a bir satir, `Scene::at`e rengi.

use crate::gfx::Rgba;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Gate,
    Snow,
    Aurora,
    Halo,
    Neon,
    Planet,
    Dunes,
    Silk,
}

type C = [f32; 3];

/// Temanin renkleri; yalnizca `Silk` kullanir.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tone {
    pub dark: Rgba,
    pub accent: Rgba,
}

fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ (s as u32).wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// `a`dan `b`ye giderken 0'dan 1'e
fn step(a: f32, b: f32, x: f32) -> f32 {
    ease((x - a) / (b - a))
}
fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn add(a: C, b: C, k: f32) -> C {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn rgb(r: u8, g: u8, b: u8) -> C {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// Yumusak rastgelelik, 0..1
fn noise(x: f32, y: f32, s: i32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (ease(x - ix), ease(y - iy));
    let (ix, iy) = (ix as i32, iy as i32);
    let top = hash(ix, iy, s) * (1.0 - fx) + hash(ix + 1, iy, s) * fx;
    let low = hash(ix, iy + 1, s) * (1.0 - fx) + hash(ix + 1, iy + 1, s) * fx;
    top * (1.0 - fy) + low * fy
}

fn fbm(mut x: f32, mut y: f32, s: i32, n: i32) -> f32 {
    let (mut sum, mut k, mut all) = (0.0, 0.5, 0.0);
    for i in 0..n {
        sum += k * noise(x, y, s + i);
        all += k;
        k *= 0.5;
        (x, y) = (x * 2.03 + 11.7, y * 2.01 + 5.3);
    }
    sum / all
}

/// Dag siluetinin ust kenari
fn ridge(x: f32, s: i32, freq: f32, n: i32) -> f32 {
    let mut sum = 0.0;
    let (mut f, mut k, mut all) = (freq, 0.5, 0.0);
    for i in 0..n {
        sum += k * (1.0 - (2.0 * noise(x * f, 0.5, s + i) - 1.0).abs());
        all += k;
        k *= 0.48;
        f *= 2.1;
    }
    sum / all
}

/// Kenari yumusatilmis kutu: icinde 1
fn slab(x: f32, y: f32, l: f32, t: f32, r: f32, b: f32, e: f32) -> f32 {
    ((x - l).min(r - x).min(y - t).min(b - y) / e + 0.5).clamp(0.0, 1.0)
}

/// Gokyuzune serpilmis yildizlar
fn stars(x: f32, y: f32, cell: f32, rate: f32, s: i32, px: f32) -> f32 {
    let (gx, gy) = ((x / cell).floor(), (y / cell).floor());
    let (ix, iy) = (gx as i32, gy as i32);
    if hash(ix, iy, s) > rate {
        return 0.0;
    }
    let (cx, cy) = ((gx + 0.2 + 0.6 * hash(ix, iy, s + 1)) * cell, (gy + 0.2 + 0.6 * hash(ix, iy, s + 2)) * cell);
    // Kucuk onizlemede yildizlar kar gibi buyumesin.
    let r = px.min(0.0012) * (0.55 + 0.9 * hash(ix, iy, s + 3).powi(3));
    let d = (x - cx).hypot(y - cy);
    let glow = (1.0 - d / (r * 3.5)).max(0.0).powi(3) * 0.35;
    ((1.0 - (d - r) / (r * 0.8)).clamp(0.0, 1.0) + glow) * (0.35 + 0.65 * hash(ix, iy, s + 4))
}

/// Yan yana cam agaclari: (x, y) agacin icindeyse 1. `base`: dibin yeri
fn pines(x: f32, y: f32, gap: f32, tall: f32, base: f32, s: i32, px: f32) -> f32 {
    let mut in_ = 0.0f32;
    let i = (x / gap).floor() as i32;
    for n in i - 1..=i + 1 {
        let h = tall * (0.55 + 0.6 * hash(n, 1, s));
        let cx = (n as f32 + 0.25 + 0.5 * hash(n, 2, s)) * gap;
        let t = (y - (base - h)) / h;
        if !(0.0..=1.05).contains(&t) {
            continue;
        }
        // Kat kat dallar: her katta yeniden daralir.
        let k = 7.0;
        let saw = (t * k).fract();
        let wide = h * 0.24 * t.powf(0.85) * (0.62 + 0.38 * saw);
        let rough = 1.0 + 0.22 * (noise(y / px * 0.35, n as f32 * 7.0, s) - 0.5);
        in_ = in_.max(((wide * rough - (x - cx).abs()) / px + 0.5).clamp(0.0, 1.0));
    }
    in_
}

impl Scene {
    /// (sahne, dosyada ve menude kullanilan ad)
    pub const ALL: [(Scene, &'static str); 8] = [
        (Scene::Gate, "Kızıl Güneş"),
        (Scene::Snow, "Karlı Gece"),
        (Scene::Aurora, "Kutup Işığı"),
        (Scene::Halo, "Hale"),
        (Scene::Neon, "Neon Yol"),
        (Scene::Planet, "Gezegen"),
        (Scene::Dunes, "Kumullar"),
        (Scene::Silk, "İpek (temanın rengi)"),
    ];

    /// `x`: 0..en/boy orani, `y`: 0 ust, 1 alt. `px`: bir pikselin boyu.
    fn at(self, x: f32, y: f32, wide: f32, px: f32, tone: &Tone) -> C {
        let mid = wide / 2.0;
        match self {
            Scene::Gate => {
                let paper = fbm(x * 3.0, y * 3.0, 3, 4);
                let grain = hash((x / px) as i32, (y / px) as i32, 9) - 0.5;
                let far = ((x - mid) / mid).powi(2) * 0.6 + (y - 0.45).powi(2);
                let mut c = mix(rgb(244, 232, 214), rgb(224, 205, 182), far * 0.9 + (paper - 0.5) * 0.7);
                c = add(c, [1.0, 1.0, 1.0], grain * 0.018);
                // Gunes: kuru firca dokulu
                let (sx, sy, sr) = (mid, 0.40, 0.255);
                let d = (x - sx).hypot(y - sy);
                let edge = sr + (fbm(x * 26.0, y * 26.0, 21, 3) - 0.5) * 0.016;
                let dry = step(0.60, 0.78, fbm(x * 5.0 + y * 2.0, y * 60.0, 33, 3)) * step(sr * 0.2, sr, d) * 0.5;
                let sun = ((edge - d) / (px * 2.5) + 0.5).clamp(0.0, 1.0) * (1.0 - dry);
                let red = mix(rgb(226, 58, 42), rgb(190, 26, 28), (y - sy + sr) / (2.0 * sr) + (paper - 0.5));
                c = mix(c, red, sun * 0.96);
                // Murekkep daglar, eteklerinde sis
                let water = 0.80;
                for (n, (base, amp, freq, k, tone)) in [(0.70, 0.26, 1.5, 0.34, rgb(120, 104, 100)), (0.76, 0.20, 2.2, 0.62, rgb(70, 58, 60))].into_iter().enumerate() {
                    // Ortasi alcak: gunesin ve kapinin onu acik kalsin
                    let open = 0.25 + 0.75 * step(0.12, 0.62, (x - mid).abs());
                    let top = base - amp * open * ridge(x + n as f32 * 3.7, 41 + n as i32 * 9, freq, 5);
                    let below = (y - top) / 0.16;
                    if y > top - px && y < water {
                        let wash = (-below * 1.1).exp() * (0.75 + 0.5 * fbm(x * 9.0, y * 14.0, 51, 3));
                        c = mix(c, tone, ((y - top) / px + 0.5).clamp(0.0, 1.0) * wash * k * 1.5);
                    }
                }
                // Su: yansima ve ince cizgiler
                if y > water {
                    let k = (y - water) / (1.0 - water);
                    let wob = (fbm(x * 7.0, y * 90.0, 61, 3) - 0.5) * 0.06 * (0.3 + k);
                    let my = water - (y - water) * 1.15;
                    let d = (x + wob - sx).hypot(my - sy);
                    c = mix(c, rgb(196, 176, 158), 0.45);
                    c = mix(c, rgb(206, 70, 54), ((sr - d) / 0.012).clamp(0.0, 1.0) * 0.55 * (1.0 - k * 0.5));
                    let line = step(0.66, 0.80, noise(x * 5.0, y * 130.0, 71));
                    c = mix(c, rgb(246, 236, 220), line * 0.35);
                    c = mix(c, rgb(120, 96, 88), k * 0.28);
                }
                // Kapi (torii); suda titreyen golgesi
                let gate = |x: f32, y: f32, e: f32| {
                    let gx = x - mid;
                    let top = 0.462 + 0.026 * (1.0 - (gx / 0.235).powi(2));
                    let lid = slab(gx.abs(), y, -1.0, top, 0.232, top + 0.026, e);
                    let lid2 = slab(gx.abs(), y, -1.0, top + 0.031, 0.206, top + 0.046, e);
                    let bar = slab(gx.abs(), y, -1.0, 0.582, 0.176, 0.602, e);
                    let mid_ = slab(gx.abs(), y, -1.0, top + 0.04, 0.012, 0.59, e);
                    let lean = 0.128 + (y - 0.5) * 0.045;
                    let leg = slab((gx.abs() - lean).abs(), y, -1.0, top + 0.03, 0.0125 + (y - 0.5) * 0.006, water + 0.012, e);
                    let foot = slab((gx.abs() - lean).abs(), y, -1.0, water - 0.022, 0.0185, water + 0.012, e);
                    lid.max(lid2).max(bar).max(mid_).max(leg).max(foot)
                };
                let ink = mix(rgb(30, 20, 22), rgb(58, 30, 30), fbm(x * 40.0, y * 8.0, 81, 2));
                if y > water {
                    let k = (y - water) / (1.0 - water);
                    let wob = (fbm(x * 4.0, y * 110.0, 91, 2) - 0.5) * 0.05 * (0.2 + k);
                    c = mix(c, ink, gate(x + wob, water - (y - water) * 1.35, 0.008) * 0.62 * (1.0 - k * 0.75));
                }
                c = mix(c, ink, gate(x, y, px * 1.4));
                // Kuslar
                for (bx, by, s) in [(mid + 0.33, 0.20, 0.020), (mid + 0.385, 0.165, 0.014), (mid + 0.29, 0.145, 0.012), (mid - 0.42, 0.26, 0.013), (mid - 0.375, 0.235, 0.010)] {
                    let (dx, dy) = ((x - bx) / s, (y - by) / s);
                    if dx.abs() < 1.0 && dy.abs() < 1.0 {
                        let wing = -0.42 * (dx.abs() * std::f32::consts::PI).sin().powf(0.8) + 0.16 * dx.abs();
                        let w = 0.10 * (1.0 - dx.abs()) + 0.03;
                        c = mix(c, ink, ((w - (dy - wing).abs()) * s / px + 0.5).clamp(0.0, 1.0));
                    }
                }
                // Murekkep sicramalari
                for (cell, rate, s) in [(0.075, 0.10, 101), (0.032, 0.05, 111)] {
                    let (gx, gy) = ((x / cell).floor(), (y / cell).floor());
                    let (ix, iy) = (gx as i32, gy as i32);
                    if hash(ix, iy, s) < rate {
                        let r = cell * (0.02 + 0.10 * hash(ix, iy, s + 1).powi(3));
                        let d = (x - (gx + 0.5) * cell).hypot(y - (gy + 0.5) * cell);
                        let k = if hash(ix, iy, s + 2) < 0.4 { rgb(196, 40, 34) } else { ink };
                        c = mix(c, k, ((r - d) / px + 0.5).clamp(0.0, 1.0) * 0.8);
                    }
                }
                c
            }
            Scene::Snow => {
                let mut c = mix(rgb(8, 16, 40), rgb(38, 78, 128), step(0.0, 0.72, y));
                c = mix(c, rgb(120, 158, 200), step(0.45, 0.80, y) * 0.55);
                c = add(c, [0.9, 0.95, 1.0], stars(x, y, 0.028, 0.30, 5, px) * (1.0 - step(0.25, 0.6, y)));
                let (mx, my) = (wide * 0.74, 0.21);
                let d = (x - mx).hypot(y - my);
                c = add(c, rgb(170, 200, 255), (-d * 6.0).exp() * 0.42 + (-d * 26.0).exp() * 0.35);
                let moon = ((0.052 - d) / (px * 1.6) + 0.5).clamp(0.0, 1.0);
                let spots = fbm((x - mx) * 34.0, (y - my) * 34.0, 13, 3);
                c = mix(c, mix(rgb(250, 248, 236), rgb(206, 212, 224), step(0.45, 0.7, spots)), moon);
                // Karli daglar
                for (n, (base, amp, freq)) in [(0.70, 0.36, 1.25), (0.76, 0.26, 1.9)].into_iter().enumerate() {
                    let f = |x: f32| base - amp * ridge(x + 2.0 + n as f32 * 5.1, 201 + n as i32 * 13, freq, 6);
                    let top = f(x);
                    if y > top - px {
                        let slope = (f(x + 0.006) - f(x - 0.006)) / 0.012;
                        let deep = (y - top) / 0.22;
                        // Isik sag ustten gelir; golgeli yamaclar koyudur.
                        let lit = (0.55 - slope * 0.32 + (fbm(x * 30.0, y * 30.0 + slope, 221, 3) - 0.5) * 0.7).clamp(0.0, 1.0);
                        let rock = mix(rgb(30, 48, 82), rgb(58, 86, 128), lit);
                        let ice = mix(rgb(96, 130, 178), rgb(226, 238, 252), lit);
                        let cover = 1.0 - step(0.25, 0.95, deep + (fbm(x * 18.0, y * 22.0, 231, 3) - 0.5) * 0.9);
                        let mut m = mix(rock, ice, cover);
                        m = mix(m, rgb(126, 164, 206), (0.42 - n as f32 * 0.16) + step(0.2, 1.4, deep) * 0.45);
                        c = mix(c, m, ((y - top) / px + 0.5).clamp(0.0, 1.0));
                    }
                }
                // Ormanlar, uzaktan yakina koyulasir
                for (n, (gap, tall, base, col)) in [(0.018, 0.07, 0.775, rgb(74, 108, 150)), (0.030, 0.13, 0.82, rgb(38, 64, 102)), (0.052, 0.24, 0.90, rgb(14, 28, 54))].into_iter().enumerate() {
                    let ground = base + 0.02 * (x * 2.3 + n as f32).sin();
                    let t = pines(x, y, gap, tall, ground, 251 + n as i32 * 7, px);
                    let frost = step(0.52, 0.72, fbm(x * 90.0, y * 60.0, 261, 2)) * 0.55;
                    c = mix(c, mix(col, rgb(196, 216, 240), frost), t);
                    if y > ground - 0.006 {
                        let snow = mix(rgb(150, 182, 220), rgb(86, 122, 172), step(0.0, 0.16, y - ground) + (fbm(x * 6.0, y * 20.0, 271, 3) - 0.5) * 0.6);
                        c = mix(c, snow, ((y - ground + 0.006) / 0.006).clamp(0.0, 1.0));
                    }
                }
                // Isigi yanan kulube
                let (hx, hy) = (wide * 0.27, 0.905);
                let (dx, dy) = (x - hx, y - hy);
                c = add(c, rgb(255, 176, 84), (-(dx * dx * 1.0 + dy * dy * 5.0).sqrt() * 13.0).exp() * 0.75);
                let wall = slab(dx, dy, -0.062, -0.052, 0.062, 0.022, px * 1.3);
                c = mix(c, mix(rgb(52, 32, 26), rgb(34, 22, 22), noise(dx * 8.0, dy * 160.0, 281)), wall);
                for wx in [-0.030, 0.030] {
                    let w = slab(dx - wx, dy, -0.013, -0.036, 0.013, -0.010, px * 1.3);
                    let bar = slab((dx - wx).abs(), dy, -1.0, -1.0, 0.0012, 1.0, px).max(slab(dx, (dy + 0.023).abs(), -1.0, -1.0, 1.0, 0.0012, px));
                    c = mix(c, mix(rgb(255, 214, 128), rgb(120, 66, 30), bar), w);
                }
                let roof = ((0.050 - (dy + 0.052).abs() * 0.0 - (dx.abs() * 0.62) - (-(dy + 0.046))) / px * 0.8 + 0.5).clamp(0.0, 1.0) * (((-0.044 - dy) / px + 0.5).clamp(0.0, 1.0));
                c = mix(c, mix(rgb(238, 246, 255), rgb(168, 196, 230), step(-0.09, -0.044, dy)), roof);
                // Kar taneleri
                for (cell, s, r, a) in [(0.022, 301, 1.0, 0.45), (0.05, 311, 1.7, 0.65), (0.13, 321, 3.4, 0.42)] {
                    let (gx, gy) = ((x / cell).floor(), (y / cell).floor());
                    let (ix, iy) = (gx as i32, gy as i32);
                    if hash(ix, iy, s) < 0.42 {
                        let p = ((gx + 0.15 + 0.7 * hash(ix, iy, s + 1)) * cell, (gy + 0.15 + 0.7 * hash(ix, iy, s + 2)) * cell);
                        let r = r * 0.00105 * (0.6 + 0.8 * hash(ix, iy, s + 3));
                        c = mix(c, [1.0, 1.0, 1.0], (1.0 - (x - p.0).hypot(y - p.1) / (r * 1.6)).clamp(0.0, 1.0) * a);
                    }
                }
                c
            }
            Scene::Aurora => {
                let shore = 0.74;
                let sky = |x: f32, y: f32, soft: f32| {
                    let mut c = mix(rgb(3, 7, 22), rgb(14, 40, 66), step(0.0, 0.8, y));
                    c = add(c, [0.95, 0.98, 1.0], stars(x, y, 0.024, 0.34, 405, px) * soft);
                    for (n, (y0, k)) in [(0.50, 1.0), (0.40, 0.8), (0.58, 0.55)].into_iter().enumerate() {
                        let s = 411 + n as i32 * 17;
                        let bend = y0 + 0.17 * (fbm(x * 1.15 + n as f32 * 4.0, 0.3, s, 3) - 0.5) * 2.0 + 0.03 * (x * 7.0 + n as f32).sin();
                        let up = bend - y;
                        // Alt kenari keskin, yukari dogru sonen perde
                        let body = if up > 0.0 { (-up * 5.2).exp() } else { (up * 60.0).exp() };
                        let rays = 0.45 + 0.95 * fbm(x * 26.0 + 3.0 * bend, y * 0.9, s + 5, 3).powf(1.5);
                        let gate = step(0.30, 0.62, fbm(x * 1.7 + 9.0 * n as f32, 1.7, s + 9, 2));
                        let col = mix(rgb(72, 255, 170), rgb(150, 96, 255), step(0.02, 0.30, up));
                        c = add(c, col, body * rays * gate * k * 0.72);
                    }
                    c
                };
                let hill = |x: f32| shore - 0.19 * ridge(x + 1.3, 451, 1.5, 6) * (0.45 + 0.55 * step(0.1, 0.9, (x - mid * 0.9).abs()));
                let land = |x: f32, y: f32, c: C| {
                    let top = hill(x);
                    let snow = step(0.5, 0.72, fbm(x * 40.0, y * 34.0, 461, 3)) * (1.0 - step(0.0, 0.09, y - top));
                    let rock = mix(rgb(6, 14, 26), rgb(98, 152, 160), snow * 0.65);
                    mix(c, rock, ((y - top) / px + 0.5).clamp(0.0, 1.0))
                };
                if y < shore {
                    let c = land(x, y, sky(x, y, 1.0));
                    let trees = pines(x, y, 0.017, 0.062, shore + 0.004, 471, px);
                    mix(c, rgb(3, 9, 16), trees)
                } else {
                    let k = (y - shore) / (1.0 - shore);
                    let wob = (fbm(x * 5.0, y * 70.0, 481, 3) - 0.5) * 0.045 * (0.15 + k);
                    let my = shore - (y - shore) * 1.55;
                    let mut c = land(x + wob, my + wob * 0.6, sky(x + wob, my, 0.2));
                    c = mix(c, rgb(3, 9, 16), pines(x + wob, my, 0.017, 0.062, shore + 0.004, 471, 0.004));
                    c = mix(c, rgb(6, 18, 34), 0.24 + k * 0.42);
                    add(c, rgb(130, 220, 210), step(0.70, 0.86, noise(x * 9.0, y * 170.0, 491)) * 0.05)
                }
            }
            Scene::Halo => {
                let (dx, dy) = (x - mid, y - 0.44);
                let d = dx.hypot(dy);
                let a = dy.atan2(dx);
                let r = 0.235;
                let smoke = fbm(x * 2.6 + 0.6 * fbm(x * 3.0, y * 3.0, 501, 3), y * 2.6 - 0.4, 511, 5);
                let mut c = add(rgb(5, 5, 7), [0.92, 0.95, 1.0], step(0.42, 0.95, smoke) * 0.11 * (1.2 - d));
                // Halkanin cevresindeki pariltili taç
                let ray = fbm(a * 5.5 + 40.0, d * 1.6, 521, 4) * 0.7 + fbm(a * 24.0 + 80.0, d * 2.0, 531, 3) * 0.5;
                let out = (d - r).max(0.0);
                let crown = (-out * (15.0 - 9.0 * ray)).exp() * if d > r { 1.0 } else { 0.0 };
                c = add(c, [0.92, 0.95, 1.0], crown * (0.18 + 0.62 * ray));
                c = add(c, [1.0, 0.99, 0.96], (-((d - r).abs() * 210.0)).exp() * 1.05 + (-((d - r).abs() * 38.0)).exp() * 0.34);
                // Tek noktada parlayan isik
                let (jx, jy) = (mid + r * 0.72, 0.44 - r * 0.694);
                let j = (x - jx).hypot(y - jy);
                c = add(c, [1.0, 0.98, 0.94], (-j * 26.0).exp() * 1.3 + (-j * 7.0).exp() * 0.22);
                let flare = (-(((x - jx) + (y - jy)) * 0.7).abs() * 240.0 - j * 9.0).exp() + (-(((x - jx) - (y - jy)) * 0.7).abs() * 240.0 - j * 9.0).exp();
                c = add(c, [1.0, 0.98, 0.94], flare * 0.55);
                // Icinin karanligi
                let hole = ((r - 0.002 - d) / (px * 2.0) + 0.5).clamp(0.0, 1.0);
                c = mix(c, add(rgb(3, 3, 5), [0.5, 0.55, 0.65], (-(r - d).max(0.0) * 26.0).exp() * 0.14), hole * 0.96);
                // Savrulan toz
                for (cell, rate, s) in [(0.035, 0.16, 541), (0.09, 0.14, 551)] {
                    c = add(c, [0.95, 0.96, 1.0], stars(x, y, cell, rate, s, px * 1.5) * 0.55 * (1.0 - hole));
                }
                let mist = step(0.70, 1.05, y + (fbm(x * 3.2, y * 5.0, 561, 4) - 0.5) * 0.30);
                add(c, rgb(150, 158, 176), mist * 0.17)
            }
            Scene::Neon => {
                let line = 0.60;
                if y < line {
                    let t = y / line;
                    let mut c = mix(rgb(10, 5, 32), rgb(84, 18, 104), step(0.1, 0.85, t));
                    c = mix(c, rgb(255, 84, 140), step(0.66, 1.05, t) * 0.62);
                    c = add(c, [1.0, 0.95, 1.0], stars(x, y, 0.030, 0.28, 601, px) * (1.0 - step(0.35, 0.85, t)));
                    let (sx, sy, r) = (mid, 0.385, 0.205);
                    let d = (x - sx).hypot(y - sy);
                    c = add(c, rgb(255, 70, 150), (-(d - r).max(0.0) * 9.0).exp() * 0.42 * (d > r) as u8 as f32);
                    let v = (y - sy + r) / (2.0 * r);
                    // Asagi indikce kalinlasan bosluklar
                    let band = (v * 11.0).fract();
                    let cut = if v > 0.45 { ((band - (0.10 + (v - 0.45) * 0.75)) * 2.0 * r / 11.0 / px + 0.5).clamp(0.0, 1.0) } else { 1.0 };
                    let sun = ((r - d) / px + 0.5).clamp(0.0, 1.0) * cut;
                    c = mix(c, mix(rgb(255, 226, 110), rgb(255, 48, 142), step(0.05, 0.9, v)), sun);
                    for (n, (amp, col, rim)) in [(0.15, rgb(48, 14, 84), rgb(190, 70, 220)), (0.10, rgb(20, 7, 48), rgb(74, 220, 255))].into_iter().enumerate() {
                        let open = step(0.18, 0.95, (x - mid).abs());
                        let top = line - amp * open * (0.35 + 0.9 * ridge(x + 3.0 * n as f32, 611 + n as i32 * 9, 2.0, 4));
                        let k = ((y - top) / px + 0.5).clamp(0.0, 1.0);
                        c = mix(c, mix(col, mix(col, rim, 0.35), step(0.0, amp, line - y)), k);
                        c = add(c, rim, (-(y - top).abs() / (px * 1.6)).exp() * 0.75 + (-(y - top).abs() * 60.0).exp() * 0.16);
                    }
                    c
                } else {
                    let z = 1.0 / (y - line + 0.0045);
                    let mut c = mix(rgb(40, 8, 70), rgb(8, 3, 24), step(0.0, 0.34, y - line));
                    c = add(c, rgb(255, 60, 150), (-(y - line) * 16.0).exp() * 0.32);
                    let glow = |v: f32, w: f32| (-(v / w).powi(2)).exp() + 0.24 * (-(v / (w * 5.0)).abs()).exp();
                    // Yanlarda izgara, ortada yol
                    let gx = (x - mid) * z;
                    let road = 1.55;
                    let near = (y - line).max(0.0);
                    let w = (px * z * 1.1).max(0.012);
                    if gx.abs() > road {
                        let cell = 1.15;
                        let fx = ((gx.abs() - road) / cell).fract();
                        let vx = fx.min(1.0 - fx) * cell;
                        let fz = (z * 0.42).fract();
                        let vz = fz.min(1.0 - fz) / 0.42;
                        let wz = (px * z * z * 1.2).max(0.02);
                        let fade = (near * 9.0).min(1.0);
                        c = add(c, rgb(66, 214, 255), glow(vx, w) * 0.85 * fade);
                        c = add(c, rgb(236, 74, 255), glow(vz, wz) * 0.75 * fade * step(0.0, 0.03, near));
                    } else {
                        c = mix(rgb(26, 10, 46), rgb(9, 5, 20), step(0.0, 0.30, near));
                        // Gunesin yola dusen yansimasi
                        let wet = 0.35 + 0.65 * fbm(x * 30.0, y * 90.0, 631, 3);
                        c = add(c, rgb(255, 96, 140), (-(gx / 0.62).powi(2)).exp() * wet * (0.44 - near * 0.7).max(0.0));
                        if (z * 0.30).fract() < 0.46 {
                            c = add(c, rgb(255, 236, 200), glow(gx, 0.035f32.max(w)) * (near * 12.0).min(1.0) * 0.95);
                        }
                    }
                    let side = (gx.abs() - road).abs();
                    add(c, rgb(255, 70, 170), glow(side, 0.04f32.max(w * 1.4)) * 1.05 * (near * 14.0).min(1.0))
                }
            }
            Scene::Planet => {
                let warp = fbm(x * 2.0, y * 2.0, 701, 4);
                let cloud = fbm(x * 1.7 + warp * 1.6, y * 2.1 - warp, 711, 5);
                let mut c = mix(rgb(4, 5, 16), rgb(38, 22, 78), step(0.40, 0.85, cloud) * 0.85);
                c = add(c, rgb(26, 92, 150), step(0.52, 0.90, fbm(x * 2.3 - 3.0, y * 1.9 + warp, 721, 5)) * 0.42);
                for (cell, rate, s) in [(0.018, 0.30, 731), (0.055, 0.30, 741), (0.16, 0.30, 751)] {
                    c = add(c, [0.96, 0.97, 1.0], stars(x, y, cell, rate, s, px * if cell > 0.1 { 1.7 } else { 1.0 }) * 0.9);
                }
                let (cx, cy, r) = (wide * 0.66, 0.50, 0.235);
                let (dx, dy) = (x - cx, y - cy);
                // Halka duzlemi egik durur.
                let (sn, cs) = (-0.36f32).sin_cos();
                let (u, v) = (dx * cs - dy * sn, (dx * sn + dy * cs) / 0.24);
                let ring_r = u.hypot(v);
                let ring = |dim: f32| {
                    let t = (ring_r - r * 1.34) / (r * 0.98);
                    if !(0.0..1.0).contains(&t) {
                        return 0.0;
                    }
                    let grooves = 0.35 + 0.65 * noise(t * 34.0, 0.0, 761) * (0.6 + 0.4 * noise(t * 120.0, 0.0, 771));
                    let gap = 1.0 - 0.92 * (step(0.56, 0.585, t) * (1.0 - step(0.625, 0.65, t)));
                    grooves * gap * step(0.0, 0.04, t) * (1.0 - step(0.90, 1.0, t)) * dim
                };
                let sun = [-0.62f32, -0.46, 0.63];
                let d = dx.hypot(dy);
                let back = v < 0.0;
                let tint = mix(rgb(255, 222, 176), rgb(196, 160, 214), step(r * 1.3, r * 2.3, ring_r));
                // Gezegenin halkaya dusen golgesi
                let shade = {
                    let along = dx * sun[0] + dy * sun[1];
                    let off = (dx * sun[1] - dy * sun[0]).abs();
                    1.0 - 0.85 * step(-r * 0.2, r * 0.3, -along) * (1.0 - step(r * 0.72, r * 0.80, off))
                };
                if back {
                    c = mix(c, tint, ring(0.88) * shade);
                }
                c = add(c, rgb(120, 150, 255), (-(d - r).max(0.0) * 24.0).exp() * 0.24 * (d > r) as u8 as f32);
                if d < r + px {
                    let nz = (r * r - d * d).max(0.0).sqrt() / r;
                    let (nx, ny) = (dx / r, dy / r);
                    let lit = (nx * sun[0] + ny * sun[1] + nz * sun[2]).max(0.0);
                    let lat = dx * sn / r + dy * cs / r;
                    let swirl = fbm(nx * 2.2 + 5.0, lat * 9.0, 781, 4);
                    let bands = fbm(0.7, lat * 7.0 + swirl * 0.8, 791, 4);
                    let mut p = mix(rgb(232, 176, 128), rgb(150, 84, 112), step(0.35, 0.68, bands));
                    p = mix(p, rgb(255, 232, 200), step(0.60, 0.80, fbm(nx * 1.4, lat * 13.0 + swirl, 801, 3)) * 0.7);
                    let mut p = [p[0] * (0.03 + 1.12 * lit), p[1] * (0.03 + 1.08 * lit), p[2] * (0.045 + 1.1 * lit)];
                    p = add(p, rgb(140, 170, 255), (1.0 - nz).powi(3) * 0.5 * (0.15 + lit));
                    // Halkanin gezegene dusen ince golgesi
                    let s = (lat + 0.16 + 0.05 * nx) / 0.035;
                    p = mix(p, [0.02, 0.02, 0.05], (-s * s).exp() * 0.5 * step(0.0, 0.3, lit));
                    c = mix(c, p, ((r - d) / px + 0.5).clamp(0.0, 1.0));
                }
                if !back {
                    c = mix(c, tint, ring(0.92) * shade);
                }
                c
            }
            Scene::Dunes => {
                let mut c = mix(rgb(58, 34, 86), rgb(246, 126, 92), step(0.0, 0.52, y));
                c = mix(c, rgb(255, 208, 138), step(0.34, 0.62, y) * 0.85);
                let (sx, sy) = (wide * 0.34, 0.46);
                let d = (x - sx).hypot(y - sy);
                c = add(c, rgb(255, 186, 110), (-d * 5.0).exp() * 0.42);
                c = mix(c, rgb(255, 246, 214), ((0.060 - d) / (px * 2.0) + 0.5).clamp(0.0, 1.0));
                let cirrus = fbm(x * 1.6 + y * 2.0, y * 15.0, 821, 4);
                c = mix(c, rgb(255, 184, 150), step(0.52, 0.80, cirrus) * 0.45 * (1.0 - step(0.35, 0.5, y)));
                let layers = [
                    (0.555, 0.030, 1.6, rgb(226, 132, 104), rgb(172, 86, 92)),
                    (0.620, 0.055, 1.1, rgb(224, 116, 78), rgb(140, 62, 78)),
                    (0.715, 0.085, 0.85, rgb(206, 92, 60), rgb(98, 42, 62)),
                    (0.850, 0.110, 0.70, rgb(170, 66, 48), rgb(56, 24, 44)),
                ];
                for (n, (base, amp, freq, lit, dark)) in layers.into_iter().enumerate() {
                    let f = |x: f32| {
                        let t = x * freq + n as f32 * 1.93;
                        base + amp * ((t * 2.1).sin() * 0.55 + (t * 3.7 + 1.0).sin() * 0.28 + (noise(t * 1.6, 0.0, 831 + n as i32) - 0.5) * 0.7)
                    };
                    let top = f(x);
                    if y < top - px {
                        continue;
                    }
                    let slope = (f(x + 0.01) - f(x - 0.01)) / 0.02;
                    // Tepenin gunese bakan yani aydinlik; sirt cizgisi asagi dogru kivrilir.
                    let deep = (y - top) / (amp * 2.6);
                    let bend = (x * 5.2 / (1.0 + n as f32 * 0.5) + n as f32 * 2.1 + deep * 1.5 + 0.9 * (noise(x * 1.7, 0.0, 841 + n as i32) - 0.5)).sin() * 0.55 + slope * 1.1;
                    let light = 1.0 - step(-0.03, 0.05 + deep * 0.12, bend);
                    let wind = (((y - top) * 260.0 / (1.0 + n as f32 * 0.7) + 26.0 * fbm(x * 3.0, y * 6.0, 851, 3)).sin() * 0.5 + 0.5) * 0.10;
                    let mut m = mix(dark, lit, (light * 0.85 + 0.12 + wind * (0.4 + light)).min(1.0));
                    m = mix(m, rgb(255, 190, 134), (-(y - top) * 90.0).exp() * 0.5 * light);
                    m = mix(m, rgb(255, 176, 128), 0.30 / (n as f32 + 1.0));
                    c = mix(c, m, ((y - top) / px + 0.5).clamp(0.0, 1.0));
                }
                add(c, [1.0, 1.0, 1.0], (hash((x / px) as i32, (y / px) as i32, 861) - 0.5) * 0.012)
            }
            Scene::Silk => {
                let of = |c: Rgba| rgb(c.0, c.1, c.2);
                let (dark, hi) = (of(tone.dark), of(tone.accent));
                let deep = mix(dark, [0.0, 0.0, 0.0], 0.25);
                let mut c = mix(deep, mix(dark, hi, 0.22), step(-0.2, 1.3, y * 0.8 + x / wide * 0.5));
                for n in 0..7 {
                    let k = n as f32 / 6.0;
                    let t = x * (0.9 + 0.12 * k) + k * 0.9;
                    let mid = 0.22 + 0.60 * k + 0.15 * (t * 1.9 + k * 2.2).sin() + 0.06 * (t * 4.3 - k * 3.0).sin();
                    let thick = 0.10 + 0.07 * (t * 1.3 + 2.0 * k).sin();
                    let v = (y - mid) / thick;
                    if v < -px / thick {
                        continue;
                    }
                    // Kumasin kivrimi: ust kenari parlak, asagisi golgeye doner.
                    let body = (-v * 0.9).exp();
                    let fold = 0.5 + 0.5 * (v * 2.2 + 3.0 * fbm(x * 1.3 + k * 5.0, y * 1.5, 901 + n, 2)).cos();
                    let col = mix(mix(dark, hi, 0.16 + 0.32 * fold), hi, (-v * 7.0).exp() * 0.55);
                    c = mix(c, deep, (1.0 - (v / 2.6).min(1.0)) * 0.30);
                    c = mix(c, col, body * ((v * thick / px) + 0.5).clamp(0.0, 1.0) * (0.34 + 0.4 * k));
                    c = add(c, hi, (-(v * thick).abs() / (px * 1.4)).exp() * 0.24);
                }
                let edge = ((x - mid) / mid).powi(2) * 0.28 + (y - 0.5).powi(2) * 0.5;
                mix(c, [0.0, 0.0, 0.0], edge)
            }
        }
    }

    /// `w` x `h` piksel, BGRA. Isi yarim islemciye bolusturur.
    pub fn render(self, w: u32, h: u32, tone: &Tone) -> Vec<u8> {
        let mut out = vec![255u8; (w * h * 4) as usize];
        let threads = (std::thread::available_parallelism().map_or(2, |n| n.get()) / 2).clamp(1, 6);
        let px = 1.0 / h as f32;
        let row = (w * 4) as usize;
        let rows = (h as usize).div_ceil(threads);
        std::thread::scope(|s| {
            for (n, part) in out.chunks_mut(row * rows).enumerate() {
                s.spawn(move || {
                    for (k, line) in part.chunks_exact_mut(row).enumerate() {
                        let j = n * rows + k;
                        for (i, p) in line.chunks_exact_mut(4).enumerate() {
                            let c = self.at((i as f32 + 0.5) * px, (j as f32 + 0.5) * px, w as f32 * px, px, tone);
                            // Yumusak gecislerde basamak gorunmesin diye yarim tonluk titresim
                            let d = hash(i as i32, j as i32, 7) - 0.5;
                            for (o, v) in p.iter_mut().zip([c[2], c[1], c[0]]) {
                                *o = (v.clamp(0.0, 1.0) * 255.0 + 0.5 + d).clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                });
            }
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_sahne_cizilir_ve_birbirine_benzemez() {
        let t = Tone { dark: Rgba(18, 17, 26, 1.0), accent: Rgba(196, 160, 255, 1.0) };
        let all: Vec<Vec<u8>> = Scene::ALL.iter().map(|s| s.0.render(96, 54, &t)).collect();
        for (n, a) in all.iter().enumerate() {
            assert_eq!(a.len(), 96 * 54 * 4);
            assert!(a.chunks_exact(4).all(|p| p[3] == 255));
            let (lo, hi) = a.chunks_exact(4).fold((255, 0), |m, p| (m.0.min(p[1]), m.1.max(p[1])));
            assert!(hi - lo > 60, "{n}: duz renk");
            assert!(all[n + 1..].iter().all(|b| a != b));
        }
        assert_eq!(all[0], Scene::Gate.render(96, 54, &t), "her seferinde ayni");
    }
}
