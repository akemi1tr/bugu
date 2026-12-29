//! Renkli simgeler, sade bicimler ve yumusak renk gecisleriyle: Baslat, Ara, cop kutusu ve hava durumu. Dosyadan okunmaz, ilk gerektiginde
//! bir kez buyuk boyda cizilir; sonra her boya kucultulur. Olculer 100 birimlik kareye goredir.

use crate::gfx::{rounded, Rect, Rgba, BLACK, WHITE};
use crate::icons::Icon;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use tiny_skia::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Art {
    Start,
    Search,
    Bin,
    BinFull,
    Sun,
    Moon,
    Cloud,
    CloudSun,
    CloudMoon,
    Fog,
    Rain,
    Snow,
    Bolt,
}

#[cfg(test)]
pub const ALL: [Art; 13] =
    [Art::Start, Art::Search, Art::Bin, Art::BinFull, Art::Sun, Art::Moon, Art::Cloud, Art::CloudSun, Art::CloudMoon, Art::Fog, Art::Rain, Art::Snow, Art::Bolt];

/// Hava durumunun duz simgesinin renkli karsiligi.
pub fn sky(i: Icon) -> Option<Art> {
    Some(match i {
        Icon::Sun => Art::Sun,
        Icon::MoonStars => Art::Moon,
        Icon::Cloud => Art::Cloud,
        Icon::CloudSun => Art::CloudSun,
        Icon::CloudMoon => Art::CloudMoon,
        Icon::CloudFog => Art::Fog,
        Icon::CloudRain => Art::Rain,
        Icon::CloudSnow => Art::Snow,
        Icon::CloudBolt => Art::Bolt,
        _ => return None,
    })
}

thread_local! {
    static MADE: RefCell<HashMap<Art, Arc<Pixmap>>> = RefCell::new(HashMap::new());
}

pub fn get(a: Art) -> Arc<Pixmap> {
    MADE.with_borrow_mut(|m| m.entry(a).or_insert_with(|| Arc::new(draw(a))).clone())
}

fn draw(a: Art) -> Pixmap {
    // Dock'takiler buyutulunce de keskin kalsin; hava durumu en cok 46 birim cizilir.
    let big = matches!(a, Art::Start | Art::Search | Art::Bin | Art::BinFull);
    let mut p = Brush::new(if big { 256 } else { 160 });
    match a {
        Art::Start => start(&mut p),
        Art::Search => search(&mut p),
        Art::Bin => bin(&mut p, false),
        Art::BinFull => bin(&mut p, true),
        Art::Sun => sun(&mut p, (50.0, 50.0), 22.0),
        Art::Moon => {
            moon(&mut p, (45.0, 53.0), 34.0);
            star(&mut p, (76.0, 27.0), 12.0);
            star(&mut p, (86.0, 53.0), 6.5);
        }
        Art::Cloud => {
            cloud(&mut p, (62.0, 41.0), 0.74, HAZE);
            cloud(&mut p, (46.0, 57.0), 1.04, DAY);
        }
        Art::CloudSun => {
            sun(&mut p, (64.0, 35.0), 16.0);
            glass_cloud(&mut p, (45.0, 63.0), 1.0, DAY, |b| b.fill(&circle((64.0, 35.0), 19.0), flat(Rgba(255, 178, 40, 1.0))));
        }
        Art::CloudMoon => {
            moon(&mut p, (66.0, 34.0), 24.0);
            star(&mut p, (30.0, 20.0), 8.0);
            glass_cloud(&mut p, (45.0, 64.0), 1.0, NIGHT, |b| b.fill(&circle((62.0, 36.0), 21.0), flat(Rgba(255, 226, 150, 1.0))));
        }
        Art::Fog => {
            cloud(&mut p, (50.0, 39.0), 1.0, DAY);
            for (y, x, w, a) in [(68.0, 12.0, 58.0, 1.0), (80.5, 28.0, 60.0, 0.82), (93.0, 18.0, 44.0, 0.6)] {
                pill(&mut p, (x + 3.6, y), (x + w - 3.6, y), 7.2, [Rgba(236, 243, 252, a), Rgba(168, 188, 218, a)]);
            }
        }
        Art::Rain => {
            for (x, y) in [(27.0, 72.0), (47.0, 76.0), (67.0, 72.0)] {
                pill(&mut p, (x + 3.5, y), (x - 2.5, y + 17.0), 7.6, [Rgba(120, 214, 255, 1.0), Rgba(10, 112, 255, 1.0)]);
            }
            cloud(&mut p, (50.0, 42.0), 1.06, STORM);
        }
        Art::Snow => {
            cloud(&mut p, (50.0, 39.0), 1.04, DAY);
            for (x, y, r) in [(25.0, 78.0, 9.5), (50.0, 86.0, 11.0), (75.0, 78.0, 9.5)] {
                flake(&mut p, (x, y), r);
            }
        }
        Art::Bolt => {
            cloud(&mut p, (50.0, 39.0), 1.06, STORM);
            bolt(&mut p);
        }
    }
    p.map
}

