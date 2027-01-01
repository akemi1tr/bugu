//! Yazi alani: imlec, secme, kelime kelime gezme, kopyalama. Tek ya da cok satirli cizilir.

use super::{Edit, Go, Key};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::text::Weight;

/// Bir tusun yaziya etkisi.
#[derive(Clone, Debug, PartialEq)]
pub enum Typed {
    /// Yalnizca imlec ya da secim oynadi.
    Moved,
    Changed,
    /// Bu yazi panoya konmali; `true` ise yazidan da kesildi.
    Copy(String, bool),
}

pub struct Field {
    text: String,
    /// Imlec ve secimin obur ucu, bayt olarak
    at: usize,
    from: usize,
    max: usize,
    /// Tiklanan yer; harflerin eni bilinince, cizerken imlece cevrilir.
    point: Option<((f32, f32), bool)>,
}

/// Yazinin gorunusu.
#[derive(Clone, Copy)]
pub struct Ink {
    pub size: f32,
    pub weight: Weight,
    pub col: Rgba,
    pub accent: Rgba,
    /// Klavye burada mi? Degilse imlec gorunmez.
    pub focus: bool,
}

impl Field {
    pub fn new(max: usize) -> Self {
        Self::with(max, "")
    }
    pub fn with(max: usize, text: &str) -> Self {
        Self { text: text.into(), at: text.len(), from: text.len(), max, point: None }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn clear(&mut self) {
        *self = Self::new(self.max);
    }
    pub fn take(&mut self) -> String {
        let t = std::mem::take(&mut self.text);
        self.clear();
        t
    }

    fn picked(&self) -> (usize, usize) {
        (self.at.min(self.from), self.at.max(self.from))
    }
    fn back(&self, i: usize) -> usize {
        self.text[..i].char_indices().next_back().map_or(0, |c| c.0)
    }
    fn next(&self, i: usize) -> usize {
        self.text[i..].chars().next().map_or(i, |c| i + c.len_utf8())
    }
    fn word_back(&self, i: usize) -> usize {
        let t = self.text[..i].trim_end();
        t.char_indices().rev().find(|c| c.1.is_whitespace()).map_or(0, |(n, c)| n + c.len_utf8())
    }
    fn word_next(&self, i: usize) -> usize {
        let t = &self.text[i..];
        let end = t.find(char::is_whitespace).unwrap_or(t.len());
        i + end + (t[end..].len() - t[end..].trim_start().len())
    }

    /// Secili yerin yerine yazar.
    fn put(&mut self, s: &str) {
        let (a, b) = self.picked();
        self.text.replace_range(a..b, s);
        self.at = a + s.len();
        self.from = self.at;
    }
    fn go(&mut self, to: usize, keep: bool) -> Typed {
        self.at = to;
        if !keep {
            self.from = to;
        }
        Typed::Moved
    }
    fn cut(&mut self, other: usize) -> Typed {
        if self.at == self.from {
            self.from = other;
        }
        self.put("");
        Typed::Changed
    }

    /// None: bu tus yaziyi ilgilendirmiyor (Enter, Esc, yukari, asagi).
    pub fn key(&mut self, k: Key) -> Option<Typed> {
        let (a, b) = self.picked();
        Some(match k {
            Key::Char(c) if !c.is_control() => {
                if self.text[..a].chars().count() + self.text[b..].chars().count() >= self.max {
                    return Some(Typed::Moved);
                }
                self.put(c.encode_utf8(&mut [0; 4]));
                Typed::Changed
            }
            Key::Back => self.cut(self.back(self.at)),
            // Secim varken ok tusu once secimi birakir.
            Key::Left if a != b => self.go(a, false),
            Key::Right if a != b => self.go(b, false),
            Key::Left => self.go(self.back(self.at), false),
            Key::Right => self.go(self.next(self.at), false),
            Key::Edit(e) => match e {
                Edit::Go(g, keep) => {
                    let to = match g {
                        Go::Left => self.back(self.at),
                        Go::Right => self.next(self.at),
                        Go::WordLeft => self.word_back(self.at),
                        Go::WordRight => self.word_next(self.at),
                        Go::Home => 0,
                        Go::End => self.text.len(),
                    };
                    self.go(to, keep)
                }
                Edit::Delete => self.cut(self.next(self.at)),
                Edit::WordBack => self.cut(self.word_back(self.at)),
                Edit::WordDelete => self.cut(self.word_next(self.at)),
                Edit::All => {
                    self.from = 0;
                    self.go(self.text.len(), true)
                }
                Edit::Copy if a != b => Typed::Copy(self.text[a..b].into(), false),
                Edit::Cut if a != b => {
                    let t = self.text[a..b].to_string();
                    self.put("");
                    Typed::Copy(t, true)
                }
                Edit::Copy | Edit::Cut | Edit::Undo => Typed::Moved,
            },
            _ => return None,
        })
    }

    /// Fare buraya basti (`keep` false) ya da buraya suruklendi.
    pub fn point(&mut self, p: (f32, f32), keep: bool) {
        self.point = Some((p, keep));
    }

    fn wide(&self, c: &mut Canvas, k: &Ink, a: usize, b: usize) -> f32 {
        if a >= b { 0.0 } else { c.own(|c| c.text.line(&self.text[a..b], k.size * c.s, k.weight)).width / c.s }
    }
    /// `a`dan baslayan parcada `x` hangi harfin onune duser?
    fn index(&self, c: &mut Canvas, k: &Ink, (a, b): (usize, usize), x: f32) -> usize {
        let v: Vec<usize> = self.text[a..b].char_indices().map(|i| a + i.0).chain([b]).collect();
        let (mut lo, mut hi) = (0, v.len() - 1);
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            // Harfin yarisini gecen tiklama ondan sonrasidir.
            let edge = (self.wide(c, k, a, v[mid - 1]) + self.wide(c, k, a, v[mid])) / 2.0;
            if x > edge { lo = mid } else { hi = mid - 1 }
        }
        v[lo]
    }

