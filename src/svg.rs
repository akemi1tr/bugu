//! `assets/icons` icindeki SVG dosyalarini okur ve cizilecek boyda ortuye (0..255) cevirir. Tam bir SVG
//! okuyucu degildir: path, circle ve rect; fill, stroke, stroke-width ve opacity bilir.

use crate::gfx::{parse_svg, rounded, Rect};
use crate::icons::Icon;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Path, PathBuilder, Stroke, Transform};

/// Dosyalardaki izgaranin eni
pub const GRID: f32 = 24.0;
/// Kucuk boyda egriler puruzsuz ciksin diye bu kat buyuk cizilip kucultulur.
const FINE: u32 = 4;
const MAX: usize = 400;

struct Layer {
    /// Dolu govde ve cizginin dolu hale getirilmisi
    body: Option<Path>,
    line: Option<Path>,
    alpha: f32,
    /// Alttakini keser
    cut: bool,
}

/// Cizilecek sey: bir isaret ya da pil (yirmide kac dolu, sarj oluyor mu)
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sign {
    Icon(Icon),
    Battery(u8, bool),
}

impl Sign {
    pub fn battery(percent: u8, charging: bool) -> Self {
        Sign::Battery(((percent.min(100) as f32 / 5.0).round() as u8).max((percent > 0) as u8), charging)
    }
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.match_indices(name).find(|(i, _)| tag[..*i].ends_with(' ') && tag[i + name.len()..].starts_with("=\""))?.0;
    tag[at + name.len() + 2..].split('"').next()
}

