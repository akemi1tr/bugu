//! Mevsim susleri: dock'un ustune oturan, adanin altindan sarkan kar, yaprak, isik...
//!
//! Serit bir kez cizilip saklanir; dururken hicbir maliyeti yoktur. Dusen parcalar yalnizca fare
//! dock'a ya da adaya gelince birkac saniye gorunur.
//! Yeni sus eklemek icin: `Kind`e bir ad, `Kind::ALL`a bir satir, `draw`a cizimi.

use crate::anim::lerp;
use crate::date;
use crate::gfx::{Canvas, GlassCache, Rect, Rgba, WHITE};
use std::cell::RefCell;
use std::collections::HashMap;
use tiny_skia::{Path, PathBuilder, Pixmap};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Snow,
    NewYear,
    Blossom,
    Daisy,
    Wave,
    Leaves,
    Ramadan,
    Flags,
    Hearts,
    Gold,
    Pumpkin,
    Berries,
}

/// Ayardaki secim.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Style {
    /// Tarihe gore kendiliginden
    #[default]
    Auto,
    Off,
    Only(Kind),
}

impl Kind {
    /// (sus, ayar dosyasindaki adi, gorunen adi)
    pub const ALL: [(Kind, &'static str, &'static str); 12] = [
        (Kind::Snow, "kar", "Kar"),
        (Kind::NewYear, "yilbasi", "Yılbaşı"),
        (Kind::Blossom, "cicek", "Bahar"),
        (Kind::Daisy, "papatya", "Papatya"),
        (Kind::Wave, "deniz", "Deniz"),
        (Kind::Leaves, "yaprak", "Sonbahar"),
        (Kind::Ramadan, "ramazan", "Ramazan"),
        (Kind::Flags, "bayrak", "Bayram"),
        (Kind::Hearts, "kalp", "Kalpler"),
        (Kind::Gold, "yildiz", "Yıldızlar"),
        (Kind::Pumpkin, "kabak", "Kabaklar"),
        (Kind::Berries, "sarmasik", "Sarmaşık"),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|k| k.0 == self).map_or("", |k| k.2)
    }

    /// O gune yakisan sus.
    pub fn of_day(y: i32, m: u8, d: u8) -> Kind {
        match (m, d) {
            (4, 21..=23) | (5, 17..=19) | (8, 28..=30) | (10, 27..=29) => return Kind::Flags,
            (12, 20..) | (1, ..=4) => return Kind::NewYear,
            _ => {}
        }
        if date::ramadan(y, m, d) {
            return Kind::Ramadan;
        }
        match (m, d) {
            (2, 12..=14) => Kind::Hearts,
            (12 | 1 | 2, _) => Kind::Snow,
            (3 | 4, _) => Kind::Blossom,
            (5 | 6, _) => Kind::Daisy,
            (7 | 8, _) => Kind::Wave,
            _ => Kind::Leaves,
        }
    }
}

impl Style {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "yok" | "hayir" | "hayır" | "kapali" | "kapalı" => Style::Off,
            k => Kind::ALL.iter().find(|a| a.1 == k).map_or(Style::Auto, |a| Style::Only(a.0)),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Style::Auto => "mevsim",
            Style::Off => "yok",
            Style::Only(k) => Kind::ALL.iter().find(|a| a.0 == k).map_or("mevsim", |a| a.1),
        }
    }
    pub fn kind(self, y: i32, m: u8, d: u8) -> Option<Kind> {
        match self {
            Style::Auto => Some(Kind::of_day(y, m, d)),
            Style::Off => None,
            Style::Only(k) => Some(k),
        }
    }
}

/// Her seferinde ayni dizi: sus her cizimde ayni yerde durur.
pub struct Rand(u64);

