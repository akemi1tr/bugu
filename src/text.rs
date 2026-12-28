//! Yazi: sekillendirme (swash), harf onbellegi ve yedek yazi tipleri.

use std::collections::HashMap;
use swash::scale::{Render, ScaleContext, Source};
use swash::shape::ShapeContext;
use swash::text::Script;
use swash::zeno::Format;
use swash::{CacheKey, FontRef};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Medium = 0,
    SemiBold = 1,
    Bold = 2,
}

struct Face {
    data: &'static [u8],
    offset: u32,
    key: CacheKey,
}

impl Face {
    fn new(data: &'static [u8]) -> Option<Self> {
        let f = FontRef::from_index(data, 0)?;
        Some(Self { data, offset: f.offset, key: f.key })
    }
    fn get(&self) -> FontRef<'static> {
        FontRef { data: self.data, offset: self.offset, key: self.key }
    }
}

enum Fallback {
    Untried(String),
    Loaded(Face),
    Failed,
}

pub struct Glyph {
    pub left: i32,
    pub top: i32,
    pub w: u32,
    pub h: u32,
    pub alpha: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct Placed {
    face: u16,
    id: u16,
    pub x: f32,
}

#[derive(Default)]
pub struct Line {
    pub glyphs: Vec<Placed>,
    pub width: f32,
    pub size: f32,
}

/// Dosyayi kalici olarak bellege esler (Windows'ta mmap, yani RAM'e kopyalanmaz).
pub type LoadFont = fn(&str) -> Option<&'static [u8]>;

pub struct Text {
    faces: Vec<Face>,
    fallbacks: Vec<Fallback>,
    load: LoadFont,
    shape: ShapeContext,
    scale: ScaleContext,
    cache: HashMap<(u16, u16, u32, u8), Glyph>,
}

const MAX_GLYPHS: usize = 1500;

impl Text {
    pub fn new(fallback_files: &[&str], load: LoadFont) -> Self {
        let own: [&'static [u8]; 3] = [
            include_bytes!("../assets/Urbanist-Medium.ttf"),
            include_bytes!("../assets/Urbanist-SemiBold.ttf"),
            include_bytes!("../assets/Urbanist-Bold.ttf"),
        ];
        Self {
            faces: own.into_iter().map(|d| Face::new(d).expect("gomulu yazi tipi")).collect(),
            fallbacks: fallback_files.iter().map(|f| Fallback::Untried(f.to_string())).collect(),
            load,
            shape: ShapeContext::with_max_entries(4),
            scale: ScaleContext::with_max_entries(4),
            cache: HashMap::new(),
        }
    }

    fn face(&self, i: u16) -> Option<FontRef<'static>> {
        let i = i as usize;
        if i < 3 {
            return Some(self.faces[i].get());
        }
        match self.fallbacks.get(i - 3)? {
            Fallback::Loaded(f) => Some(f.get()),
            _ => None,
        }
    }

    /// Bu harfi iceren ilk yazi tipi. Yedekler ancak gerekince yuklenir.
    fn pick(&mut self, c: char, weight: Weight) -> u16 {
        let main = weight as u16;
        if c.is_ascii() || self.faces[main as usize].get().charmap().map(c) != 0 {
            return main;
        }
        for i in 0..self.fallbacks.len() {
            if let Fallback::Untried(path) = &self.fallbacks[i] {
                let face = (self.load)(path).and_then(Face::new);
                self.fallbacks[i] = face.map_or(Fallback::Failed, Fallback::Loaded);
            }
            if let Fallback::Loaded(f) = &self.fallbacks[i] {
                if f.get().charmap().map(c) != 0 {
                    return i as u16 + 3;
                }
            }
        }
        main
    }

