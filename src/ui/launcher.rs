//! Hizli arama: yaz, Enter'a bas, acilsin.

use super::flow::Flow;
use super::field::{hint, Field, Ink, Typed};
use super::{mark, panel_glass, Button, Key, Surface, PAD};
use crate::calc::{self, Answer};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Entry, FileHit};
use crate::text::Weight;

const W: f32 = 560.0;
pub const HEAD: f32 = 58.0;
pub const ROW: f32 = 46.0;
const MAX: usize = 7;

pub struct Launcher {
    query: Field,
    /// En fazla kac satir sigar
    pub max: usize,
    /// Yazilan bir hesapsa sonucu; ilk satirda durur.
    sum: Option<Answer>,
    found: Vec<Entry>,
    /// Uygulamalardan sonra gelen dosyalar
    files: Vec<FileHit>,
    sel: usize,
    asked: Vec<String>,
    /// Yazi kutusunda fareyle seciliyor
    held: bool,
    /// Kendi penceresindeyken canlidir; Baslat menusundeki kutu yerinde durur.
    flow: Option<Flow>,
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
        let mut l = Self { query: Field::new(60), max: MAX + 1, sum: None, found: Vec::new(), files: Vec::new(), sel: 0, asked: Vec::new(), held: false, flow: None };
        l.refresh(ctx);
        l
    }
    /// Ctrl+Space ile acilan kutu
    pub fn alive(ctx: &Ctx) -> Self {
        Self { flow: Some(Flow::new()), ..Self::new(ctx) }
    }
    fn refresh(&mut self, ctx: &Ctx) {
        self.sum = calc::answer(self.query.text());
        let room = MAX.min(self.max - 1) - self.sum.is_some() as usize;
        self.found = search(&ctx.state.entries, self.query.text(), room);
        // Yeni sonuclar gelene kadar eskilerden yazilana hala uyanlar durur; liste titremez.
        let q = fold(self.words());
        let fits = |h: &&FileHit| {
            let n = fold(&h.name);
            !q.is_empty() && q.split(|c: char| !c.is_alphanumeric()).all(|w| n.contains(w)) && !self.found.iter().any(|e| fold(&e.name) == n)
        };
        self.files = ctx.state.files.iter().filter(fits).cloned().collect();
        // Ikisi de varsa uygulamalar listenin hepsini doldurmaz.
        self.found.truncate(room - self.files.len().min(room / 2));
        self.files.truncate(room - self.found.len());
        self.sel = self.sel.min(self.rows().saturating_sub(1));
    }
    /// Son satir her zaman "dosyalarda ara".
    fn rows(&self) -> usize {
        self.sum.is_some() as usize + self.found.len() + self.files.len() + !self.words().is_empty() as usize
    }
    /// Yazilanin basindaki ve sonundaki bosluklar atilmis hali
    fn words(&self) -> &str {
        self.query.text().trim()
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
        if let Some(h) = n.checked_sub(self.found.len()).and_then(|n| self.files.get(n)) {
            return Some(Action::Launch(h.path.clone()));
        }
        match self.found.get(n) {
            Some(e) => Some(Action::Launch(e.target.clone())),
            None if n == self.found.len() + self.files.len() && !self.words().is_empty() => Some(Action::FindFiles(self.words().to_string())),
            None => None,
        }
    }
    /// Bu satirin sag tik menusu.
    pub fn menu(&self, n: usize) -> Option<Action> {
        let n = n.checked_sub(self.sum.is_some() as usize)?;
        if let Some(h) = n.checked_sub(self.found.len()).and_then(|n| self.files.get(n)) {
            return Some(Action::EntryMenu(h.name.clone(), h.path.clone()));
        }
        let e = self.found.get(n)?;
        Some(Action::EntryMenu(e.name.clone(), e.target.clone()))
    }
    /// Yazi kutusuna basildiysa imlec oraya gelir, surukledikce secer.
    pub fn grab(&mut self, r: Rect, p: (f32, f32)) {
        self.held = !self.query.is_empty() && Rect::new(r.x, r.y, r.w, HEAD).has(p);
        if self.held {
            self.query.point(p, false);
        }
    }
    /// Yeni gorunen sonuclarin simgelerini iste.
    fn icons(&mut self, ctx: &Ctx) -> Option<Action> {
        let need: Vec<String> = self
            .found
            .iter()
            .map(|e| e.target.clone())
            .chain(self.files.iter().map(|h| h.path.clone()))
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
    fn shrink(&self, ctx: &Ctx) -> f32 {
        super::compact(ctx)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.flow.as_mut().is_some_and(|f| f.tick(dt * ctx.cfg.speed))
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
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.at(self.panel(), p))
    }
    fn press(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab(self.panel(), p);
        None
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        if self.held {
            self.query.point(p, true);
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.held
    }
    fn cancel(&mut self, _: &Ctx) {
        self.held = false;
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if std::mem::take(&mut self.held) {
            return None;
        }
        let n = self.at(self.panel(), p)?;
        match b {
            Button::Left => self.open(n),
            Button::Right => self.menu(n),
            Button::Middle => None,
        }
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        let n = self.rows();
        match k {
            Key::Esc => return Some(Action::ClosePanel),
            Key::Enter => return self.open(self.sel),
            Key::Down | Key::Tab(false) if n > 0 => self.sel = (self.sel + 1) % n,
            Key::Up | Key::Tab(true) if n > 0 => self.sel = (self.sel + n - 1) % n,
            k => match self.query.key(k) {
                None | Some(Typed::Moved) => {}
                Some(Typed::Copy(t, false)) => return Some(Action::Clip(t)),
                Some(t) => {
                    self.sel = 0;
                    self.refresh(ctx);
                    if let Typed::Copy(t, _) = t {
                        return Some(Action::Clip(t));
                    }
                    // Simgeleri de o ister.
                    return Some(Action::SeekFiles(self.words().to_string()));
                }
            },
        }
        self.icons(ctx)
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        let body = self.flow.as_mut().map_or(r, |f| f.frame(r, HEAD));
        c.glass(body, 22.0, &ctx.back, &panel_glass(ctx));
        if let Some(f) = &self.flow {
            f.sheen(c, body, 22.0);
        }
        self.paint_head(ctx, c, Rect { x: body.x, w: body.w, ..r });
        if self.rows() > 0 {
            let far = ((body.h - HEAD) / 24.0).clamp(0.0, 1.0);
            c.fill(Rect::new(body.x + 16.0, r.y + HEAD - 3.0, body.w - 32.0, 1.0), 0.0, WHITE.a(0.10 * far));
        }
        self.paint_rows(ctx, c, r);
    }
}

