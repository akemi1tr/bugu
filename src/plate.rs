//! macOS'ta her simge ayni yuvarlak karenin icindedir. Windows simgeleri her bicimde gelir: kendi
//! zemini olanin zemini kareye uzatilir, olmayan acik (cok acik renkliyse koyu) bir karenin ustune konur.

use crate::gfx::{resample, rounded, Rect};
use tiny_skia::{Color, FillRule, FilterQuality, GradientStop, LinearGradient, Paint, Pattern, Pixmap, Point, Shader, SpreadMode, Stroke, Transform};

/// Kosenin simge boyuna orani; macOS'unki
pub const CORNER: f32 = 0.2237;
/// Kendi zemini olmayan simge karenin bu kadarini kaplar.
const INSIDE: f32 = 0.74;
const N: u32 = 256;

/// Simgenin kendi zemini var mi? Varsa kenarindaki renk (resmin kanal sirasiyla).
fn ground(p: &Pixmap) -> Option<[f32; 3]> {
    let (w, h) = (p.width() as usize, p.height() as usize);
    let at = |x: usize, y: usize| &p.data()[(y * w + x) * 4..][..4];
    let solid = p.data().chunks_exact(4).filter(|c| c[3] > 200).count() as f32 / (w * h) as f32;
    if solid < 0.70 {
        return None;
    }
    // Her satirin iki ucundan biraz iceride kalan renkler
    let more = w / 24;
    let mut edge: Vec<[f32; 3]> = Vec::new();
    for y in (h / 8..h - h / 8).step_by(2) {
        let left = (0..w).find(|x| at(*x, y)[3] > 200);
        let right = (0..w).rev().find(|x| at(*x, y)[3] > 200);
        for x in [left.map(|x| (x + more).min(w - 1)), right.map(|x| x.saturating_sub(more))].into_iter().flatten() {
            let c = at(x, y);
            edge.push([c[0] as f32, c[1] as f32, c[2] as f32]);
        }
    }
    let n = edge.len().max(1) as f32;
    let mean: [f32; 3] = std::array::from_fn(|c| edge.iter().map(|e| e[c]).sum::<f32>() / n);
    let far = (edge.iter().map(|e| (0..3).map(|c| (e[c] - mean[c]).powi(2)).sum::<f32>()).sum::<f32>() / n).sqrt();
    // Kenari alacali simge (logo, resim) zeminsiz sayilir; kareyi neredeyse dolduran her durumda zeminlidir.
    (far < 42.0 || solid > 0.95).then_some(mean)
}

fn color(c: [f32; 3], k: f32) -> Color {
    let f = |v: f32| (v * k).clamp(0.0, 255.0) as u8;
    Color::from_rgba8(f(c[0]), f(c[1]), f(c[2]), 255)
}

