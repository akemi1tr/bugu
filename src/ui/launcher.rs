//! Hizli arama: yaz, Enter'a bas, acilsin.

use super::{panel_glass, Button, Key, Surface, PAD};
use crate::calc::{self, Answer};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Entry};
use crate::text::Weight;

const W: f32 = 560.0;
pub const HEAD: f32 = 58.0;
const ROW: f32 = 46.0;
const MAX: usize = 7;

pub struct Launcher {
    query: String,
    /// Yazilan bir hesapsa sonucu; ilk satirda durur.
    sum: Option<Answer>,
    found: Vec<Entry>,
    sel: usize,
    asked: Vec<String>,
}

/// Turkce harfleri sadelestirir: "Çizim" -> "cizim", "IŞIK" -> "isik".
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'I' | 'İ' | 'ı' => 'i'.to_lowercase(),
            'ş' | 'Ş' => 's'.to_lowercase(),
            'ğ' | 'Ğ' => 'g'.to_lowercase(),
            'ü' | 'Ü' => 'u'.to_lowercase(),
            'ö' | 'Ö' => 'o'.to_lowercase(),
            'ç' | 'Ç' => 'c'.to_lowercase(),
            c => c.to_lowercase(),
        })
        .filter(|c| *c != '\u{307}')
        .collect()
}

/// Buyuk puan = daha iyi. None = uymuyor.
fn score(name: &str, q: &str) -> Option<i32> {
    let n = fold(name);
    if n == q {
        return Some(1000);
    }
    if n.starts_with(q) {
        return Some(800 - n.len().min(200) as i32);
    }
    let words = || n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    if words().any(|w| w.starts_with(q)) {
        return Some(600 - n.len().min(200) as i32);
    }
    // "vs" -> "Visual Studio"
    let initials: String = words().filter_map(|w| w.chars().next()).collect();
    if q.len() > 1 && initials.starts_with(q) {
        return Some(550 - n.len().min(200) as i32);
    }
    if n.contains(q) {
        return Some(400 - n.len().min(200) as i32);
    }
    // Harfler sirayla geciyorsa zayif eslesme ("dscrd" -> "discord").
    let mut it = n.chars();
    (q.len() > 2 && q.chars().all(|c| it.any(|x| x == c))).then(|| 100 - n.len().min(90) as i32)
}

pub fn search(all: &[Entry], query: &str, max: usize) -> Vec<Entry> {
    let q = fold(query.trim());
    let mut v: Vec<(i32, &Entry)> = all
        .iter()
        .filter_map(|e| {
            let s = if q.is_empty() { 0 } else { score(&e.name, &q)? };
            Some((s + (e.uses.min(40) * 5) as i32, e))
        })
        .collect();
    if q.is_empty() {
        v.retain(|x| x.1.uses > 0);
    }
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.len().cmp(&b.1.name.len())).then_with(|| a.1.name.cmp(&b.1.name)));
    v.into_iter().take(max).map(|x| x.1.clone()).collect()
}

