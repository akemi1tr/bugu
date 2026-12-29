//! Fare oklari. Resim dosyasi yoktur: istenen renkte ve boyda kodla cizilir, Windows'un okuyabildigi
//! .cur ve .ani bicimine cevrilir. Windows'a verme isi `win/pointer.rs` icinde.
//! Yeni stil eklemek icin `ALL`a bir satir.

use crate::gfx::{Rgba, WHITE};
use crate::svg;
use crate::icons::Icon;
use crate::theme;
use tiny_skia::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Arrow,
    Hand,
    Text,
    Move,
    /// Yatay, dikey ve iki capraz boyutlandirma
    Wide,
    Tall,
    Nwse,
    Nesw,
    No,
    Cross,
    Up,
    /// Ok ve yaninda donen halka
    Busy,
    Wait,
}

impl Role {
    /// Windows'taki numaralariyla
    #[cfg_attr(not(windows), allow(dead_code))]
    pub const ALL: [(Role, u32); 13] = [
        (Role::Arrow, 32512),
        (Role::Text, 32513),
        (Role::Wait, 32514),
        (Role::Cross, 32515),
        (Role::Up, 32516),
        (Role::Nwse, 32642),
        (Role::Nesw, 32643),
        (Role::Wide, 32644),
        (Role::Tall, 32645),
        (Role::Move, 32646),
        (Role::No, 32648),
        (Role::Hand, 32649),
        (Role::Busy, 32650),
    ];
    pub fn moving(self) -> bool {
        matches!(self, Role::Busy | Role::Wait)
    }
}

/// Bir okun renkleri: ustten alta gecis, kenar cizgisi ve varsa cevresindeki isik.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Paint2 {
    pub top: Rgba,
    pub low: Rgba,
    pub edge: Rgba,
    pub glow: Option<Rgba>,
}

const INK: Rgba = Rgba(22, 20, 30, 1.0);

/// (ayar dosyasindaki adi, gorunen adi); ilki Windows'un kendi okudur.
pub const ALL: [(&str, &str); 8] = [
    ("yok", "Windows"),
    ("beyaz", "Beyaz"),
    ("siyah", "Siyah"),
    ("tema", "Tema"),
    ("neon", "Neon"),
    ("seker", "Şeker"),
    ("gunes", "Gün batımı"),
    ("buz", "Buz"),
];

/// `accent`: temanin rengi. None = Windows'un kendi oku ya da taninmayan ad
pub fn paint(key: &str, accent: Rgba) -> Option<Paint2> {
    let p = |top, low, edge, glow| Some(Paint2 { top, low, edge, glow });
    match key {
        "beyaz" => p(WHITE, Rgba(232, 234, 242, 1.0), INK, None),
        "siyah" => p(Rgba(48, 46, 58, 1.0), INK, WHITE, None),
        "tema" => p(theme::mix(accent, WHITE, 0.30), accent, theme::mix(accent, INK, 0.86), None),
        "neon" => p(Rgba(16, 14, 24, 1.0), Rgba(16, 14, 24, 1.0), theme::vivid(accent), Some(theme::vivid(accent))),
        "seker" => p(Rgba(255, 150, 206, 1.0), Rgba(150, 118, 255, 1.0), WHITE, None),
        "gunes" => p(Rgba(255, 214, 110, 1.0), Rgba(246, 78, 92, 1.0), Rgba(66, 18, 40, 1.0), None),
        "buz" => p(Rgba(236, 250, 255, 1.0), Rgba(112, 198, 246, 1.0), Rgba(18, 62, 104, 1.0), None),
        _ => None,
    }
}

fn poly(pts: &[(f32, f32)], close: bool) -> Option<Path> {
    let mut b = PathBuilder::new();
    for (n, p) in pts.iter().enumerate() {
        if n == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
    }
    if close {
        b.close();
    }
    b.finish()
}

/// Cizgileri dolu sekle cevirir.
fn thick(p: Path, w: f32) -> Option<Path> {
    p.stroke(&Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, 40.0)
}

/// Simgeyi `size` boyunda, ortasi `mid`e gelecek sekilde, `turn` derece donuk verir.
fn glyph(i: Icon, mid: (f32, f32), size: f32, turn: f32) -> Option<Path> {
    let (k, half) = (size / svg::GRID, svg::GRID / 2.0);
    let t = Transform::from_translate(-half, -half).post_rotate(turn).post_scale(k, k).post_translate(mid.0, mid.1);
    svg::outline(i)?.transform(t)
}