/// Simgenin yuvarlak kare icindeki hali.
pub fn plated(p: &Pixmap) -> Option<Pixmap> {
    if p.width() != p.height() || p.width() < 8 {
        return None;
    }
    let mut out = Pixmap::new(N, N)?;
    let size = N as f32;
    let shape = rounded(Rect::new(0.0, 0.0, size, size), size * CORNER)?;
    let own = ground(p);
    let (top, low) = match own {
        Some(c) => (color(c, 1.05), color(c, 0.97)),
        None => {
            // Alfa ile carpilmis renklerin ortalamasi
            let (sum, all) = p.data().chunks_exact(4).fold((0.0, 0.0), |(s, a), c| (s + (c[0] as f32 + c[1] as f32 * 2.0 + c[2] as f32) / 4.0, a + c[3] as f32));
            if all > 0.0 && sum / all > 0.82 { (Color::from_rgba8(74, 74, 78, 255), Color::from_rgba8(36, 36, 40, 255)) } else { (Color::WHITE, Color::from_rgba8(236, 236, 240, 255)) }
        }
    };
    let fill = |out: &mut Pixmap, shader: Shader<'_>| {
        let paint = Paint { shader, anti_alias: true, ..Default::default() };
        out.fill_path(&shape, &paint, FillRule::Winding, Transform::identity(), None);
    };
    let stops = vec![GradientStop::new(0.0, top), GradientStop::new(1.0, low)];
    fill(&mut out, LinearGradient::new(Point::from_xy(0.0, 0.0), Point::from_xy(0.0, size), stops, SpreadMode::Pad, Transform::identity())?);
    let n = (size * if own.is_some() { 1.0 } else { INSIDE }).round();
    let small;
    let (img, k) = if p.width() > n as u32 {
        small = resample(p, n as u32)?;
        (&small, 1.0)
    } else {
        (p, n / p.width() as f32)
    };
    let at = (size - n) / 2.0;
    let mut layer = Pixmap::new(N, N)?;
    layer.draw_pixmap(0, 0, img.as_ref(), &tiny_skia::PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, Transform::from_scale(k, k).post_translate(at, at), None);
    fill(&mut out, Pattern::new(layer.as_ref(), SpreadMode::Pad, FilterQuality::Nearest, 1.0, Transform::identity()));
    // Ust kenarda ince isik: kare duz bir kagit gibi durmaz.
    let lw = size / 90.0;
    let light = vec![GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, 90)), GradientStop::new(0.5, Color::from_rgba8(255, 255, 255, 12)), GradientStop::new(1.0, Color::from_rgba8(255, 255, 255, 30))];
    if let (Some(path), Some(shader)) = (
        rounded(Rect::new(lw / 2.0, lw / 2.0, size - lw, size - lw), size * CORNER - lw / 2.0),
        LinearGradient::new(Point::from_xy(0.0, 0.0), Point::from_xy(0.0, size), light, SpreadMode::Pad, Transform::identity()),
    ) {
        out.stroke_path(&path, &Paint { shader, anti_alias: true, ..Default::default() }, &Stroke { width: lw, ..Default::default() }, Transform::identity(), None);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon(f: impl Fn(f32, f32) -> [u8; 4]) -> Pixmap {
        let mut p = Pixmap::new(200, 200).unwrap();
        for (n, c) in p.data_mut().chunks_exact_mut(4).enumerate() {
            c.copy_from_slice(&f((n % 200) as f32 / 100.0 - 1.0, (n / 200) as f32 / 100.0 - 1.0));
        }
        p
    }
    fn at(p: &Pixmap, x: u32, y: u32) -> [u8; 4] {
        p.data()[((y * 256 + x) * 4) as usize..][..4].try_into().unwrap()
    }

    #[test]
    fn hepsi_ayni_yuvarlak_karedir() {
        // Mavi daire, ortasinda beyaz: zemini mavi kareye uzar.
        let round = plated(&icon(|x, y| if x.hypot(y) < 0.4 { [255; 4] } else if x.hypot(y) < 1.0 { [30, 90, 220, 255] } else { [0; 4] })).unwrap();
        let c = at(&round, 40, 40);
        assert!(c[3] == 255 && c[2] > 190 && c[0] < 60, "{c:?}");
        // Zeminsiz ince logo: acik karenin ustunde, kenara degmeden durur.
        let logo = plated(&icon(|x, y| if (x - y).abs() < 0.2 { [200, 30, 30, 255] } else { [0; 4] })).unwrap();
        assert!(at(&logo, 128, 20)[0] > 230 && at(&logo, 128, 128)[0] > 180 && at(&logo, 128, 128)[1] < 60);
        assert!(at(&logo, 30, 30)[1] > 230, "logo kareyi doldurmaz");
        // Beyaz logo acik karede kaybolmasin.
        let white = plated(&icon(|x, y| if (x - y).abs() < 0.2 { [255; 4] } else { [0; 4] })).unwrap();
        assert!(at(&white, 128, 20)[0] < 90 && at(&white, 128, 128)[0] > 230);
        for p in [&round, &logo, &white] {
            assert_eq!((p.width(), at(p, 0, 0)[3], at(p, 255, 255)[3], at(p, 128, 1)[3]), (256, 0, 0, 255));
        }
    }
}