impl Launcher {
    pub fn new(ctx: &Ctx) -> Self {
        let mut l = Self { query: String::new(), sum: None, found: Vec::new(), sel: 0, asked: Vec::new() };
        l.refresh(ctx);
        l
    }
    fn refresh(&mut self, ctx: &Ctx) {
        self.sum = calc::answer(&self.query);
        self.found = search(&ctx.state.entries, &self.query, MAX - self.sum.is_some() as usize);
        self.sel = self.sel.min(self.rows().saturating_sub(1));
    }
    /// Son satir her zaman "dosyalarda ara".
    fn rows(&self) -> usize {
        self.sum.is_some() as usize + self.found.len() + !self.query.trim().is_empty() as usize
    }
    fn panel(&self) -> Rect {
        let n = self.rows();
        let h = HEAD + if n > 0 { n as f32 * ROW + 10.0 } else { 0.0 };
        Rect::new(PAD, PAD, W, h)
    }
    fn row(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + 8.0, r.y + HEAD + n as f32 * ROW, r.w - 16.0, ROW)
    }
    /// Kutuda yazi var mi?
    pub fn typing(&self) -> bool {
        !self.query.is_empty()
    }
    pub fn at(&self, r: Rect, p: (f32, f32)) -> Option<usize> {
        (0..self.rows()).find(|n| Self::row(r, *n).has(p))
    }
    pub fn select(&mut self, n: usize) {
        self.sel = n;
    }
    pub fn open(&self, n: usize) -> Option<Action> {
        let n = match &self.sum {
            Some(a) if n == 0 => return Some(Action::Copy(a.plain.clone())),
            Some(_) => n - 1,
            None => n,
        };
        match self.found.get(n) {
            Some(e) => Some(Action::Launch(e.target.clone())),
            None if n == self.found.len() && !self.query.trim().is_empty() => Some(Action::FindFiles(self.query.trim().to_string())),
            None => None,
        }
    }
    /// Yeni gorunen sonuclarin simgelerini iste.
    fn icons(&mut self, ctx: &Ctx) -> Option<Action> {
        let need: Vec<String> = self
            .found
            .iter()
            .map(|e| e.target.clone())
            .filter(|t| !ctx.state.entry_icons.contains_key(t) && !self.asked.contains(t))
            .collect();
        self.asked.extend(need.iter().cloned());
        (!need.is_empty()).then_some(Action::NeedIcons(need))
    }
    #[cfg_attr(windows, allow(dead_code))]
    pub fn type_text(&mut self, ctx: &Ctx, s: &str) {
        for c in s.chars() {
            self.key(ctx, Key::Char(c));
        }
    }
}

impl Surface for Launcher {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        let h = HEAD + (MAX + 1) as f32 * ROW + 10.0 + 2.0 * PAD;
        Rect::new((ctx.screen.0 - w) / 2.0, (ctx.screen.1 * 0.2).min((ctx.screen.1 - h).max(0.0)), w, h)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn needs(&mut self, ctx: &Ctx) -> Option<Action> {
        self.icons(ctx)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        if let Some(n) = p.and_then(|p| self.at(self.panel(), p)) {
            let new = n != self.sel;
            self.sel = n;
            return new;
        }
        false
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let n = self.at(self.panel(), p)?;
        if b == Button::Left { self.open(n) } else { None }
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        let n = self.rows();
        match k {
            Key::Esc => return Some(Action::ClosePanel),
            Key::Enter => return self.open(self.sel),
            Key::Down if n > 0 => self.sel = (self.sel + 1) % n,
            Key::Up if n > 0 => self.sel = (self.sel + n - 1) % n,
            Key::Back => {
                self.query.pop();
                self.sel = 0;
                self.refresh(ctx);
            }
            Key::Char(c) if !c.is_control() && self.query.chars().count() < 60 => {
                self.query.push(c);
                self.sel = 0;
                self.refresh(ctx);
            }
            _ => {}
        }
        self.icons(ctx)
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        self.paint_head(ctx, c, r);
        if self.rows() > 0 {
            c.fill(Rect::new(r.x + 16.0, r.y + HEAD - 3.0, r.w - 32.0, 1.0), 0.0, WHITE.a(0.10));
        }
        self.paint_rows(ctx, c, r);
    }
}