/// 32 birimlik alanda sekil ve tiklama noktasi. Donen halka ayri cizilir.
fn shape(r: Role) -> (Option<Path>, (f32, f32)) {
    let mid = (16.0, 16.0);
    let arrow = |x: f32, y: f32, k: f32| {
        let p = [(0.0, 0.0), (0.0, 20.4), (5.7, 15.7), (14.2, 15.2)].map(|(a, b)| (x + a * k, y + b * k));
        poly(&p, true)
    };
    match r {
        Role::Arrow => (arrow(5.4, 4.6, 1.0), (4.6, 3.8)),
        Role::Busy => (arrow(4.0, 3.6, 0.86), (3.2, 2.8)),
        Role::Hand => {
            let p = glyph(Icon::Hand, (16.4, 16.4), 28.0, 0.0);
            // Parmagin ucu: seklin en ust noktasi
            let tip = p.as_ref().and_then(|p| p.points().iter().min_by(|a, b| a.y.total_cmp(&b.y)).map(|p| (p.x, p.y))).unwrap_or(mid);
            (p, tip)
        }
        Role::Text => {
            let mut b = PathBuilder::new();
            for q in [[(12.6, 5.6), (16.0, 7.2)], [(19.4, 5.6), (16.0, 7.2)], [(16.0, 7.2), (16.0, 24.8)], [(12.6, 26.4), (16.0, 24.8)], [(19.4, 26.4), (16.0, 24.8)]] {
                b.move_to(q[0].0, q[0].1);
                b.line_to(q[1].0, q[1].1);
            }
            (b.finish().and_then(|p| thick(p, 1.9)), mid)
        }
        Role::Move => (glyph(Icon::Move, mid, 25.0, 0.0), mid),
        Role::Wide => (glyph(Icon::Stretch, mid, 25.0, 0.0), mid),
        Role::Tall => (glyph(Icon::Stretch, mid, 25.0, 90.0), mid),
        Role::Nwse => (glyph(Icon::Stretch, mid, 25.0, 45.0), mid),
        Role::Nesw => (glyph(Icon::Stretch, mid, 25.0, -45.0), mid),
        Role::No => (glyph(Icon::Ban, mid, 25.0, 0.0), mid),
        Role::Cross => {
            let mut b = PathBuilder::new();
            for q in [[(16.0, 5.0), (16.0, 13.0)], [(16.0, 19.0), (16.0, 27.0)], [(5.0, 16.0), (13.0, 16.0)], [(19.0, 16.0), (27.0, 16.0)]] {
                b.move_to(q[0].0, q[0].1);
                b.line_to(q[1].0, q[1].1);
            }
            (b.finish().and_then(|p| thick(p, 1.9)), mid)
        }
        Role::Up => (glyph(Icon::Up, mid, 25.0, 0.0), (16.0, 6.0)),
        Role::Wait => (None, mid),
    }
}

/// Bir kare: `phase` 0..1, yalnizca donen halkada kullanilir. Pikseller BGRA, on carpimli.
pub fn draw(r: Role, k: &Paint2, size: u32, phase: f32) -> Option<(Pixmap, (u32, u32))> {
    let mut m = Pixmap::new(size, size)?;
    let s = size as f32 / 32.0;
    let t = Transform::from_scale(s, s);
    let (path, hot) = shape(r);
    let solid = |c: Rgba| Paint { shader: Shader::SolidColor(c.sk()), anti_alias: true, ..Default::default() };
    let pen = |w: f32| Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    if let Some(p) = &path {
        if let Some(g) = k.glow {
            for (w, a) in [(8.5, 0.09), (6.0, 0.14), (4.2, 0.22)] {
                m.stroke_path(p, &solid(g.a(a)), &pen(w), t, None);
            }
        } else {
            // Acik zeminde de secilsin diye asagi dusen hafif golge
            for (w, a) in [(5.2, 0.07), (3.8, 0.12)] {
                m.stroke_path(p, &solid(crate::gfx::BLACK.a(a)), &pen(w), t.pre_translate(0.3, 0.9), None);
            }
        }
        m.stroke_path(p, &solid(k.edge), &pen(3.3), t, None);
        let b = p.bounds();
        let stops = vec![GradientStop::new(0.0, k.top.sk()), GradientStop::new(1.0, k.low.sk())];
        let fill = LinearGradient::new(Point::from_xy(0.0, b.top()), Point::from_xy(0.0, b.bottom()), stops, SpreadMode::Pad, Transform::identity())?;
        let fill = Paint { shader: fill, anti_alias: true, ..Default::default() };
        m.fill_path(p, &fill, FillRule::Winding, t, None);
        // Koseleri yumusatir.
        m.stroke_path(p, &fill, &pen(0.9), t, None);
    }
    if r.moving() {
        let (c, rad, w) = if r == Role::Wait { ((16.0, 16.0), 9.0, 4.0) } else { ((23.6, 22.6), 4.9, 2.5) };
        let arc = |from: f32, part: f32| {
            let n = 28;
            let v: Vec<(f32, f32)> = (0..=n).map(|i| (from + part * i as f32 / n as f32) * std::f32::consts::TAU).map(|a| (c.0 + rad * a.sin(), c.1 - rad * a.cos())).collect();
            poly(&v, false)
        };
        let ink = if k.glow.is_some() { k.edge } else { k.low };
        m.stroke_path(&arc(0.0, 1.0)?, &solid(if k.glow.is_some() { k.top } else { k.edge }), &pen(w + 2.2), t, None);
        m.stroke_path(&arc(0.0, 1.0)?, &solid(ink.a(0.28)), &pen(w), t, None);
        m.stroke_path(&arc(phase, 0.32)?, &solid(ink), &pen(w), t, None);
    }
    let at = |v: f32| ((v * s).round() as u32).min(size - 1);
    Some((m, (at(hot.0), at(hot.1))))
}