// ---- firca ----

struct Brush {
    map: Pixmap,
    k: f32,
    dim: f32,
}

type Stops<'a> = &'a [(f32, Rgba)];
type Shape = Option<Path>;

fn stops(v: Stops) -> Vec<GradientStop> {
    v.iter().map(|(t, c)| GradientStop::new(*t, c.sk())).collect()
}

impl Brush {
    fn new(n: u32) -> Self {
        Self { map: Pixmap::new(n, n).expect("simge"), k: n as f32 / 100.0, dim: 1.0 }
    }

    fn line(&self, a: (f32, f32), b: (f32, f32), v: Stops) -> Shader<'static> {
        LinearGradient::new(Point::from_xy(a.0, a.1), Point::from_xy(b.0, b.1), stops(v), SpreadMode::Pad, Transform::identity()).unwrap_or(Shader::SolidColor(v[0].1.sk()))
    }
    fn down(&self, a: f32, b: f32, v: Stops) -> Shader<'static> {
        self.line((0.0, a), (0.0, b), v)
    }
    fn ball(&self, at: (f32, f32), r: f32, v: Stops) -> Shader<'static> {
        let p = Point::from_xy(at.0, at.1);
        RadialGradient::new(p, 0.0, p, r, stops(v), SpreadMode::Pad, Transform::identity()).unwrap_or(Shader::SolidColor(v[0].1.sk()))
    }

    fn paint(&self, mut s: Shader<'static>) -> Paint<'static> {
        s.apply_opacity(self.dim);
        Paint { shader: s, anti_alias: true, ..Default::default() }
    }
    fn at(&self) -> Transform {
        Transform::from_scale(self.k, self.k)
    }

    fn fill(&mut self, p: &Shape, s: Shader<'static>) {
        self.fill_in(p, s, None);
    }
    fn fill_in(&mut self, p: &Shape, s: Shader<'static>, m: Option<&Mask>) {
        let (paint, t) = (self.paint(s), self.at());
        if let Some(p) = p {
            self.map.fill_path(p, &paint, FillRule::Winding, t, m);
        }
    }
    fn stroke(&mut self, p: &Shape, w: f32, s: Shader<'static>, m: Option<&Mask>) {
        let (paint, t) = (self.paint(s), self.at());
        if let Some(p) = p {
            self.map.stroke_path(p, &paint, &Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, t, m);
        }
    }
    fn mask(&self, p: &Shape) -> Option<Mask> {
        let mut m = Mask::new(self.map.width(), self.map.height())?;
        m.fill_path(p.as_ref()?, FillRule::Winding, true, self.at());
        Some(m)
    }

    /// Bulanik katman: `f` bos bir yuzeye cizer, sonuc `blur` birim bulandirilip yerine konur.
    fn soft(&mut self, blur: f32, mask: Option<&Mask>, f: impl FnOnce(&mut Brush)) {
        let mut b = Brush { map: Pixmap::new(self.map.width(), self.map.height()).expect("simge"), k: self.k, dim: 1.0 };
        f(&mut b);
        smear(&mut b.map, (blur * self.k / 2.0).round().max(1.0) as usize);
        self.map.draw_pixmap(0, 0, b.map.as_ref(), &PixmapPaint { opacity: self.dim, ..Default::default() }, Transform::identity(), mask);
    }
    /// Bicimin altina dusen yumusak golge
    fn shade(&mut self, p: &Shape, by: (f32, f32), blur: f32, a: f32) {
        let q = p.clone().and_then(|p| p.transform(Transform::from_translate(by.0, by.1)));
        self.soft(blur, None, |b| b.fill(&q, flat(BLACK.a(a))));
    }
    fn halo(&mut self, at: (f32, f32), r: f32, c: Rgba) {
        let s = self.ball(at, r, &[(0.0, c), (0.45, c.a(0.42)), (1.0, c.a(0.0))]);
        self.fill(&PathBuilder::from_circle(at.0, at.1, r), s);
    }
}