fn read(src: &str) -> Vec<Layer> {
    let mut out = Vec::new();
    // Kokteki degerler ogede yoksa gecerlidir.
    let mut root = "";
    for tag in src.split('<').filter_map(|t| t.split('>').next()) {
        let num = |k: &str| attr(tag, k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let shape = match tag.split_whitespace().next() {
            Some("svg") => {
                root = tag;
                continue;
            }
            Some("path") => attr(tag, "d").map(parse_svg),
            Some("circle") => PathBuilder::from_circle(num("cx"), num("cy"), num("r")),
            Some("rect") => rounded(Rect::new(num("x"), num("y"), num("width"), num("height")), num("rx")),
            _ => continue,
        };
        let Some(shape) = shape else { continue };
        let get = |k: &str| attr(tag, k).or(attr(root, k)).unwrap_or("none");
        let (fill, stroke) = (get("fill"), get("stroke"));
        let width = get("stroke-width").parse().unwrap_or(1.0);
        let pen = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        out.push(Layer {
            line: (stroke != "none").then(|| shape.stroke(&pen, 8.0)).flatten(),
            body: (fill != "none").then_some(shape),
            alpha: attr(tag, "opacity").and_then(|v| v.parse().ok()).unwrap_or(1.0),
            cut: fill == "#fff" || stroke == "#fff",
        });
    }
    out
}

/// Pil: govdesi soluk, ici yuzde kadar dolu.
fn battery(step: u8, charging: bool) -> Vec<Layer> {
    let wide = (13.4 * step.min(20) as f32 / 20.0).max(if step > 0 { 2.2 } else { 0.0 });
    let fill = if step > 0 { format!(r##"<rect x="4.1" y="8.8" width="{wide}" height="6.4" rx="1.7" fill="currentColor" stroke="none"/>"##) } else { String::new() };
    const BOLT: &str = "M12.2 4.6 7.2 12.9h3.4l-1.2 6.5 5-8.3H11z";
    let bolt = if charging {
        format!(r##"<path d="{BOLT}" fill="#fff" stroke="#fff" stroke-width="3.4"/><path d="{BOLT}" fill="currentColor" stroke-width="1"/>"##)
    } else {
        String::new()
    };
    read(&format!(
        r##"<svg fill="none" stroke="currentColor" stroke-width="2"><rect x="1.9" y="6.6" width="17.8" height="10.8" rx="3.6" stroke-width="1.7" opacity="0.5"/><path d="M22.1 10.5v3" opacity="0.5"/>{fill}{bolt}</svg>"##
    ))
}

/// Isaretin dis hatti tek yol olarak; fare oku bunu kendi boyar.
pub fn outline(i: Icon) -> Option<Path> {
    let mut b = PathBuilder::new();
    for l in read(i.svg()).iter().filter(|l| !l.cut) {
        if let Some(p) = l.body.as_ref().or(l.line.as_ref()) {
            b.push_path(p);
        }
    }
    b.finish()
}

/// Kare ortu; `n` piksel eninde
pub struct Cover {
    pub n: usize,
    pub px: Vec<u8>,
}

/// Boy ve pikselin neresinden basladigi (sekizde ve dortte bir piksel)
type Key = (Sign, u32, u8, u8);

thread_local! {
    static SHAPES: RefCell<HashMap<Sign, Rc<Vec<Layer>>>> = RefCell::new(HashMap::new());
    static COVERS: RefCell<HashMap<Key, Rc<Cover>>> = RefCell::new(HashMap::new());
}

fn draw(layers: &[Layer], size: f32, at: (f32, f32)) -> Cover {
    let n = (size.ceil() as u32 + 2).max(1);
    let k = size / GRID * FINE as f32;
    let t = Transform::from_scale(k, k).post_translate((at.0 + 0.5) * FINE as f32, (at.1 + 0.5) * FINE as f32);
    let wide = n * FINE;
    let mut all = vec![0u8; (wide * wide) as usize];
    for l in layers {
        let Some(mut m) = Mask::new(wide, wide) else { continue };
        for p in [&l.body, &l.line].into_iter().flatten() {
            m.fill_path(p, FillRule::Winding, true, t);
        }
        for (a, b) in all.iter_mut().zip(m.data()) {
            *a = if l.cut { (*a as u32 * (255 - *b as u32) / 255) as u8 } else { (*a).max((*b as f32 * l.alpha) as u8) };
        }
    }
    let (n, f, wide) = (n as usize, FINE as usize, wide as usize);
    let mut px = vec![0u8; n * n];
    for (i, o) in px.iter_mut().enumerate() {
        let (x, y) = (i % n * f, i / n * f);
        let sum: u32 = (0..f).map(|r| all[(y + r) * wide + x..][..f].iter().map(|v| *v as u32).sum::<u32>()).sum();
        *o = (sum / (f * f) as u32) as u8;
    }
    Cover { n, px }
}

/// `x`, `y`: karenin sol ust kosesi, piksel. Donen: ortu ve konacagi tam piksel.
pub fn cover(s: Sign, size: f32, x: f32, y: f32) -> (Rc<Cover>, i32, i32) {
    // Ortunun kenarinda yarim piksel pay vardir.
    let (x, y) = (x - 0.5, y - 0.5);
    let q = |v: f32| ((v - v.floor()) * 4.0) as u8;
    let (fx, fy) = (q(x).min(3), q(y).min(3));
    let step = (size * 8.0).round().max(8.0) as u32;
    let c = COVERS.with_borrow_mut(|m| {
        if m.len() >= MAX && !m.contains_key(&(s, step, fx, fy)) {
            m.clear();
        }
        m.entry((s, step, fx, fy))
            .or_insert_with(|| {
                let layers = SHAPES.with_borrow_mut(|m| {
                    m.entry(s)
                        .or_insert_with(|| {
                            Rc::new(match s {
                                Sign::Icon(i) => read(i.svg()),
                                Sign::Battery(n, c) => battery(n, c),
                            })
                        })
                        .clone()
                });
                Rc::new(draw(&layers, step as f32 / 8.0, (fx as f32 / 4.0, fy as f32 / 4.0)))
            })
            .clone()
    });
    (c, x.floor() as i32, y.floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ink(c: &Cover) -> u32 {
        c.px.iter().map(|v| *v as u32).sum::<u32>() / 255
    }

    /// Butun dosyalar okunur, kare icinde kalir ve benzer agirliktadir.
    #[test]
    fn dosyalar_okunur() {
        for i in Icon::ALL {
            let v = read(i.svg());
            assert!(!v.is_empty() && !v[0].cut, "{i:?}");
            let tags = i.svg().matches("/>").count();
            assert_eq!(v.len(), tags, "{i:?}: okunmayan oge var");
            for p in v.iter().filter(|l| !l.cut).flat_map(|l| [&l.body, &l.line]).flatten() {
                let b = p.bounds();
                assert!(b.left() >= 0.4 && b.top() >= 0.4 && b.right() <= 23.6 && b.bottom() <= 23.6, "{i:?} tasiyor: {b:?}");
            }
            let c = cover(Sign::Icon(*i), 48.0, 0.0, 0.0).0;
            assert!((150..1700).contains(&ink(&c)), "{i:?}: {}", ink(&c));
        }
    }

    #[test]
    fn pil_yuzdeye_gore_dolar() {
        let at = |p, c| ink(&cover(Sign::battery(p, c), 48.0, 0.0, 0.0).0);
        assert!(at(0, false) < at(5, false) && at(5, false) < at(50, false) && at(50, false) < at(100, false));
        assert_ne!(Sign::battery(1, false), Sign::battery(0, false), "bitmeden bos gorunmez");
        assert!(at(20, true) != at(20, false));
    }

    #[test]
    fn kesik_alttakini_siler() {
        let v = read(r##"<svg fill="none" stroke="currentColor"><rect x="2" y="2" width="20" height="20" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="5" fill="#fff" stroke="none"/></svg>"##);
        let c = draw(&v, 24.0, (0.5, 0.5));
        assert_eq!((c.px[13 * c.n + 13], c.px[5 * c.n + 5]), (0, 255));
    }

    /// `BUGU_RESIM`: butun isaretler buyuk ve cubuktaki gercek boylarinda (1680x1500 BGRA)
    #[test]
    #[ignore]
    fn isaret_resmi() {
        use crate::gfx::{Canvas, GlassCache, Rgba, WHITE};
        let (w, h) = (1680u32, 1500u32);
        let mut px = vec![0u8; (w * h * 4) as usize];
        let (mut text, mut cache) = (crate::text::Text::new(&[], |_| None), GlassCache::default());
        let mut c = Canvas::new(&mut px, w, h, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
        c.fill(Rect::new(0.0, 0.0, w as f32, h as f32), 0.0, Rgba(24, 26, 32, 1.0));
        for (n, i) in Icon::ALL.iter().enumerate() {
            let (x, y) = ((n % 14) as f32 * 120.0, (n / 14) as f32 * 142.0);
            c.icon(*i, (x + 52.0, y + 48.0), 78.0, WHITE);
            c.icon(*i, (x + 32.0, y + 108.0), 17.0, WHITE);
            c.icon(*i, (x + 62.0, y + 108.0), 13.0, WHITE);
            let l = format!("{i:?}");
            c.label(&l, x + 14.0, y + 128.0, 10.0, crate::text::Weight::Medium, WHITE.a(0.5));
        }
        for (n, (p, ch)) in [(100, false), (76, false), (50, false), (30, false), (12, false), (3, false), (64, true), (20, true)].into_iter().enumerate() {
            c.battery((60.0 + n as f32 * 110.0, 1050.0), 78.0, p, ch, WHITE);
            c.battery((60.0 + n as f32 * 110.0, 1110.0), 19.0, p, ch, WHITE);
        }
        for (n, r) in crate::pointer::Role::ALL.iter().enumerate() {
            let k = crate::pointer::paint("mac", WHITE).or_else(|| crate::pointer::paint("siyah", WHITE)).or_else(|| crate::pointer::paint("buz", WHITE)).unwrap();
            if let Some((m, _)) = crate::pointer::draw(r.0, &k, 96, 0.0) {
                c.image(m.as_ref(), Rect::new(10.0 + n as f32 * 120.0, 1180.0, 96.0, 96.0), 0.0);
            }
        }
        drop(c);
        std::fs::write(std::env::var("BUGU_RESIM").unwrap(), px).unwrap();
    }
}