/// Tek kareyi .cur dosyasina cevirir (32 bit, saydam).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn cur(m: &Pixmap, hot: (u32, u32)) -> Vec<u8> {
    let (w, h) = (m.width(), m.height());
    // Eski usul maske: her satir 4 bayta tamamlanir, hepsi 0 (saydamlik alfadan gelir).
    let mask = (w.div_ceil(32) * 4 * h) as usize;
    let data = 40 + (w * h * 4) as usize + mask;
    let mut v = Vec::with_capacity(22 + data);
    let side = |n: u32| if n >= 256 { 0u8 } else { n as u8 };
    v.extend([0u8, 0, 2, 0, 1, 0, side(w), side(h), 0, 0]);
    v.extend((hot.0 as u16).to_le_bytes());
    v.extend((hot.1 as u16).to_le_bytes());
    v.extend((data as u32).to_le_bytes());
    v.extend(22u32.to_le_bytes());
    v.extend(40u32.to_le_bytes());
    v.extend((w as i32).to_le_bytes());
    v.extend((h as i32 * 2).to_le_bytes());
    v.extend([1u8, 0, 32, 0]);
    v.extend([0u8; 24]);
    for y in (0..h).rev() {
        for x in 0..w {
            let p = m.pixel(x, y).map_or(ColorU8::from_rgba(0, 0, 0, 0), |p| p.demultiply());
            // Pikseller zaten BGRA sirasindadir.
            v.extend([p.red(), p.green(), p.blue(), p.alpha()]);
        }
    }
    v.resize(22 + data, 0);
    v
}

/// Kareleri .ani dosyasina cevirir. `rate`: bir karenin suresi, saniyenin 60'ta biri.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ani(frames: &[Vec<u8>], rate: u32) -> Vec<u8> {
    let chunk = |id: &[u8; 4], d: &[u8]| {
        let mut v = id.to_vec();
        v.extend((d.len() as u32).to_le_bytes());
        v.extend(d);
        if d.len() % 2 == 1 {
            v.push(0);
        }
        v
    };
    let n = frames.len() as u32;
    let head: Vec<u8> = [36, n, n, 0, 0, 0, 0, rate, 1].iter().flat_map(|v: &u32| v.to_le_bytes()).collect();
    let mut list = b"fram".to_vec();
    frames.iter().for_each(|f| list.extend(chunk(b"icon", f)));
    let mut body = b"ACON".to_vec();
    body.extend(chunk(b"anih", &head));
    body.extend(chunk(b"LIST", &list));
    chunk(b"RIFF", &body)
}

/// Bu okun dosyasi: durana .cur, donene .ani.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn file(r: Role, k: &Paint2, size: u32) -> Option<Vec<u8>> {
    const FRAMES: usize = 24;
    if !r.moving() {
        return draw(r, k, size, 0.0).map(|(m, hot)| cur(&m, hot));
    }
    let all: Option<Vec<Vec<u8>>> = (0..FRAMES).map(|n| draw(r, k, size, n as f32 / FRAMES as f32).map(|(m, hot)| cur(&m, hot))).collect();
    Some(ani(&all?, 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_ok_cizilir_ve_noktasi_ustundedir() {
        let k = paint("beyaz", WHITE).unwrap();
        for (r, _) in Role::ALL {
            for size in [32, 48, 96] {
                let (m, hot) = draw(r, &k, size, 0.3).unwrap();
                let full = m.pixels().iter().filter(|p| p.alpha() > 200).count() as f32 / (size * size) as f32;
                assert!((0.04..0.6).contains(&full), "{r:?} {full}");
                // Ok, el ve kalin sekillerde tiklanan nokta seklin uzerinde olmali.
                if matches!(r, Role::Arrow | Role::Hand | Role::Busy | Role::Text) {
                    assert!(m.pixel(hot.0, hot.1).unwrap().alpha() > 60, "{r:?} {size} {hot:?}");
                }
                assert!(m.pixels().iter().step_by(size as usize).all(|p| p.alpha() < 250), "{r:?} kenardan tasiyor");
            }
        }
    }

    #[test]
    fn dosya_bicimi() {
        let k = paint("neon", Rgba(196, 160, 255, 1.0)).unwrap();
        let c = file(Role::Arrow, &k, 48).unwrap();
        assert_eq!(&c[..6], [0, 0, 2, 0, 1, 0]);
        assert_eq!((c[6], c[7]), (48, 48));
        assert_eq!(c.len(), 22 + 40 + 48 * 48 * 4 + 8 * 48);
        let a = file(Role::Wait, &k, 32).unwrap();
        assert_eq!((&a[..4], &a[8..16]), (&b"RIFF"[..], &b"ACONanih"[..]));
        assert_eq!(u32::from_le_bytes(a[4..8].try_into().unwrap()) as usize, a.len() - 8);
        assert!(ALL[1..].iter().all(|s| paint(s.0, WHITE).is_some()) && paint("yok", WHITE).is_none());
    }
}