fn flat(c: Rgba) -> Shader<'static> {
    Shader::SolidColor(c.sk())
}

/// Uc geciste kutu bulaniklastirma; goze Gauss gibi gorunur.
fn smear(m: &mut Pixmap, r: usize) {
    let (w, h) = (m.width() as usize, m.height() as usize);
    let d = m.data_mut();
    let mut row = vec![0u32; w.max(h)];
    let mut run = |d: &mut [u8], from: usize, step: usize, n: usize| {
        for c in 0..4 {
            (0..n).for_each(|i| row[i] = d[(from + i * step) * 4 + c] as u32);
            let mut sum: u32 = row[..(r + 1).min(n)].iter().sum();
            for i in 0..n {
                d[(from + i * step) * 4 + c] = (sum / (2 * r as u32 + 1)) as u8;
                sum += if i + r + 1 < n { row[i + r + 1] } else { 0 };
                sum -= if i >= r { row[i - r] } else { 0 };
            }
        }
    };
    for _ in 0..3 {
        (0..h).for_each(|y| run(d, y * w, 1, w));
        (0..w).for_each(|x| run(d, x, w, h));
    }
}

fn poly(v: &[(f32, f32)]) -> Shape {
    let mut p = PathBuilder::new();
    p.move_to(v[0].0, v[0].1);
    v[1..].iter().for_each(|q| p.line_to(q.0, q.1));
    p.close();
    p.finish()
}
fn segment(a: (f32, f32), b: (f32, f32)) -> Shape {
    let mut p = PathBuilder::new();
    p.move_to(a.0, a.1);
    p.line_to(b.0, b.1);
    p.finish()
}
fn circle(at: (f32, f32), r: f32) -> Shape {
    PathBuilder::from_circle(at.0, at.1, r)
}
fn round(at: (f32, f32), r: f32, turn: f32) -> (f32, f32) {
    (at.0 + turn.cos() * r, at.1 + turn.sin() * r)
}

/// Ucu yuvarlak kalin cizgi, bastan sona renk gecisli
fn pill(p: &mut Brush, a: (f32, f32), b: (f32, f32), w: f32, k: [Rgba; 2]) {
    let s = p.line(a, b, &[(0.0, k[0]), (1.0, k[1])]);
    p.stroke(&segment(a, b), w, s, None);
}

/// Dort kosesi ayri yuvarlakliktaki kare: sol ust, sag ust, sag alt, sol alt
fn tile(r: Rect, q: [f32; 4]) -> Shape {
    let (l, t, rr, b) = (r.x, r.y, r.x + r.w, r.y + r.h);
    let mut p = PathBuilder::new();
    let k = |v: f32| v * 0.36;
    p.move_to(l + q[0], t);
    p.line_to(rr - q[1], t);
    p.cubic_to(rr - k(q[1]), t, rr, t + k(q[1]), rr, t + q[1]);
    p.line_to(rr, b - q[2]);
    p.cubic_to(rr, b - k(q[2]), rr - k(q[2]), b, rr - q[2], b);
    p.line_to(l + q[3], b);
    p.cubic_to(l + k(q[3]), b, l, b - k(q[3]), l, b - q[3]);
    p.line_to(l, t + q[0]);
    p.cubic_to(l, t + k(q[0]), l + k(q[0]), t, l + q[0], t);
    p.close();
    p.finish()
}

// ---- dock ----

/// Baslat ile aramanin ortak mavisi
const SKY: Rgba = Rgba(112, 222, 255, 1.0);
const SEA: Rgba = Rgba(10, 104, 255, 1.0);