/// Baslat menusu de ayni kutuyu ve ayni sonuclari cizer.
impl Launcher {
    pub fn paint_head(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let y = r.y + HEAD / 2.0;
        c.icon(Icon::Search, (r.x + 30.0, y), 20.0, WHITE.a(0.8));
        let x = r.x + 54.0;
        let k = Ink { size: 18.0, weight: Weight::SemiBold, col: WHITE, accent: ctx.cfg.accent, focus: true };
        if self.query.is_empty() {
            hint(c, &k, "Uygulama ya da dosya ara, hesapla…", x, y, r.w - 80.0);
        } else {
            self.query.paint(c, &k, x, y, r.w - 84.0);
        }
    }
    pub fn paint_rows(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let mut flow = self.flow.take();
        // Kutu henuz o kadar uzamadiysa altta kalan satir gorunmez.
        let low = flow.as_mut().map_or(f32::MAX, |f| r.y + f.frame(self.panel(), HEAD).h);
        if let Some(f) = flow.as_mut().filter(|_| self.rows() > 0) {
            let q = f.pick(Self::row(r, self.sel));
            c.fill(q, 13.0, WHITE.a(0.12 * ((low - q.y) / ROW).clamp(0.0, 1.0)));
        }
        let mut alive = Vec::new();
        for n in 0..self.rows() {
            let id = match self.found.get(n.wrapping_sub(self.sum.is_some() as usize)) {
                Some(e) => mark(&e.target),
                None => match n.checked_sub(self.sum.is_some() as usize + self.found.len()).and_then(|n| self.files.get(n)) {
                    Some(h) => mark(&h.path),
                    None => n.min(1) as u64 + (n >= self.found.len()) as u64,
                },
            };
            alive.push(id);
            let (a, dy) = flow.as_mut().map_or((1.0, 0.0), |f| f.row(id, n));
            let q = Self::row(r, n);
            let a = a * ((low - q.y) / ROW).clamp(0.0, 1.0);
            let still = flow.is_none();
            c.with_alpha(a, |c| self.paint_row(ctx, c, Rect { y: q.y + dy, ..q }, n, still));
        }
        if let Some(f) = &mut flow {
            f.done(&alive);
        }
        self.flow = flow;
    }