    fn paint_part(&self, c: &mut Canvas, k: &Ink, (a, b): (usize, usize), x: f32, cy: f32, last: bool) {
        let (s, e) = self.picked();
        let half = k.size * 0.62;
        if k.focus && s.max(a) < e.min(b) {
            let (l, r) = (self.wide(c, k, a, s.max(a)), self.wide(c, k, a, e.min(b)));
            c.fill(Rect::new(x + l, cy - half - 1.0, r - l, 2.0 * half + 2.0), 3.0, k.accent.a(0.38));
        }
        let l = c.own(|c| c.text.line(&self.text[a..b], k.size * c.s, k.weight));
        c.draw(&l, x, cy, k.col);
        if k.focus && self.at >= a && (self.at < b || last && self.at == b) {
            let q = x + self.wide(c, k, a, self.at) + 0.8;
            c.fill(Rect::new(q, cy - half - 0.5, 1.7, 2.0 * half + 1.0), 0.8, k.accent);
        }
    }

    /// Tek satir; sigmayan yazida imlecin oldugu yer gorunur. `x`ten yazinin sonuna kadar olan eni doner.
    pub fn paint(&mut self, c: &mut Canvas, k: &Ink, x: f32, cy: f32, room: f32) -> f32 {
        let start = |f: &Self, c: &mut Canvas| {
            let mut a = 0;
            while a < f.at && f.wide(c, k, a, f.at) > room {
                a = f.next(a);
            }
            a
        };
        let mut a = start(self, c);
        if let Some((p, keep)) = self.point.take() {
            let i = self.index(c, k, (a, self.text.len()), p.0 - x);
            self.go(i, keep);
            a = start(self, c);
        }
        let mut b = self.text.len();
        while b > self.at && self.wide(c, k, a, b) > room {
            b = self.back(b);
        }
        self.paint_part(c, k, (a, b), x, cy, true);
        self.wide(c, k, a, b)
    }

    /// Satirlara bolunmus yazi; `cy` ilk satirin ortasi.
    pub fn paint_lines(&mut self, c: &mut Canvas, k: &Ink, lines: &[(usize, usize)], x: f32, cy: f32, step: f32) {
        if let Some((p, keep)) = self.point.take() {
            let n = (((p.1 - cy) / step).round().max(0.0) as usize).min(lines.len() - 1);
            let (a, b) = lines[n];
            // Bolunen satirin sonundaki bosluk alt satirin basi gibi gorunur.
            let end = if n + 1 < lines.len() { self.back(b).max(a) } else { b };
            let i = self.index(c, k, (a, end), p.0 - x);
            self.go(i, keep);
        }
        for (n, l) in lines.iter().enumerate() {
            self.paint_part(c, k, *l, x, cy + n as f32 * step, n + 1 == lines.len());
        }
    }
}