/// Tek parca gibi duran dort karo: dis koseler genis, ic koseler dar yuvarlanir, renk hepsinin
/// ustunden bir kerede gecer.
fn start(p: &mut Brush) {
    const A: f32 = 7.0;
    const N: f32 = 40.4;
    const GAP: f32 = 5.2;
    let (big, small) = (14.0, 4.6);
    let mut all = PathBuilder::new();
    for (x, y) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
        let r = Rect::new(A + x as f32 * (N + GAP), A + y as f32 * (N + GAP), N, N);
        let mut q = [small; 4];
        q[match (x, y) { (0, 0) => 0, (1, 0) => 1, (1, 1) => 2, _ => 3 }] = big;
        if let Some(t) = tile(r, q) {
            all.push_path(&t);
        }
    }
    let body = all.finish();
    p.shade(&body, (0.0, 2.4), 4.4, 0.30);
    let s = p.line((A, A), (93.0, 93.0), &[(0.0, SKY), (0.5, Rgba(48, 160, 255, 1.0)), (1.0, SEA)]);
    p.fill(&body, s);
    rim(p, &body, 1.5);
}

/// Bicimin ust kenarinda ince isik, alt kenarinda ince koyuluk
fn rim(p: &mut Brush, body: &Shape, w: f32) {
    let m = p.mask(body);
    for (by, k) in [(w, WHITE.a(0.62)), (-w * 0.8, Rgba(0, 20, 90, 0.22))] {
        p.soft(w * 0.55, m.as_ref(), |b| {
            b.fill(body, flat(k));
            let cut = body.clone().and_then(|p| p.transform(Transform::from_translate(0.0, by)));
            let t = b.at();
            if let Some(c) = cut {
                b.map.fill_path(&c, &Paint { blend_mode: BlendMode::DestinationOut, anti_alias: true, ..Default::default() }, FillRule::Winding, t, None);
            }
        });
    }
}

/// Kalin mavi halka, buzlu mercek
fn search(p: &mut Brush) {
    let (o, r) = ((42.0, 42.0), 28.5);
    let lens = circle(o, r);
    let mut b = PathBuilder::new();
    let ring = lens.as_ref().and_then(|l| l.stroke(&Stroke { width: 11.5, ..Default::default() }, 8.0));
    let grip = segment((66.5, 66.5), (86.0, 86.0)).and_then(|l| l.stroke(&Stroke { width: 14.5, line_cap: LineCap::Round, ..Default::default() }, 8.0));
    [&ring, &grip].into_iter().flatten().for_each(|q| b.push_path(q));
    let body = b.finish();
    p.shade(&body, (0.0, 2.4), 4.4, 0.32);
    let s = p.line((20.0, 16.0), (64.0, 70.0), &[(0.0, Rgba(255, 255, 255, 0.66)), (0.5, Rgba(190, 228, 255, 0.40)), (1.0, Rgba(120, 190, 255, 0.52))]);
    p.fill(&lens, s);
    // Mercegin icinde tek yumusak yansima
    let mut a = PathBuilder::new();
    let (f, t) = (round(o, 17.5, PI * 1.02), round(o, 17.5, PI * 1.46));
    let c = round(o, 19.6, PI * 1.24);
    a.move_to(f.0, f.1);
    a.quad_to(c.0, c.1, t.0, t.1);
    p.stroke(&a.finish(), 5.0, flat(WHITE.a(0.92)), None);
    let s = p.line((10.0, 8.0), (92.0, 94.0), &[(0.0, SKY), (0.5, Rgba(48, 160, 255, 1.0)), (1.0, SEA)]);
    p.fill(&body, s);
    rim(p, &body, 1.4);
}