    fn paint_row(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, n: usize, still: bool) {
        {
            let on = n == self.sel;
            if on && still {
                c.fill(q, 13.0, WHITE.a(0.12));
            }
            if on {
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
                return;
            }
            let n = n - self.sum.is_some() as usize;
            if let Some(h) = n.checked_sub(self.found.len()).and_then(|n| self.files.get(n)) {
                super::app_icon(c, ctx.state.entry_icons.get(&h.path), ctx.state.no_icon.contains(&h.path), i);
                c.own(|c| c.label_fit(&h.name, q.x + 50.0, q.cy() - 8.0, 14.5, Weight::SemiBold, ink, q.w - 100.0));
                c.label_fit(&h.place, q.x + 50.0, q.cy() + 10.0, 11.5, Weight::Medium, WHITE.a(0.62), q.w - 100.0);
                return;
            }
            match self.found.get(n) {
                Some(e) => {
                    super::app_icon(c, ctx.state.entry_icons.get(&e.target), ctx.state.no_icon.contains(&e.target), i);
                    c.own(|c| c.label_fit(&e.name, q.x + 50.0, q.cy(), 15.0, Weight::SemiBold, ink, q.w - 100.0));
                }
                None => {
                    c.icon(Icon::Files, (i.cx(), i.cy()), 20.0, WHITE.a(0.7));
                    let s = format!("Dosya Gezgini'nde ara: {}", self.words());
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

    #[test]
    fn dosyalar_uygulamalardan_sonra_gelir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.state.entries = all().into();
        let mut l = Launcher::new(&c);
        assert_eq!(l.key(&c, Key::Char('d')), Some(Action::SeekFiles("d".into())));
        "is".chars().for_each(|k| drop(l.key(&c, Key::Char(k))));
        let hit = |n: &str| FileHit { name: n.into(), place: "Belgeler".into(), path: format!("C:\\{n}") };
        c.state.files = vec![hit("dis-hekimi.pdf"), hit("baska.txt"), hit("Diş.png")];
        l.changed(&c);
        assert_eq!(l.rows(), 4, "uygulama, uyan iki dosya ve Gezgin satiri");
        assert_eq!(l.open(0), Some(Action::Launch("Discord".into())));
        assert_eq!(l.open(2), Some(Action::Launch("C:\\Diş.png".into())));
        assert_eq!(l.menu(1), Some(Action::EntryMenu("dis-hekimi.pdf".into(), "C:\\dis-hekimi.pdf".into())));
        assert_eq!(l.open(3), Some(Action::FindFiles("dis".into())));
        c.state.files = (0..20).map(|n| hit(&format!("dis{n}"))).collect();
        l.changed(&c);
        assert_eq!((l.rows(), l.found.len()), (MAX + 1, 1), "liste tasmaz");
    }
}