    /// `size` fiziksel piksel cinsindendir.
    pub fn line(&mut self, s: &str, size: f32, weight: Weight) -> Line {
        let mut out = Line { size, ..Default::default() };
        let mut runs: Vec<(u16, String)> = Vec::new();
        for c in s.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{fe0f}' | '\u{200e}' | '\u{200f}')) {
            // Bosluk onceki parcada kalsin ki kelime bolunmesin.
            let f = match (c, runs.last()) {
                (' ', Some((f, _))) => *f,
                _ => self.pick(c, weight),
            };
            match runs.last_mut() {
                Some((last, text)) if *last == f => text.push(c),
                _ => runs.push((f, c.to_string())),
            }
        }
        for (f, text) in runs {
            let Some(font) = self.face(f) else { continue };
            let rtl = text.chars().any(|c| matches!(c as u32, 0x590..=0x8ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff));
            let arabic = text.chars().any(|c| matches!(c as u32, 0x600..=0x6ff | 0x750..=0x77f));
            let mut b = self.shape.builder(font).size(size);
            if rtl {
                b = b.direction(swash::shape::Direction::RightToLeft);
            }
            b = b.script(if arabic { Script::Arabic } else { Script::Latin });
            let mut shaper = b.build();
            shaper.add_str(&text);
            let mut place = |c: &swash::shape::cluster::GlyphCluster| {
                for g in c.glyphs {
                    out.glyphs.push(Placed { face: f, id: g.id, x: out.width + g.x });
                    out.width += g.advance;
                }
            };
            if rtl {
                let mut clusters: Vec<Vec<swash::shape::cluster::Glyph>> = Vec::new();
                shaper.shape_with(|c| clusters.push(c.glyphs.to_vec()));
                for g in clusters.into_iter().rev().flatten() {
                    out.glyphs.push(Placed { face: f, id: g.id, x: out.width + g.x });
                    out.width += g.advance;
                }
            } else {
                shaper.shape_with(&mut place);
            }
        }
        out
    }

    /// Sigmiyorsa sonuna "…" koyar.
    pub fn line_fit(&mut self, s: &str, size: f32, weight: Weight, max: f32) -> Line {
        let full = self.line(s, size, weight);
        if full.width <= max {
            return full;
        }
        let dots = self.line("…", size, weight).width;
        let chars: Vec<char> = s.chars().collect();
        let (mut lo, mut hi) = (0usize, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let part: String = chars[..mid].iter().collect();
            if self.line(part.trim_end(), size, weight).width + dots <= max {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let part: String = chars[..lo].iter().collect();
        self.line(&format!("{}…", part.trim_end()), size, weight)
    }

    /// Kelimelerden bolerek satirlara dizer; en fazla `max_lines` satir, kalani "…".
    pub fn wrap(&mut self, s: &str, size: f32, weight: Weight, max: f32, max_lines: usize) -> Vec<Line> {
        let mut out = Vec::new();
        let mut rest = s.trim_end();
        while !rest.is_empty() && out.len() + 1 < max_lines {
            if self.line(rest, size, weight).width <= max {
                break;
            }
            // Sigan en uzun parca; mumkunse son bosluktan bol.
            let mut end = 0;
            for (i, c) in rest.char_indices() {
                let e = i + c.len_utf8();
                if self.line(&rest[..e], size, weight).width > max && end > 0 {
                    break;
                }
                end = e;
            }
            if end >= rest.len() {
                break;
            }
            let cut = rest[..end].rfind(' ').filter(|c| *c > 0).unwrap_or(end);
            out.push(self.line(rest[..cut].trim_end(), size, weight));
            rest = rest[cut..].trim_start();
        }
        if !rest.is_empty() || out.is_empty() {
            out.push(self.line_fit(rest, size, weight, max));
        }
        out
    }

    /// Yazinin hangi harflerde alt satira gececegi: (bas, son). Aradaki bosluk ust satirda kalir.
    pub fn breaks(&mut self, s: &str, size: f32, weight: Weight, max: f32) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut at = 0;
        loop {
            let rest = &s[at..];
            if self.line(rest.trim_end(), size, weight).width <= max {
                out.push((at, s.len()));
                return out;
            }
            let ends: Vec<usize> = rest.char_indices().map(|(i, c)| i + c.len_utf8()).collect();
            let (mut lo, mut hi) = (0, ends.len() - 1);
            while lo < hi {
                let mid = (lo + hi).div_ceil(2);
                if self.line(rest[..ends[mid]].trim_end(), size, weight).width <= max { lo = mid } else { hi = mid - 1 }
            }
            let end = ends[lo];
            let cut = match rest[end..].starts_with(' ') || rest[..end].ends_with(' ') {
                true => end + rest[end..].len() - rest[end..].trim_start_matches(' ').len(),
                false => rest[..end].rfind(' ').map_or(end, |c| c + 1),
            };
            out.push((at, at + cut));
            at += cut;
        }
    }

    /// Rakamlari esit genislikte dizer; saat ve sure ziplamasin diye.
    pub fn line_tabular(&mut self, s: &str, size: f32, weight: Weight) -> Line {
        let cell = ('0'..='9').map(|c| self.line(&c.to_string(), size, weight).width).fold(0.0, f32::max);
        let mut out = Line { size, ..Default::default() };
        for c in s.chars() {
            let l = self.line(&c.to_string(), size, weight);
            let (adv, off) = if c.is_ascii_digit() { (cell, (cell - l.width) / 2.0) } else { (l.width, 0.0) };
            out.glyphs.extend(l.glyphs.iter().map(|g| Placed { x: out.width + off + g.x, ..*g }));
            out.width += adv;
        }
        out
    }

    pub fn glyph(&mut self, g: &Placed, size: f32, frac: u8) -> Option<&Glyph> {
        let key = (g.face, g.id, size.to_bits(), frac);
        if !self.cache.contains_key(&key) {
            if self.cache.len() >= MAX_GLYPHS {
                self.cache.clear();
            }
            let font = self.face(g.face)?;
            let mut scaler = self.scale.builder(font).size(size).hint(false).build();
            let img = Render::new(&[Source::Outline])
                .format(Format::Alpha)
                .offset(swash::zeno::Vector::new(frac as f32 / 4.0, 0.0))
                .render(&mut scaler, g.id);
            let glyph = match img {
                Some(i) => Glyph {
                    left: i.placement.left,
                    top: i.placement.top,
                    w: i.placement.width,
                    h: i.placement.height,
                    alpha: i.data,
                },
                None => Glyph { left: 0, top: 0, w: 0, h: 0, alpha: Vec::new() },
            };
            self.cache.insert(key, glyph);
        }
        self.cache.get(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text() -> Text {
        Text::new(&["/yok/boyle/dosya.ttf"], |p| std::fs::read(p).ok().map(|v| &*v.leak()))
    }

    #[test]
    fn uzun_yazi_kisalir() {
        let mut t = text();
        let l = t.line_fit("Çok uzun bir şarkı adı, sığmaması gerekiyor", 14.0, Weight::Medium, 90.0);
        assert!(l.width <= 90.0 && l.width > 50.0, "{}", l.width);
        assert!(t.line_fit("Kısa", 14.0, Weight::Medium, 90.0).glyphs.len() == 4);
        // Hic yer yoksa bile cokmemeli.
        t.line_fit("abc", 14.0, Weight::Medium, 0.0);
        t.line_fit("", 14.0, Weight::Medium, -5.0);
    }

    #[test]
    fn satirlara_bolunur() {
        let mut t = text();
        let l = t.wrap("Markete git ve akşam için süt, ekmek, yumurta al", 13.0, Weight::Medium, 120.0, 4);
        assert!(l.len() >= 2 && l.iter().all(|l| l.width <= 121.0));
        // Boslugu olmayan uzun kelime sonsuz donguye sokmamali.
        let l = t.wrap(&"ğ".repeat(200), 13.0, Weight::Medium, 60.0, 3);
        assert_eq!(l.len(), 3);
        assert_eq!(t.wrap("", 13.0, Weight::Medium, 60.0, 3).len(), 1);
        t.wrap("abc def", 13.0, Weight::Medium, 1.0, 3);
    }

    #[test]
    fn saat_genisligi_sabit() {
        let mut t = text();
        let a = t.line_tabular("11:11", 14.0, Weight::SemiBold).width;
        let b = t.line_tabular("08:48", 14.0, Weight::SemiBold).width;
        assert!((a - b).abs() < 0.01);
    }

    #[test]
    fn turkce_harfler_gomulu_yazi_tipinde_var() {
        let mut t = text();
        for c in "ğĞüÜşŞıİöÖçÇ".chars() {
            assert_ne!(t.faces[0].get().charmap().map(c), 0, "{c}");
        }
        assert_eq!(t.pick('漢', Weight::Medium), 0); // yedek yoksa ana yazi tipine duser
    }
}