/// Buzlu beyaz kova. Bosken kapagi kapali durur, doluyken kagitlar tasar.
fn bin(p: &mut Brush, full: bool) {
    let mut b = PathBuilder::new();
    let (l, r, t, low) = (19.0, 81.0, 27.0, 94.0);
    b.move_to(l + 5.0, t);
    b.line_to(r - 5.0, t);
    b.quad_to(r, t, r - 0.4, t + 5.0);
    b.line_to(r - 6.2, low - 9.0);
    b.quad_to(r - 7.0, low, r - 16.0, low);
    b.line_to(l + 16.0, low);
    b.quad_to(l + 7.0, low, l + 6.2, low - 9.0);
    b.line_to(l + 0.4, t + 5.0);
    b.quad_to(l, t, l + 5.0, t);
    b.close();
    let body = b.finish();
    if full {
        sheet(p, (34.0, 24.0), 25.0, -0.26, Rgba(255, 214, 92, 1.0));
        sheet(p, (66.0, 25.0), 25.0, 0.24, Rgba(124, 206, 255, 1.0));
        sheet(p, (50.0, 20.0), 27.0, -0.03, WHITE);
    }
    p.shade(&body, (0.0, 2.4), 4.6, 0.34);
    let s = p.down(t, low, &[(0.0, Rgba(255, 255, 255, 0.98)), (0.55, Rgba(232, 238, 247, 0.96)), (1.0, Rgba(190, 202, 222, 0.96))]);
    p.fill(&body, s);
    rim(p, &body, 1.4);
    for (x, d) in [(36.5, 1.6), (50.0, 0.0), (63.5, -1.6)] {
        pill(p, (x, 43.0), (x + d, 80.0), 6.2, [Rgba(122, 142, 178, 0.80), Rgba(92, 112, 152, 0.72)]);
    }
    if !full {
        let lid = rounded(Rect::new(13.0, 14.5, 74.0, 11.0), 5.5);
        let knob = rounded(Rect::new(37.0, 6.0, 26.0, 12.0), 5.0);
        p.shade(&lid, (0.0, 1.6), 2.6, 0.30);
        p.fill(&knob, flat(Rgba(206, 216, 232, 1.0)));
        let s = p.down(14.0, 26.0, &[(0.0, WHITE), (1.0, Rgba(214, 223, 237, 1.0))]);
        p.fill(&lid, s);
        rim(p, &lid, 1.1);
    }
}

/// Kovadan tasan, ustunde iki satir yazi olan kagit
fn sheet(p: &mut Brush, at: (f32, f32), w: f32, turn: f32, k: Rgba) {
    let (sin, cos) = turn.sin_cos();
    let place = |x: f32, y: f32| (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos);
    let body = rounded(Rect::new(-w / 2.0, -16.0, w, 46.0), 4.5).and_then(|q| q.transform(Transform::from_rotate(turn.to_degrees()).post_translate(at.0, at.1)));
    p.shade(&body, (0.0, 1.2), 2.6, 0.30);
    let s = p.down(at.1 - 18.0, at.1 + 24.0, &[(0.0, crate::theme::mix(k, WHITE, 0.35)), (1.0, k)]);
    p.fill(&body, s);
    for (y, long) in [(-8.0, 0.30), (-1.0, 0.16)] {
        p.stroke(&segment(place(-w * 0.28, y), place(w * long, y)), 2.6, flat(Rgba(40, 60, 100, 0.34)), None);
    }
}

// ---- hava ----

/// Bulutun ust ve alt tonu
type Tone = [Rgba; 2];
const DAY: Tone = [WHITE, Rgba(200, 219, 245, 1.0)];
const HAZE: Tone = [Rgba(214, 228, 248, 0.92), Rgba(150, 178, 220, 0.92)];
const NIGHT: Tone = [Rgba(196, 206, 240, 1.0), Rgba(104, 120, 184, 1.0)];
const STORM: Tone = [Rgba(168, 186, 218, 1.0), Rgba(78, 98, 144, 1.0)];

fn puff(at: (f32, f32), z: f32) -> Shape {
    let mut b = PathBuilder::new();
    for (x, y, r) in [(-23.0, 5.5, 13.0), (-3.0, -7.0, 20.5), (20.0, 2.0, 16.5)] {
        b.push_circle(at.0 + x * z, at.1 + y * z, r * z);
    }
    if let Some(r) = rounded(Rect::new(at.0 - 36.0 * z, at.1 - 2.0 * z, 72.5 * z, 20.5 * z), 10.2 * z) {
        b.push_path(&r);
    }
    b.finish()
}

/// Tek parca, yumusak bulut: ustten alta tek renk gecisi ve tepede ince isik.
fn cloud(p: &mut Brush, at: (f32, f32), z: f32, tone: Tone) {
    glass_cloud(p, at, z, tone, |_| {});
}