/// Bos kutudaki aciklama ve imlec.
pub fn hint(c: &mut Canvas, k: &Ink, s: &str, x: f32, cy: f32, room: f32) {
    if k.focus {
        let half = k.size * 0.62;
        c.fill(Rect::new(x, cy - half - 0.5, 1.7, 2.0 * half + 1.0), 0.8, k.accent);
    }
    c.label_fit(s, x + 6.0, cy, k.size, Weight::Medium, WHITE.a(0.45), room - 6.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(f: &mut Field, v: &[Key]) {
        v.iter().for_each(|k| drop(f.key(*k)));
    }
    fn go(g: Go, keep: bool) -> Key {
        Key::Edit(Edit::Go(g, keep))
    }

    #[test]
    fn ortaya_yazilir_ve_silinir() {
        let mut f = Field::with(20, "şeker al");
        keys(&mut f, &[go(Go::Home, false), Key::Char('2'), Key::Char(' ')]);
        assert_eq!(f.text(), "2 şeker al");
        keys(&mut f, &[Key::Right, Key::Back, Key::Char('Ş')]);
        assert_eq!(f.text(), "2 Şeker al");
        keys(&mut f, &[Key::Edit(Edit::Delete)]);
        assert_eq!(f.text(), "2 Şker al");
        keys(&mut f, &[go(Go::End, false), Key::Edit(Edit::Delete), Key::Edit(Edit::WordBack)]);
        assert_eq!(f.text(), "2 Şker ");
        keys(&mut f, &[Key::Edit(Edit::WordBack), Key::Edit(Edit::WordBack), Key::Edit(Edit::WordBack), Key::Back]);
        assert!(f.is_empty());
    }

    #[test]
    fn secilen_yer_degisir_ve_kopyalanir() {
        let mut f = Field::with(20, "bir iki üç");
        keys(&mut f, &[go(Go::WordLeft, false), go(Go::WordLeft, true)]);
        assert_eq!(f.key(Key::Edit(Edit::Copy)), Some(Typed::Copy("iki ".into(), false)));
        assert_eq!(f.key(Key::Edit(Edit::Cut)), Some(Typed::Copy("iki ".into(), true)));
        assert_eq!(f.text(), "bir üç");
        keys(&mut f, &[Key::Edit(Edit::All), Key::Char('x')]);
        assert_eq!(f.text(), "x");
        keys(&mut f, &[Key::Edit(Edit::All), Key::Left, Key::Char('a')]);
        assert_eq!(f.text(), "ax");
        assert_eq!(f.key(Key::Edit(Edit::Copy)), Some(Typed::Moved));
        assert!(f.key(Key::Enter).is_none() && f.key(Key::Up).is_none());
    }

    #[test]
    fn sinir_asilmaz_ama_secim_degistirilebilir() {
        let mut f = Field::with(3, "abc");
        keys(&mut f, &[Key::Char('d')]);
        assert_eq!(f.text(), "abc");
        keys(&mut f, &[go(Go::Left, true), Key::Char('d')]);
        assert_eq!(f.text(), "abd");
    }

    #[test]
    fn tiklanan_harfe_gidilir() {
        let mut text = crate::text::Text::new(&[], |_| None);
        let mut cache = crate::gfx::GlassCache::default();
        let mut px = vec![0u8; 300 * 80 * 4];
        let mut c = Canvas::new(&mut px, 300, 80, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
        let k = Ink { size: 14.0, weight: Weight::Medium, col: WHITE, accent: WHITE, focus: true };
        let mut f = Field::with(90, "merhaba dünya");
        let w = f.wide(&mut c, &k, 0, 8);
        f.point((10.0 + w + 1.0, 20.0), false);
        f.paint(&mut c, &k, 10.0, 20.0, 280.0);
        assert_eq!(f.at, 8);
        f.point((400.0, 20.0), true);
        f.paint(&mut c, &k, 10.0, 20.0, 280.0);
        assert_eq!(f.key(Key::Edit(Edit::Copy)), Some(Typed::Copy("dünya".into(), false)));
        // Sigmayan yazida imlec hep gorunen yerdedir.
        let mut f = Field::with(200, &"uzun yazı ".repeat(12));
        assert!(f.paint(&mut c, &k, 10.0, 20.0, 100.0) <= 100.0);
        let v = c.text.breaks(f.text(), 14.0, Weight::Medium, 120.0);
        assert!(v.len() > 3 && v[0].0 == 0 && v.last().unwrap().1 == f.text().len() && v.windows(2).all(|p| p[0].1 == p[1].0));
        f.point((0.0, 200.0), false);
        f.paint_lines(&mut c, &k, &v, 10.0, 10.0, 18.0);
        assert_eq!(f.at, v[10.min(v.len() - 1)].0);
    }
}