/// Baslat menusu de ayni kutuyu ve ayni sonuclari cizer.
impl Launcher {
    pub fn paint_head(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let y = r.y + HEAD / 2.0;
        c.icon(Icon::Search, (r.x + 30.0, y), 20.0, WHITE.a(0.8));
        let x = r.x + 54.0;
        if self.query.is_empty() {
            c.fill(Rect::new(x, y - 11.0, 2.0, 22.0), 1.0, ctx.cfg.accent);
            c.label("Uygulama ara ya da hesapla…", x + 7.0, y, 18.0, Weight::Medium, WHITE.a(0.42));
        } else {
            let w = c.label_fit(&self.query, x, y, 18.0, Weight::SemiBold, WHITE, r.w - 90.0);
            let space = if self.query.ends_with(' ') { 5.0 } else { 0.0 };
            c.fill(Rect::new(x + w + 2.0 + space, y - 11.0, 2.0, 22.0), 1.0, ctx.cfg.accent);
        }
    }
    pub fn paint_rows(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        for n in 0..self.rows() {
            let q = Self::row(r, n);
            let on = n == self.sel;
            if on {
                c.fill(q, 13.0, WHITE.a(0.12));
                c.icon(Icon::Enter, (q.x + q.w - 20.0, q.cy()), 14.0, WHITE.a(0.55));
            }
            let i = Rect::new(q.x + 10.0, q.cy() - 14.0, 28.0, 28.0);
            let ink = WHITE.a(if on { 1.0 } else { 0.86 });
            if let (Some(a), 0) = (&self.sum, n) {
                c.fill(i, 9.0, ctx.cfg.accent);
                c.icon(Icon::Calculator, (i.cx(), i.cy()), 17.0, Rgba(20, 16, 30, 1.0));
                let hint = "Enter: kopyala";
                let room = if on { 150.0 } else { 0.0 };
                c.label_fit(&format!("= {}", a.shown), q.x + 50.0, q.cy(), 19.0, Weight::Bold, WHITE, q.w - 70.0 - room);
                if on {
                    let l = c.text.line(hint, 12.5 * c.s, Weight::Medium);
                    c.draw(&l, q.x + q.w - 38.0 - l.width / c.s, q.cy(), WHITE.a(0.55));
                }
                continue;
            }
            match self.found.get(n - self.sum.is_some() as usize) {
                Some(e) => {
                    match ctx.state.entry_icons.get(&e.target) {
                        Some(m) => c.image(m.as_ref().as_ref(), i, 0.0),
                        None => c.fill(i, 8.0, WHITE.a(0.10)),
                    }
                    c.label_fit(&e.name, q.x + 50.0, q.cy(), 15.0, Weight::SemiBold, ink, q.w - 100.0);
                }
                None => {
                    c.icon(Icon::Files, (i.cx(), i.cy()), 20.0, WHITE.a(0.7));
                    let s = format!("Dosyalarda ara: {}", self.query.trim());
                    c.label_fit(&s, q.x + 50.0, q.cy(), 14.0, Weight::Medium, ink.a(0.85), q.w - 100.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Entry> {
        ["Discord", "Not Defteri", "Visual Studio Code", "Çizim", "Microsoft Edge", "Ayarlar", "IŞIK", "Steam"]
            .into_iter()
            .map(|n| Entry { name: n.into(), target: n.into(), uses: 0 })
            .collect()
    }
    fn first(q: &str) -> String {
        search(&all(), q, 5).first().map(|e| e.name.clone()).unwrap_or_default()
    }

    #[test]
    fn dogru_uygulamayi_bulur() {
        assert_eq!(first("dis"), "Discord");
        assert_eq!(first("defter"), "Not Defteri");
        assert_eq!(first("vsc"), "Visual Studio Code");
        assert_eq!(first("CIZIM"), "Çizim");
        assert_eq!(first("ışık"), "IŞIK");
        assert_eq!(first("edge"), "Microsoft Edge");
        assert_eq!(first("dscrd"), "Discord");
        assert_eq!(first("zzz"), "");
    }

    #[test]
    fn cok_kullanilan_one_gecer() {
        let mut a = all();
        a.push(Entry { name: "Stream Deck".into(), target: "x".into(), uses: 0 });
        assert_eq!(search(&a, "st", 5)[0].name, "Steam");
        a.last_mut().unwrap().uses = 10;
        assert_eq!(search(&a, "st", 5)[0].name, "Stream Deck");
        // Bos arama yalnizca kullanilmislari onerir.
        assert_eq!(search(&a, " ", 5).len(), 1);
    }
}