/// Arkasindaki seyin (`behind`) isigini bulanik geciren bulut
fn glass_cloud(p: &mut Brush, at: (f32, f32), z: f32, tone: Tone, behind: impl FnOnce(&mut Brush)) {
    let body = puff(at, z);
    p.shade(&body, (0.0, 2.2 * z), 4.4 * z, 0.26);
    let s = p.down(at.1 - 28.0 * z, at.1 + 18.5 * z, &[(0.0, tone[0]), (0.42, crate::theme::mix(tone[0], tone[1], 0.22)), (1.0, tone[1])]);
    p.fill(&body, s);
    let m = p.mask(&body);
    p.dim = 0.40;
    p.soft(13.0 * z, m.as_ref(), behind);
    p.dim = 1.0;
    rim(p, &body, 1.5 * z);
}

fn sun(p: &mut Brush, at: (f32, f32), r: f32) {
    p.halo(at, r * 2.2, Rgba(255, 184, 48, 0.42));
    for i in 0..8 {
        let t = i as f32 / 8.0 * TAU;
        let s = p.ball(at, r * 1.92, &[(0.0, Rgba(255, 214, 76, 1.0)), (0.72, Rgba(255, 196, 46, 1.0)), (1.0, Rgba(255, 148, 20, 1.0))]);
        p.stroke(&segment(round(at, r * 1.48, t), round(at, r * 1.78, t)), r * 0.30, s, None);
    }
    let body = circle(at, r);
    let s = p.line((at.0 - r * 0.6, at.1 - r), (at.0 + r * 0.6, at.1 + r), &[(0.0, Rgba(255, 232, 110, 1.0)), (0.5, Rgba(255, 198, 40, 1.0)), (1.0, Rgba(255, 138, 12, 1.0))]);
    p.fill(&body, s);
    rim(p, &body, r * 0.06);
}

/// Uclari yuvarlak, dolgun hilal
fn moon(p: &mut Brush, at: (f32, f32), r: f32) {
    p.halo(at, r * 1.4, Rgba(255, 220, 140, 0.26));
    let q = |x: f32, y: f32| (at.0 + x * r, at.1 + y * r);
    let mut b = PathBuilder::new();
    let (a, z) = (q(0.06, -0.92), q(0.92, 0.28));
    b.move_to(a.0, a.1);
    let c = [q(-0.62, -0.98), q(-1.12, -0.36), q(-0.92, 0.26)];
    b.cubic_to(c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1);
    let c = [q(-0.70, 0.96), q(0.32, 1.22), z];
    b.cubic_to(c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1);
    // Ic kenar
    let c = [q(0.22, 0.52), q(-0.42, -0.10), a];
    b.cubic_to(c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1);
    b.close();
    // Uclari yumusatan pay cizgiyle eklenir.
    let path = b.finish();
    let fat = path.as_ref().and_then(|l| l.stroke(&Stroke { width: r * 0.15, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Default::default() }, 8.0));
    p.shade(&path, (0.0, 2.0), 4.0, 0.26);
    let stops = [(0.0, Rgba(255, 249, 218, 1.0)), (0.55, Rgba(255, 226, 138, 1.0)), (1.0, Rgba(246, 184, 74, 1.0))];
    let s = p.line(q(-0.7, -0.9), q(0.5, 1.0), &stops);
    p.fill(&fat, s.clone());
    p.fill(&path, s);
}

fn star(p: &mut Brush, at: (f32, f32), r: f32) {
    p.halo(at, r * 1.3, Rgba(255, 236, 180, 0.40));
    let mut b = PathBuilder::new();
    b.move_to(at.0, at.1 - r);
    for i in 1..=4 {
        let e = round(at, r, i as f32 / 4.0 * TAU - TAU / 4.0);
        let c = round(at, r * 0.18, (i as f32 - 0.5) / 4.0 * TAU - TAU / 4.0);
        b.quad_to(c.0, c.1, e.0, e.1);
    }
    b.close();
    let path = b.finish();
    let s = p.down(at.1 - r, at.1 + r, &[(0.0, WHITE), (1.0, Rgba(255, 226, 150, 1.0))]);
    p.stroke(&path, r * 0.16, s.clone(), None);
    p.fill(&path, s);
}