impl Rand {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn of(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.f())
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[((self.f() * v.len() as f32) as usize).min(v.len() - 1)]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Shape {
    Leaf,
    Oak,
    Petal,
    Heart,
    Star,
    Spark,
    Moon,
    Flag,
    Drop,
    Bulb,
    Lamp,
}

thread_local! {
    static SHAPES: RefCell<HashMap<Shape, Path>> = RefCell::new(HashMap::new());
}

/// Birim boydaki sekiller; ust kenari -0.5, alt kenari 0.5.
fn outline(s: Shape) -> Option<Path> {
    let mut b = PathBuilder::new();
    let star = |b: &mut PathBuilder, n: usize, inner: f32| {
        for i in 0..n * 2 {
            let r = if i % 2 == 0 { 0.5 } else { inner };
            let a = std::f32::consts::PI * i as f32 / n as f32;
            let p = (r * a.sin(), -r * a.cos());
            if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
        }
        b.close();
    };
    match s {
        Shape::Leaf => {
            b.move_to(0.0, -0.5);
            b.cubic_to(0.34, -0.25, 0.30, 0.2, 0.0, 0.5);
            b.cubic_to(-0.30, 0.2, -0.34, -0.25, 0.0, -0.5);
        }
        // Loblu yaprak
        Shape::Oak => {
            b.move_to(0.0, 0.5);
            for (cx, cy, x, y) in [(0.16, 0.36, 0.12, 0.26), (0.46, 0.30, 0.30, 0.08), (0.16, 0.10, 0.17, 0.0), (0.48, -0.10, 0.24, -0.24), (0.12, -0.18, 0.12, -0.28), (0.20, -0.46, 0.0, -0.5)] {
                b.quad_to(cx, cy, x, y);
            }
            for (cx, cy, x, y) in [(-0.20, -0.46, -0.12, -0.28), (-0.12, -0.18, -0.24, -0.24), (-0.48, -0.10, -0.17, 0.0), (-0.16, 0.10, -0.30, 0.08), (-0.46, 0.30, -0.12, 0.26), (-0.16, 0.36, 0.0, 0.5)] {
                b.quad_to(cx, cy, x, y);
            }
            b.close();
        }
        // Ucu ortada, disa dogru genisleyen tac yapragi
        Shape::Petal => {
            b.move_to(0.0, 0.0);
            b.cubic_to(0.30, -0.12, 0.27, -0.5, 0.0, -0.46);
            b.cubic_to(-0.27, -0.5, -0.30, -0.12, 0.0, 0.0);
        }
        Shape::Heart => {
            b.move_to(0.0, 0.46);
            b.cubic_to(-0.62, 0.06, -0.5, -0.44, -0.22, -0.44);
            b.cubic_to(-0.09, -0.44, 0.0, -0.34, 0.0, -0.22);
            b.cubic_to(0.0, -0.34, 0.09, -0.44, 0.22, -0.44);
            b.cubic_to(0.5, -0.44, 0.62, 0.06, 0.0, 0.46);
        }
        Shape::Star => star(&mut b, 5, 0.21),
        Shape::Spark => star(&mut b, 4, 0.13),
        Shape::Moon => {
            b.move_to(0.16, -0.48);
            b.cubic_to(-0.72, -0.52, -0.72, 0.52, 0.16, 0.48);
            b.cubic_to(-0.28, 0.30, -0.28, -0.30, 0.16, -0.48);
        }
        Shape::Flag => {
            b.move_to(-0.42, -0.5);
            b.line_to(0.42, -0.5);
            b.line_to(0.0, 0.5);
            b.close();
        }
        Shape::Drop => {
            b.move_to(-0.5, -0.5);
            b.cubic_to(-0.2, -0.3, -0.1, 0.2, 0.0, 0.5);
            b.cubic_to(0.1, 0.2, 0.2, -0.3, 0.5, -0.5);
            b.close();
        }
        Shape::Bulb => {
            b.move_to(-0.13, -0.5);
            b.line_to(0.13, -0.5);
            b.line_to(0.13, -0.32);
            b.cubic_to(0.46, -0.12, 0.30, 0.34, 0.0, 0.5);
            b.cubic_to(-0.30, 0.34, -0.46, -0.12, -0.13, -0.32);
            b.close();
        }
        Shape::Lamp => {
            b.move_to(0.0, -0.5);
            b.cubic_to(0.06, -0.34, 0.24, -0.34, 0.24, -0.2);
            b.line_to(0.30, -0.2);
            b.line_to(0.22, 0.34);
            b.line_to(0.30, 0.42);
            b.line_to(0.30, 0.5);
            b.line_to(-0.30, 0.5);
            b.line_to(-0.30, 0.42);
            b.line_to(-0.22, 0.34);
            b.line_to(-0.30, -0.2);
            b.line_to(-0.24, -0.2);
            b.cubic_to(-0.24, -0.34, -0.06, -0.34, 0.0, -0.5);
            b.close();
        }
    }
    b.finish()
}

fn put(c: &mut Canvas, s: Shape, at: (f32, f32), size: f32, turn: f32, col: Rgba) {
    SHAPES.with_borrow_mut(|m| {
        if let std::collections::hash_map::Entry::Vacant(e) = m.entry(s) {
            if let Some(p) = outline(s) {
                e.insert(p);
            }
        }
        if let Some(p) = m.get(&s) {
            c.shape(p, at, size, turn, col);
        }
    });
}

fn dot(c: &mut Canvas, at: (f32, f32), r: f32, col: Rgba) {
    c.fill(Rect::new(at.0 - r, at.1 - r, 2.0 * r, 2.0 * r), r, col);
}

fn flower(c: &mut Canvas, at: (f32, f32), size: f32, n: usize, turn: f32, petal: Rgba, heart: Rgba) {
    for i in 0..n {
        put(c, Shape::Petal, at, size, turn + std::f32::consts::TAU * i as f32 / n as f32, petal);
    }
    dot(c, at, size * 0.13, heart);
}

/// Seridin kenarin disina (ust ya da alt) ve icine tasabilecegi yer.
const OUT: f32 = 20.0;
const IN: f32 = 10.0;
/// Uctaki isiklar kesilmesin diye iki yanda kalan bosluk
const SIDE: f32 = 14.0;

/// Suslenecek kenar: `x` boyunca kenarin yuksekligi (koselerde kivrilir) ve disari yonu.
struct Edge {
    w: f32,
    radius: f32,
    /// -1: yukari buyur (dock'un ustu), 1: asagi sarkar (adanin alti)
    dir: f32,
    /// Kenarin resimdeki yuksekligi
    base: f32,
}

impl Edge {
    fn y(&self, x: f32) -> f32 {
        let d = (self.radius - x.min(self.w - x)).clamp(0.0, self.radius);
        let bend = self.radius - (self.radius * self.radius - d * d).max(0.0).sqrt();
        self.base - self.dir * bend
    }
    /// Kenardan `out` kadar disaridaki nokta
    fn at(&self, x: f32, out: f32) -> (f32, f32) {
        (x + SIDE, self.y(x) + self.dir * out)
    }
    /// Kose kivrimindan sonraki bas ve son
    fn span(&self) -> (f32, f32) {
        let a = self.radius * 0.42;
        (a, self.w - a)
    }
    fn curve(&self, a: f32, b: f32, f: impl Fn(f32) -> f32) -> Vec<(f32, f32)> {
        let n = ((b - a) / 3.0).ceil().max(2.0) as usize;
        (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).map(|x| self.at(x, f(x))).collect()
    }
    /// Aralikli yerler: her biri biraz oynatilmis
    fn steps(&self, gap: f32, r: &mut Rand) -> Vec<f32> {
        let (a, b) = self.span();
        let n = ((b - a) / gap).floor().max(1.0) as usize;
        (0..=n).map(|i| a + (b - a) * i as f32 / n as f32 + if i == 0 || i == n { 0.0 } else { r.of(-0.28, 0.28) * gap }).collect()
    }
}

fn snow(c: &mut Canvas, e: &Edge, r: &mut Rand, tall: f32) {
    let (a, b) = e.span();
    let (p1, p2, p3) = (r.of(0.0, 6.0), r.of(0.0, 6.0), r.of(0.0, 6.0));
    let ends = |x: f32| ((x - a) / 22.0).min((b - x) / 22.0).clamp(0.0, 1.0);
    let hill = |x: f32| {
        let v = 0.5 + 0.22 * (x * 0.047 + p1).sin() + 0.16 * (x * 0.11 + p2).sin() + 0.10 * (x * 0.23 + p3).sin();
        ends(x).sqrt() * tall * v.max(0.12)
    };
    if e.dir > 0.0 {
        // Sarkitlar once cizilir, kar bandi koklerini orter.
        for x in e.steps(9.0, r) {
            let l = r.of(4.0, 14.0) * ends(x).max(0.25);
            let p = e.at(x, l / 2.0 - 0.5);
            put(c, Shape::Drop, p, l, 0.0, Rgba(214, 236, 255, 0.82));
            put(c, Shape::Drop, (p.0 - 0.4, p.1 - 0.6), l * 0.55, 0.0, WHITE.a(0.85));
        }
    }
    let mut pts = e.curve(a, b, &hill);
    let mut back = e.curve(a, b, |x| -1.6 - 1.4 * (0.5 + 0.5 * (x * 0.31 + p2).sin()) * ends(x));
    back.reverse();
    pts.extend(back);
    let (hi, lo) = (WHITE, Rgba(205, 226, 246, 1.0));
    if e.dir < 0.0 { c.area(&pts, hi, lo) } else { c.area(&pts, lo, hi) }
}

fn vine(c: &mut Canvas, e: &Edge, wave: f32, width: f32, col: Rgba) -> impl Fn(f32) -> f32 {
    let (a, b) = e.span();
    let f = move |x: f32| 1.2 + wave * (x * 0.085).sin();
    c.line(&e.curve(a, b, f), width, col);
    f
}

/// Iki uc arasinda sarkan ip; `f(x)` = kenardan uzaklik.
fn rope(c: &mut Canvas, e: &Edge, gap: f32, sag: f32, col: Rgba) -> (f32, impl Fn(f32) -> f32) {
    let (a, b) = e.span();
    let n = ((b - a) / gap).round().max(1.0);
    let w = (b - a) / n;
    // Adada asagi sarkar; dock'ta yercekimi iceri ceker, ip kenarin biraz ustunde baslar.
    let (top, k) = if e.dir > 0.0 { (0.5, sag) } else { (5.5, -sag) };
    let f = move |x: f32| {
        let t = ((x - a) / w).fract();
        top + k * 4.0 * t * (1.0 - t)
    };
    c.line(&e.curve(a, b, f), 1.1, col);
    (w, f)
}

fn draw(c: &mut Canvas, e: &Edge, kind: Kind) {
    let mut r = Rand::new(kind as u64 * 977 + (e.dir > 0.0) as u64 * 31 + 7);
    let r = &mut r;
    use std::f32::consts::{PI, TAU};
    // Sekilin basi disari baksin
    let out = if e.dir < 0.0 { 0.0 } else { PI };
    match kind {
        Kind::Snow => snow(c, e, r, 9.0),
        Kind::NewYear => {
            // Cam dali, uzerinde yanan ampuller
            for x in e.steps(3.4, r) {
                let g = r.pick(&[Rgba(38, 92, 62, 1.0), Rgba(52, 118, 78, 1.0), Rgba(30, 76, 52, 1.0)]);
                let p = e.at(x, r.of(0.0, 2.6));
                let t = r.of(-1.25, 1.25);
                c.line(&[p, (p.0 + t.sin() * 6.0, p.1 - t.cos() * 5.0 * -e.dir.signum())], 1.3, g);
            }
            let cols = [Rgba(255, 92, 92, 1.0), Rgba(255, 206, 92, 1.0), Rgba(110, 200, 255, 1.0), Rgba(140, 236, 150, 1.0), Rgba(238, 150, 255, 1.0)];
            for (n, x) in e.steps(25.0, r).into_iter().enumerate() {
                let p = e.at(x, r.of(3.5, 6.0));
                let k = cols[n % cols.len()];
                c.glow(p, 11.0, k.a(0.62));
                put(c, Shape::Bulb, p, 8.0, if e.dir > 0.0 { 0.0 } else { PI } + r.of(-0.3, 0.3), k);
                dot(c, (p.0 - 0.8, p.1 - 0.4), 0.9, WHITE.a(0.85));
            }
        }
        Kind::Blossom => {
            let f = vine(c, e, 1.6, 1.5, Rgba(122, 92, 74, 1.0));
            for x in e.steps(9.0, r) {
                let t = out + r.of(-1.1, 1.1);
                let p = e.at(x, f(x) + 2.6);
                put(c, Shape::Leaf, p, r.of(6.0, 8.5), t, r.pick(&[Rgba(134, 190, 112, 1.0), Rgba(104, 166, 96, 1.0)]));
            }
            for x in e.steps(19.0, r) {
                let p = e.at(x, f(x) + r.of(1.5, 5.0));
                let k = r.pick(&[Rgba(255, 190, 214, 1.0), Rgba(255, 214, 228, 1.0), Rgba(255, 238, 244, 1.0)]);
                flower(c, p, r.of(10.0, 14.0), 5, r.of(0.0, TAU), k, Rgba(236, 110, 150, 1.0));
            }
        }
        Kind::Daisy => {
            for x in e.steps(3.0, r) {
                let (l, t) = (r.of(4.0, 9.5), r.of(-0.5, 0.5));
                let (p, q) = (e.at(x, -0.5), e.at(x + t * l, l));
                c.line(&[p, q], 1.4, r.pick(&[Rgba(96, 168, 82, 1.0), Rgba(126, 194, 98, 1.0), Rgba(74, 142, 74, 1.0)]));
            }
            for x in e.steps(27.0, r) {
                let p = e.at(x, r.of(6.0, 9.5));
                flower(c, p, r.of(10.0, 13.0), 8, r.of(0.0, TAU), WHITE, Rgba(255, 200, 64, 1.0));
            }
        }
        Kind::Wave => {
            let (a, b) = e.span();
            let ends = |x: f32| ((x - a) / 26.0).min((b - x) / 26.0).clamp(0.0, 1.0);
            for (tall, len, at, top, low) in [
                (9.0, 0.072, 0.4, Rgba(74, 164, 214, 0.75), Rgba(34, 108, 176, 0.75)),
                (6.6, 0.094, 2.3, Rgba(122, 212, 236, 0.95), Rgba(52, 146, 208, 0.95)),
            ] {
                // Sivri tepeli, dibi yuvarlak dalga
                let f = |x: f32| ends(x) * tall * (0.42 + 0.58 * (1.0 - (x * len + at).sin().abs()));
                let line = e.curve(a, b, f);
                let mut pts = line.clone();
                let mut back = e.curve(a, b, |_| -1.0);
                back.reverse();
                pts.extend(back);
                if e.dir < 0.0 { c.area(&pts, top, low) } else { c.area(&pts, low, top) }
                c.line(&line, 1.2, WHITE.a(0.72));
            }
            for x in e.steps(34.0, r) {
                dot(c, e.at(x, r.of(9.0, 14.0)), r.of(0.7, 1.5), WHITE.a(0.8));
            }
        }
        Kind::Leaves => {
            let f = vine(c, e, 1.8, 1.4, Rgba(112, 74, 48, 1.0));
            let cols = [Rgba(236, 128, 48, 1.0), Rgba(214, 84, 40, 1.0), Rgba(246, 176, 66, 1.0), Rgba(178, 62, 40, 1.0), Rgba(202, 142, 62, 1.0)];
            for x in e.steps(7.5, r) {
                let t = out + r.of(-1.25, 1.25);
                let p = e.at(x, f(x) + r.of(1.5, 4.0));
                let (s, k) = (r.of(8.0, 12.5), r.pick(&cols));
                put(c, if r.f() < 0.45 { Shape::Oak } else { Shape::Leaf }, p, s, t, k);
                let d = (t.sin() * s * 0.4, -t.cos() * s * 0.4);
                c.line(&[(p.0 - d.0, p.1 - d.1), (p.0 + d.0 * 0.7, p.1 + d.1 * 0.7)], 0.6, Rgba(70, 34, 18, 0.5));
            }
            for x in e.steps(46.0, r) {
                let p = e.at(x, f(x) + 3.0);
                for (dx, dy) in [(0.0, 0.0), (3.4, 1.0), (1.4, -3.0)] {
                    dot(c, (p.0 + dx, p.1 + dy), 1.9, Rgba(206, 40, 44, 1.0));
                    dot(c, (p.0 + dx - 0.6, p.1 + dy - 0.6), 0.6, WHITE.a(0.7));
                }
            }
        }
        Kind::Ramadan => {
            let gold = Rgba(250, 206, 112, 1.0);
            let (w, f) = rope(c, e, 58.0, 4.0, gold.a(0.75));
            let a = e.span().0;
            let n = ((e.w - 2.0 * a) / w).round() as usize;
            for i in 0..n {
                for (k, t) in [0.0, 0.25, 0.5, 0.75].into_iter().enumerate() {
                    let x = a + (i as f32 + t) * w;
                    if i == 0 && k == 0 {
                        continue;
                    }
                    let p = e.at(x, f(x));
                    let hang = |d: f32| (p.0, p.1 + d);
                    match k {
                        0 => {
                            c.glow(hang(4.5), 11.0, gold.a(0.5));
                            put(c, Shape::Lamp, hang(5.0), 11.0, 0.0, Rgba(196, 132, 52, 1.0));
                            put(c, Shape::Lamp, hang(5.6), 6.4, 0.0, Rgba(255, 238, 176, 1.0));
                        }
                        2 => put(c, Shape::Moon, hang(3.6), 9.0, -0.5, gold),
                        _ => put(c, Shape::Star, hang(2.6), 5.4, 0.0, gold.a(0.92)),
                    }
                }
            }
        }
        Kind::Flags => {
            let (_, f) = rope(c, e, 92.0, 3.0, WHITE.a(0.85));
            for (n, x) in e.steps(13.0, &mut Rand::new(3)).into_iter().enumerate() {
                let p = e.at(x, f(x));
                let q = (p.0, p.1 + 4.6);
                if n % 2 == 0 {
                    put(c, Shape::Flag, q, 10.0, 0.0, Rgba(227, 10, 23, 1.0));
                    put(c, Shape::Moon, (q.0 - 0.7, q.1 - 2.2), 3.8, 0.0, WHITE);
                    put(c, Shape::Star, (q.0 + 1.5, q.1 - 2.2), 1.9, 0.3, WHITE);
                } else {
                    put(c, Shape::Flag, q, 10.0, 0.0, Rgba(246, 246, 248, 1.0));
                }
            }
        }
        Kind::Hearts => {
            let (_, f) = rope(c, e, 74.0, 3.6, Rgba(255, 190, 204, 0.8));
            for x in e.steps(16.0, r) {
                let p = e.at(x, f(x));
                let s = r.of(6.5, 10.5);
                let k = r.pick(&[Rgba(255, 92, 122, 1.0), Rgba(255, 138, 164, 1.0), Rgba(226, 48, 88, 1.0), Rgba(255, 184, 200, 1.0)]);
                put(c, Shape::Heart, (p.0, p.1 + s * 0.36), s, r.of(-0.25, 0.25), k);
            }
        }
        Kind::Gold => {
            let gold = Rgba(255, 214, 120, 1.0);
            let f = vine(c, e, 2.2, 0.9, gold.a(0.8));
            for x in e.steps(13.0, r) {
                let p = e.at(x, f(x) + r.of(0.0, 6.0));
                let s = r.of(5.0, 10.0);
                c.glow(p, s * 1.2, gold.a(0.4));
                put(c, if r.f() < 0.5 { Shape::Spark } else { Shape::Star }, p, s, r.of(-0.3, 0.3), r.pick(&[gold, Rgba(255, 238, 190, 1.0), Rgba(238, 178, 74, 1.0)]));
            }
        }
        Kind::Pumpkin => {
            let f = vine(c, e, 1.6, 1.5, Rgba(76, 92, 52, 1.0));
            for x in e.steps(12.0, r) {
                put(c, Shape::Oak, e.at(x, f(x) + 2.6), r.of(6.5, 9.0), out + r.of(-1.2, 1.2), r.pick(&[Rgba(92, 122, 58, 1.0), Rgba(116, 88, 150, 1.0)]));
            }
            for x in e.steps(38.0, r) {
                let p = e.at(x, f(x) + 4.5);
                let s = r.of(9.0, 12.5);
                c.glow(p, s * 1.3, Rgba(255, 140, 40, 0.42));
                for (dx, w, k) in [(-0.24, 0.52, Rgba(222, 104, 24, 1.0)), (0.24, 0.52, Rgba(222, 104, 24, 1.0)), (0.0, 0.56, Rgba(248, 138, 44, 1.0))] {
                    let (w, h) = (w * s, s * 0.78);
                    c.fill(Rect::new(p.0 + dx * s - w / 2.0, p.1 - h / 2.0, w, h), w / 2.0, k);
                }
                c.line(&[(p.0, p.1 - s * 0.36), (p.0 + 1.0, p.1 - s * 0.56)], 1.6, Rgba(84, 110, 50, 1.0));
                for d in [-0.17, 0.17] {
                    put(c, Shape::Flag, (p.0 + d * s, p.1 - s * 0.05), s * 0.2, PI, Rgba(60, 24, 8, 1.0));
                }
                let m = s * 0.2;
                c.line(&[(p.0 - m, p.1 + m * 0.7), (p.0 - m * 0.4, p.1 + m * 1.2), (p.0 + m * 0.4, p.1 + m * 1.2), (p.0 + m, p.1 + m * 0.7)], 1.0, Rgba(60, 24, 8, 1.0));
            }
        }
        Kind::Berries => {
            let f = vine(c, e, 2.0, 1.3, Rgba(70, 104, 62, 1.0));
            for x in e.steps(6.5, r) {
                let k = r.pick(&[Rgba(64, 132, 78, 1.0), Rgba(92, 160, 92, 1.0), Rgba(46, 104, 66, 1.0)]);
                put(c, Shape::Leaf, e.at(x, f(x) + r.of(1.0, 3.6)), r.of(7.0, 10.0), out + r.of(-1.3, 1.3), k);
            }
            for x in e.steps(30.0, r) {
                let p = e.at(x, f(x) + 3.2);
                for (dx, dy) in [(0.0, 0.0), (3.8, 0.6), (1.8, -3.2)] {
                    dot(c, (p.0 + dx, p.1 + dy), 2.0, Rgba(226, 52, 62, 1.0));
                    dot(c, (p.0 + dx - 0.7, p.1 + dy - 0.7), 0.6, WHITE.a(0.75));
                }
            }
        }
    }
}

/// Cizilmis serit; en, kose ya da sus degismedikce yeniden cizilmez.
#[derive(Default)]
pub struct Band {
    key: Option<(Kind, u32, u32, u32, bool)>,
    map: Option<Pixmap>,
}

impl Band {
    /// `r`: dock ya da ada. `under`: alt kenardan sarksin.
    pub fn paint(&mut self, c: &mut Canvas, kind: Kind, r: Rect, radius: f32, under: bool) {
        // Kucuk en degisimlerinde (animasyon) her kareyi yeniden cizmemek icin tam sayiya yuvarlanir.
        let key = (kind, r.w.round() as u32, (radius * 2.0).round() as u32, c.s.to_bits(), under);
        let h = OUT + IN;
        if self.key != Some(key) {
            self.key = Some(key);
            let (w, tall) = (((key.1 as f32 + 2.0 * SIDE) * c.s).ceil().max(1.0) as u32, (h * c.s).ceil() as u32);
            self.map = Pixmap::new(w, tall);
            if let Some(m) = &mut self.map {
                let mut cache = GlassCache::default();
                let k = Canvas::new(m.data_mut(), w, tall, c.s, (0.0, 0.0), &mut *c.text, &mut cache);
                if let Some(mut k) = k {
                    let radius = radius.min(r.w / 2.0).min(r.h / 2.0);
                    let e = Edge { w: key.1 as f32, radius, dir: if under { 1.0 } else { -1.0 }, base: if under { IN } else { OUT } };
                    draw(&mut k, &e, kind);
                }
            }
        }
        if let Some(m) = &self.map {
            let y = if under { r.y + r.h - IN } else { r.y - OUT };
            let (w, h) = (m.width() as f32 / c.s, m.height() as f32 / c.s);
            c.image(m.as_ref(), Rect::new(r.cx() - w / 2.0, y, w, h), 0.0);
        }
    }
}

struct Flake {
    at: (f32, f32),
    v: (f32, f32),
    sway: f32,
    turn: f32,
    spin: f32,
    size: f32,
    wait: f32,
    age: f32,
    tone: f32,
}

/// Kisa sureli dusen parcalar.
#[derive(Default)]
pub struct Fall {
    all: Vec<Flake>,
    seed: u64,
    /// Son yagistan beri gecen sure bitmeden yenisi baslamaz
    next: Option<std::time::Instant>,
}

const LIFE: f32 = 1.9;

impl Fall {
    /// `r`: parcalarin dogacagi serit; asagi dogru duserler.
    pub fn start(&mut self, now: std::time::Instant, r: Rect) {
        if self.next.is_some_and(|t| now < t) {
            return;
        }
        self.next = Some(now + std::time::Duration::from_secs(12));
        self.seed += 1;
        let mut k = Rand::new(self.seed * 131 + r.w as u64);
        let n = (r.w / 26.0).clamp(7.0, 22.0) as usize;
        self.all = (0..n)
            .map(|i| Flake {
                at: (r.x + r.w * (i as f32 + k.f()) / n as f32, r.y + r.h * k.f()),
                v: (k.of(-7.0, 7.0), k.of(20.0, 38.0)),
                sway: k.of(0.0, 6.0),
                turn: k.of(0.0, 6.0),
                spin: k.of(-2.4, 2.4),
                size: k.of(0.7, 1.25),
                wait: k.of(0.0, 0.9),
                age: 0.0,
                tone: k.f(),
            })
            .collect();
    }
    pub fn step(&mut self, dt: f32) -> bool {
        for f in &mut self.all {
            if f.wait > 0.0 {
                f.wait -= dt;
                continue;
            }
            f.age += dt;
            f.at.0 += (f.v.0 + 9.0 * (f.sway + f.age * 2.6).sin()) * dt;
            f.at.1 += f.v.1 * dt;
            f.turn += f.spin * dt;
        }
        self.all.retain(|f| f.age < LIFE);
        !self.all.is_empty()
    }
    pub fn paint(&self, c: &mut Canvas, kind: Kind) {
        for f in self.all.iter().filter(|f| f.wait <= 0.0) {
            let a = (f.age / 0.25).min((LIFE - f.age) / 0.7).clamp(0.0, 1.0) * 0.95;
            let pick = |v: &[Rgba]| v[((f.tone * v.len() as f32) as usize).min(v.len() - 1)].a(a);
            let z = f.size;
            match kind {
                Kind::Snow | Kind::NewYear => dot(c, f.at, 1.7 * z, WHITE.a(a)),
                Kind::Blossom => put(c, Shape::Petal, f.at, 10.0 * z, f.turn, pick(&[Rgba(255, 196, 218, 1.0), Rgba(255, 226, 236, 1.0)])),
                Kind::Daisy => put(c, Shape::Petal, f.at, 9.0 * z, f.turn, WHITE.a(a)),
                Kind::Wave => dot(c, f.at, 1.8 * z, pick(&[Rgba(168, 226, 246, 1.0), WHITE])),
                Kind::Leaves => put(c, if f.tone < 0.5 { Shape::Oak } else { Shape::Leaf }, f.at, 9.0 * z, f.turn, pick(&[Rgba(236, 128, 48, 1.0), Rgba(214, 84, 40, 1.0), Rgba(246, 176, 66, 1.0)])),
                Kind::Ramadan | Kind::Gold => put(c, Shape::Spark, f.at, 6.5 * z, f.turn, Rgba(255, 220, 140, a)),
                Kind::Flags => put(c, Shape::Star, f.at, 5.5 * z, f.turn, pick(&[Rgba(236, 36, 48, 1.0), WHITE])),
                Kind::Hearts => put(c, Shape::Heart, f.at, 7.0 * z, f.turn * 0.2, pick(&[Rgba(255, 92, 122, 1.0), Rgba(255, 170, 190, 1.0)])),
                Kind::Pumpkin => put(c, Shape::Oak, f.at, 8.0 * z, f.turn, pick(&[Rgba(248, 138, 44, 1.0), Rgba(140, 104, 184, 1.0)])),
                Kind::Berries => put(c, Shape::Leaf, f.at, 8.0 * z, f.turn, pick(&[Rgba(92, 160, 92, 1.0), Rgba(64, 132, 78, 1.0)])),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gune_yakisan_sus() {
        let k = |y, m, d| Kind::of_day(y, m, d);
        assert_eq!((k(2026, 12, 28), k(2027, 1, 3), k(2027, 1, 20)), (Kind::NewYear, Kind::NewYear, Kind::Snow));
        assert_eq!((k(2026, 10, 29), k(2026, 10, 12), k(2026, 4, 23)), (Kind::Flags, Kind::Leaves, Kind::Flags));
        assert_eq!((k(2027, 2, 14), k(2027, 3, 20), k(2026, 7, 9)), (Kind::Ramadan, Kind::Blossom, Kind::Wave));
        assert_eq!(k(2030, 2, 13), Kind::Hearts);
    }

    #[test]
    fn ayar_gidip_gelir() {
        for s in [Style::Auto, Style::Off].into_iter().chain(Kind::ALL.iter().map(|k| Style::Only(k.0))) {
            assert_eq!(Style::parse(s.key()), s);
        }
        assert_eq!(Style::parse("sacma"), Style::Auto);
    }

    #[test]
    fn yagis_biter() {
        let mut f = Fall::default();
        let now = std::time::Instant::now();
        f.start(now, Rect::new(0.0, 0.0, 400.0, 10.0));
        let mut n = 0;
        while f.step(1.0 / 60.0) {
            n += 1;
            assert!(n < 400);
        }
        f.start(now, Rect::new(0.0, 0.0, 400.0, 10.0));
        assert!(!f.step(0.01), "hemen yeniden baslamaz");
    }
}