fn flake(p: &mut Brush, at: (f32, f32), r: f32) {
    let mut b = PathBuilder::new();
    for i in 0..6 {
        let t = i as f32 / 6.0 * TAU + TAU / 12.0;
        let e = round(at, r, t);
        b.move_to(at.0, at.1);
        b.line_to(e.0, e.1);
        let c = round(at, r * 0.58, t);
        for s in [-1.0, 1.0] {
            let q = round(c, r * 0.36, t + s * TAU / 6.5);
            b.move_to(c.0, c.1);
            b.line_to(q.0, q.1);
        }
    }
    let path = b.finish();
    p.soft(2.0, None, |b| b.stroke(&path, r * 0.28, flat(Rgba(20, 80, 190, 0.42)), None));
    let s = p.down(at.1 - r, at.1 + r, &[(0.0, Rgba(214, 242, 255, 1.0)), (1.0, Rgba(108, 190, 255, 1.0))]);
    p.stroke(&path, r * 0.21, s, None);
}

fn bolt(p: &mut Brush) {
    let path = poly(&[(56.0, 49.0), (38.0, 73.0), (49.5, 73.0), (44.0, 93.0), (64.0, 66.5), (52.5, 66.5), (60.0, 49.0)]);
    let fat = path.as_ref().and_then(|l| l.stroke(&Stroke { width: 4.6, line_join: LineJoin::Round, ..Default::default() }, 8.0));
    p.soft(6.0, None, |b| b.fill(&path, flat(Rgba(255, 190, 40, 0.75))));
    let s = p.line((58.0, 46.0), (44.0, 95.0), &[(0.0, Rgba(255, 236, 120, 1.0)), (0.5, Rgba(255, 204, 40, 1.0)), (1.0, Rgba(255, 144, 12, 1.0))]);
    p.fill(&fat, s.clone());
    p.fill(&path, s);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Her simge dolu, kenardan tasmaz ve birbirinden farklidir.
    #[test]
    fn simgeler_cizilir() {
        let mut seen: Vec<Vec<u8>> = Vec::new();
        for a in ALL {
            let m = draw(a);
            let n = m.width() as usize;
            let alpha = |x: usize, y: usize| m.data()[(y * n + x) * 4 + 3];
            let on = m.data().chunks_exact(4).filter(|p| p[3] > 200).count();
            assert!(on > n * n / 9, "{a:?} fazla bos: {on}");
            for i in 0..n {
                let rim = [alpha(i, 0), alpha(i, n - 1), alpha(0, i), alpha(n - 1, i)];
                assert!(rim.iter().all(|v| *v < 60), "{a:?} kenarda kesiliyor {rim:?}");
            }
            assert!(!seen.contains(&m.data().to_vec()));
            seen.push(m.data().to_vec());
        }
    }

    /// `BUGU_RESIM` verilen yere butun simgeler, koyu ve acik zeminde, buyuk ve gercek boyda (1820x900 BGRA).
    #[test]
    #[ignore]
    fn simge_resmi() {
        let (w, h) = (1820u32, 900u32);
        let mut out = Pixmap::new(w, h).unwrap();
        out.fill(Rgba(34, 44, 62, 1.0).sk());
        out.fill_rect(tiny_skia::Rect::from_xywh(0.0, 640.0, w as f32, 260.0).unwrap(), &Paint { shader: flat(Rgba(226, 230, 236, 1.0)), ..Default::default() }, Transform::identity(), None);
        for (i, a) in ALL.into_iter().enumerate() {
            let m = draw(a);
            let mut put = |x: f32, y: f32, z: f32| {
                let k = z / m.width() as f32;
                out.draw_pixmap(0, 0, m.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, Transform::from_scale(k, k).post_translate(x, y), None);
            };
            put(10.0 + (i % 7) as f32 * 258.0, 10.0 + (i / 7) as f32 * 258.0, 250.0);
            for y in [560.0, 680.0] {
                put(20.0 + i as f32 * 138.0, y, 56.0);
                put(90.0 + i as f32 * 138.0, y + 14.0, 28.0);
            }
            put(20.0 + i as f32 * 138.0, 770.0, 110.0);
        }
        std::fs::write(std::env::var("BUGU_RESIM").unwrap(), out.data()).unwrap();
    }
}
