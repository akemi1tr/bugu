//! Masaustu widget'lari: pencerelerin altinda, duvar kagidinin ustunde durur; tutup tasinir.
//! Yeni widget eklemek icin: `Kind`e bir ad, `Kind::ALL`a bir satir, `Card::paint` icine cizimi.
//! Veri degismedikce cizilmez; ustu kapaliyken hic calismaz.

use super::island::music::{art, time};
use super::{center, corner, mark, panel_glass, quick, squeeze, Button, Key, Spot, Surface, PAD};
use crate::anim::Spring;
use crate::date;
use crate::gfx::{Canvas, Glass, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Board, Ctx, Panel, Widget};
use crate::text::Weight;
use crate::timer::Kind as Count;
use crate::weather;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Clock,
    Weather,
    System,
    Music,
    Calendar,
    Focus,
    Water,
    /// Duvar kagidina yazilmis gun adi; cercevesiz
    Day,
    /// Calan sarkinin sozleri; cercevesiz
    Lyrics,
}

/// Gunluk hedef, bardak
pub const GLASSES: u8 = 8;
/// Widget'larin arasinda birakilan ara
pub const GAP: f32 = 12.0;
/// Bu kadar yaklasinca digerleriyle hizalanir.
const SNAP: f32 = 9.0;
const DARK: Rgba = Rgba(20, 16, 30, 1.0);
const BLUE: Rgba = Rgba(110, 190, 255, 1.0);

impl Kind {
    pub const ALL: [(Kind, &'static str, &'static str, Icon); 9] = [
        (Kind::Clock, "saat", "Saat", Icon::Clock),
        (Kind::Weather, "hava", "Hava durumu", Icon::CloudSun),
        (Kind::System, "sistem", "Sistem", Icon::Cpu),
        (Kind::Music, "muzik", "Müzik", Icon::Music),
        (Kind::Calendar, "takvim", "Takvim", Icon::Days),
        (Kind::Focus, "odak", "Odak", Icon::Target),
        (Kind::Water, "su", "Su", Icon::Drop),
        (Kind::Day, "gun", "Gün yazısı", Icon::Sun),
        (Kind::Lyrics, "soz", "Şarkı sözü", Icon::Quotes),
    ];
    fn row(self) -> (Kind, &'static str, &'static str, Icon) {
        Self::ALL[self as usize]
    }
    pub fn key(self) -> &'static str {
        self.row().1
    }
    pub fn name(self) -> &'static str {
        self.row().2
    }
    pub fn find(s: &str) -> Option<Kind> {
        Self::ALL.iter().find(|k| k.1 == s).map(|k| k.0)
    }
    /// Boyu (en, yukseklik)
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Clock => (260.0, 116.0),
            Kind::Weather => (260.0, 158.0),
            Kind::System => (260.0, 128.0),
            Kind::Music => (260.0, 112.0),
            Kind::Calendar => (260.0, 236.0),
            Kind::Focus => (260.0, 112.0),
            Kind::Water => (260.0, 104.0),
            Kind::Day => (580.0, 146.0),
            Kind::Lyrics => (580.0, 118.0),
        }
    }
    /// Cam kutusu olmayan, dogrudan duvar kagidina yazilan widget
    fn bare(self) -> bool {
        matches!(self, Kind::Day | Kind::Lyrics)
    }
}

/// Ekranda kapladigi yer.
pub fn rect(w: &Widget) -> Rect {
    let (s, k) = (w.kind.size(), w.zoom());
    Rect::new(w.pos.0, w.pos.1, s.0 * k, s.1 * k)
}

fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// Yeni widget icin bos yer: sol ustten baslayip asagi, sonra saga.
pub fn free_spot(board: &Board, kind: Kind, screen: usize, area: (f32, f32)) -> (f32, f32) {
    let (w, h) = kind.size();
    let taken: Vec<Rect> = board.items.iter().filter(|i| i.screen == screen).map(rect).collect();
    // Duvar kagidina yazilanlar ortaya yakisir: gun ustte, soz altta.
    if kind.bare() {
        let r = Rect::new((area.0 - w) / 2.0, if kind == Kind::Day { 120.0 } else { area.1 - h - 130.0 }, w, h);
        if !taken.iter().any(|t| overlap(&r, t)) {
            return (r.x, r.y);
        }
    }
    let mut x = 24.0;
    while x + w <= area.0 - 8.0 {
        let mut y = 64.0;
        while y + h <= area.1 - 84.0 {
            let r = Rect::new(x, y, w, h);
            match taken.iter().find(|t| overlap(&r.inset(-GAP + 0.5), t)) {
                Some(t) => y = t.y + t.h + GAP,
                None => return (x, y),
            }
        }
        x += w + GAP;
    }
    (24.0, 64.0)
}

/// Baska widget'in ustune birakildiysa en yakin bos yere kayar.
fn settle(r: Rect, others: &[Rect], area: (f32, f32)) -> (f32, f32) {
    let fits = |p: (f32, f32)| {
        let q = Rect::new(p.0, p.1, r.w, r.h);
        p.0 >= 0.0 && p.1 >= 0.0 && p.0 + r.w <= area.0 && p.1 + r.h <= area.1 && !others.iter().any(|o| overlap(&q.inset(0.5), o))
    };
    if fits((r.x, r.y)) {
        return (r.x, r.y);
    }
    // Adaylar: her komsunun dort yani, hem birakilan yerin hem komsunun hizasinda
    let xs: Vec<f32> = others.iter().flat_map(|o| [o.x - GAP - r.w, o.x + o.w + GAP, o.x]).chain([r.x]).collect();
    let ys: Vec<f32> = others.iter().flat_map(|o| [o.y - GAP - r.h, o.y + o.h + GAP, o.y]).chain([r.y]).collect();
    let all = xs.iter().flat_map(|x| ys.iter().map(move |y| (*x, *y))).filter(|p| fits(*p));
    all.min_by(|a, b| (a.0 - r.x).hypot(a.1 - r.y).total_cmp(&(b.0 - r.x).hypot(b.1 - r.y))).unwrap_or((r.x, r.y))
}

/// Suruklenirken komsularin kenarlarina yapisir.
fn snap(r: Rect, others: &[Rect]) -> (f32, f32) {
    let near = |v: f32, all: Vec<f32>| {
        all.into_iter().filter(|a| (a - v).abs() < SNAP).min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs())).unwrap_or(v)
    };
    let xs = others.iter().flat_map(|o| [o.x, o.x + o.w - r.w, o.x + o.w + GAP, o.x - GAP - r.w]).collect();
    let ys = others.iter().flat_map(|o| [o.y, o.y + o.h - r.h, o.y + o.h + GAP, o.y - GAP - r.h]).collect();
    (near(r.x, xs), near(r.y, ys))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Open,
    Prev,
    Toggle,
    Next,
    Start(u32),
    Loop,
    Stop,
    Glass(u8),
    More,
}

pub struct Card {
    kind: Kind,
    /// Sol ust kose, kucultulmus birimle
    pos: (f32, f32),
    zoom: f32,
    mouse: Option<(f32, f32)>,
    grab: Option<((f32, f32), (f32, f32), bool)>,
    /// Gosterilen verinin parmak izi; ayni kaldikca yeniden cizilmez.
    seen: u64,
    /// Soylenen satir ve yerine gelisi
    line: Option<usize>,
    turn: Spring,
}

impl Card {
    pub fn new(w: &Widget) -> Self {
        let k = w.zoom();
        Self { kind: w.kind, pos: (w.pos.0 / k, w.pos.1 / k), zoom: k, mouse: None, grab: None, seen: 0, line: None, turn: Spring::new(1.0, 0.42, 0.0) }
    }

    /// Ekran kuculmusse widget disarida kalmasin. `ctx` ekranin asil olculeridir.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn fit(&mut self, ctx: &Ctx) {
        let (s, k) = (self.kind.size(), self.zoom);
        self.pos.0 = self.pos.0.clamp(0.0, (ctx.screen.0 / k - s.0).max(0.0));
        self.pos.1 = self.pos.1.clamp(0.0, (ctx.screen.1 / k - s.1).max(0.0));
    }

    fn panel(&self) -> Rect {
        let s = self.kind.size();
        Rect::new(PAD, PAD, s.0, s.1)
    }

    /// O an gorunen ekrandaki diger widget'lar.
    fn others(&self, ctx: &Ctx) -> Vec<Rect> {
        ctx.state.board.items.iter().filter(|w| w.kind != self.kind && w.screen == ctx.at).map(rect).collect()
    }

    fn sign(&self, ctx: &Ctx) -> u64 {
        let s = &ctx.state;
        let t = &s.clock;
        match self.kind {
            Kind::Clock => mark(&(t, ctx.cfg.clock24)),
            Kind::Weather => mark(&(&s.weather, s.sky, &ctx.cfg.city)),
            Kind::System => mark(&s.vitals),
            Kind::Music => mark(&(s.media.as_ref().map(|m| (&m.title, &m.artist, m.playing, m.art.as_ref().map(std::sync::Arc::as_ptr), m.dur as u32, m.pos as u32)),)),
            Kind::Calendar => mark(&(t.day, t.month, t.year, s.notes.items.len())),
            Kind::Focus => mark(&(s.timer.map(|t| (t.running(), t.kind, t.minutes(), t.round)), ctx.cfg.focus)),
            Kind::Water => mark(&s.board.water),
            Kind::Day => mark(&(t, ctx.cfg.clock24, s.board.locked)),
            Kind::Lyrics => mark(&(s.verse(ctx.now).map(|v| v.0), s.media.as_ref().map(|m| (&m.title, m.playing)), ctx.cfg.lyrics, s.board.locked, matches!(s.words, crate::state::Words::Lines(_)))),
        }
    }

    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if !r.has(p) {
            return None;
        }
        let near = |k: (f32, f32), d: f32| (p.0 - k.0).hypot(p.1 - k.1) < d;
        match self.kind {
            Kind::Weather | Kind::Calendar | Kind::System => Some(Hit::Open),
            Kind::Music if ctx.state.media.is_some() => {
                [Hit::Prev, Hit::Toggle, Hit::Next].into_iter().enumerate().find(|(n, _)| near(song_button(r, *n), 17.0)).map(|h| h.1)
            }
            Kind::Focus => match ctx.state.timer {
                Some(_) => {
                    let b = [Hit::Toggle, Hit::Stop];
                    b.into_iter().enumerate().find(|(n, _)| timer_button(r, *n).has(p)).map(|h| h.1)
                }
                None if chip(r, 0).has(p) => Some(Hit::Loop),
                None => (1..4).find(|n| chip(r, *n).has(p)).map(|n| Hit::Start(MINUTES[n - 1])),
            },
            Kind::Water => {
                let n = (0..GLASSES).find(|n| drop_at(r, *n).inset(-3.0).has(p));
                n.map(Hit::Glass).or_else(|| more(r).has(p).then_some(Hit::More))
            }
            Kind::Lyrics if !ctx.cfg.lyrics => Some(Hit::Open),
            _ => None,
        }
    }
}

const MINUTES: [u32; 3] = [5, 15, 30];

fn song_button(r: Rect, n: usize) -> (f32, f32) {
    (r.x + 122.0 + n as f32 * 40.0, r.y + 76.0)
}
fn timer_button(r: Rect, n: usize) -> Rect {
    Rect::new(r.x + 112.0 + n as f32 * 68.0, r.y + 62.0, 60.0, 32.0)
}
/// 0 = odak dongusu, sonrakiler dakika
fn chip(r: Rect, n: usize) -> Rect {
    if n == 0 {
        return Rect::new(r.x + 14.0, r.y + 62.0, 92.0, 36.0);
    }
    Rect::new(r.x + 114.0 + (n - 1) as f32 * 45.0, r.y + 62.0, 40.0, 36.0)
}
fn drop_at(r: Rect, n: u8) -> Rect {
    Rect::new(r.x + 14.0 + n as f32 * 23.0, r.y + 58.0, 19.0, 28.0)
}
fn more(r: Rect) -> Rect {
    Rect::new(r.x + r.w - 52.0, r.y + 54.0, 38.0, 36.0)
}

/// Harf arasi, harf boyuna gore
const SPACE: f32 = 0.44;

fn upper(s: &str) -> String {
    s.chars().map(|c| match c { 'i' => 'İ', 'ı' => 'I', c => c.to_uppercase().next().unwrap_or(c) }).collect()
}

type Strokes = &'static [&'static [(f32, f32)]];

/// Gun adlarinin genis, cizgisel harfleri: (en, cizgiler). Boy 1 birimdir.
fn letter(c: char) -> (f32, Strokes) {
    const TAIL: &[(f32, f32)] = &[(0.50, 1.0), (0.50, 1.10), (0.42, 1.26)];
    const S: &[(f32, f32)] = &[(0.94, 0.0), (0.18, 0.0), (0.03, 0.08), (0.0, 0.2), (0.0, 0.3), (0.03, 0.42), (0.18, 0.5), (0.78, 0.5), (0.92, 0.58), (0.96, 0.7), (0.96, 0.8), (0.92, 0.92), (0.78, 1.0), (0.0, 1.0)];
    const C: &[(f32, f32)] = &[(0.96, 0.0), (0.24, 0.0), (0.07, 0.07), (0.0, 0.24), (0.0, 0.76), (0.07, 0.93), (0.24, 1.0), (0.96, 1.0)];
    const I: &[(f32, f32)] = &[(0.0, 0.0), (0.0, 1.0)];
    const BOWL: &[(f32, f32)] = &[(0.0, 1.0), (0.0, 0.0), (0.74, 0.0), (0.88, 0.06), (0.95, 0.2), (0.95, 0.36), (0.88, 0.5), (0.74, 0.56), (0.24, 0.56)];
    match c {
        'A' => (1.06, &[&[(0.0, 1.0), (0.53, 0.0), (1.06, 1.0)]]),
        'B' => (0.96, &[&[(0.0, 0.0), (0.0, 1.0), (0.76, 1.0), (0.90, 0.94), (0.96, 0.82), (0.96, 0.68), (0.90, 0.56), (0.76, 0.5), (0.24, 0.5)], &[(0.0, 0.0), (0.70, 0.0), (0.85, 0.06), (0.90, 0.18), (0.90, 0.32), (0.84, 0.44), (0.76, 0.5)]]),
        'C' => (0.96, &[C]),
        'Ç' => (0.96, &[C, TAIL]),
        'E' => (0.88, &[&[(0.0, 0.0), (0.88, 0.0)], &[(0.0, 0.5), (0.74, 0.5)], &[(0.0, 1.0), (0.88, 1.0)]]),
        'I' => (0.0, &[I]),
        'İ' => (0.0, &[I, &[(0.0, -0.26), (0.0, -0.255)]]),
        'L' => (0.82, &[&[(0.0, 0.0), (0.0, 1.0), (0.82, 1.0)]]),
        'M' => (1.12, &[&[(0.0, 1.0), (0.0, 0.0), (0.56, 0.62), (1.12, 0.0), (1.12, 1.0)]]),
        'N' => (0.98, &[&[(0.0, 1.0), (0.0, 0.0), (0.98, 1.0), (0.98, 0.0)]]),
        'X' => (0.98, &[&[(0.0, 0.0), (0.98, 1.0)], &[(0.98, 0.0), (0.0, 1.0)]]),
        'Ə' => (0.96, &[&[(0.0, 0.0), (0.72, 0.0), (0.89, 0.07), (0.96, 0.24), (0.96, 0.76), (0.89, 0.93), (0.72, 1.0), (0.24, 1.0), (0.07, 0.93), (0.0, 0.76), (0.0, 0.5), (0.96, 0.5)]]),
        'Ü' => (0.98, &[&[(0.0, 0.0), (0.0, 0.76), (0.07, 0.93), (0.24, 1.0), (0.74, 1.0), (0.91, 0.93), (0.98, 0.76), (0.98, 0.0)], &[(0.3, -0.26), (0.3, -0.255)], &[(0.68, -0.26), (0.68, -0.255)]]),
        'P' => (0.95, &[BOWL]),
        'R' => (0.98, &[BOWL, &[(0.56, 0.56), (0.98, 1.0)]]),
        'S' => (0.96, &[S]),
        'Ş' => (0.96, &[S, TAIL]),
        'T' => (0.98, &[&[(0.0, 0.0), (0.98, 0.0)], &[(0.49, 0.22), (0.49, 1.0)]]),
        'U' => (0.98, &[&[(0.0, 0.0), (0.0, 0.76), (0.07, 0.93), (0.24, 1.0), (0.74, 1.0), (0.91, 0.93), (0.98, 0.76), (0.98, 0.0)]]),
        'Z' => (0.94, &[&[(0.02, 0.0), (0.94, 0.0), (0.0, 1.0), (0.94, 1.0)]]),
        _ => (0.4, &[]),
    }
}

fn write(c: &mut Canvas, s: &str, at: (f32, f32), h: f32, width: f32, col: Rgba) {
    let mut x = at.0;
    for l in s.chars() {
        let (w, lines) = letter(l);
        for p in lines {
            let v: Vec<(f32, f32)> = p.iter().map(|q| (x + q.0 * h, at.1 + q.1 * h)).collect();
            c.line(&v, width, col);
        }
        x += (w + SPACE) * h;
    }
}

/// "3,4 MB/sn"
pub fn speed(b: u64) -> String {
    let k = b as f32 / 1024.0;
    if k < 1000.0 { format!("{k:.0} KB/sn") } else { format!("{:.1} MB/sn", k / 1024.0).replace('.', ",") }
}

impl Card {
    fn head(c: &mut Canvas, r: Rect, icon: Icon, name: &str, col: Rgba) {
        c.icon(icon, (r.x + 23.0, r.y + 22.0), 15.0, col);
        c.label(name, r.x + 37.0, r.y + 22.0, 12.5, Weight::SemiBold, WHITE.a(0.78));
    }

    fn city(ctx: &Ctx, c: &mut Canvas, r: Rect, icon: Icon, name: &str) {
        Self::head(c, r, icon, name, ctx.cfg.accent);
        center(c, "Şehrini seçmek için tıkla", r.cx(), r.cy() + 8.0, 13.0, Weight::SemiBold, WHITE.a(0.8));
    }

    fn body(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        match self.kind {
            Kind::Clock => {
                let l = c.text.line_tabular(&s.clock.time(ctx.cfg.clock24), if ctx.cfg.clock24 { 58.0 } else { 44.0 } * c.s, Weight::Bold);
                c.draw(&l, r.cx() - l.width / c.s / 2.0, r.y + 48.0, WHITE);
                center(c, &s.clock.date(), r.cx(), r.y + 90.0, 14.0, Weight::SemiBold, accent);
            }
            Kind::Weather => {
                let (Some(w), Some(city)) = (&s.weather, &ctx.cfg.city) else {
                    if ctx.cfg.city.is_none() {
                        return Self::city(ctx, c, r, Icon::CloudSun, "Hava durumu");
                    }
                    Self::head(c, r, Icon::CloudSun, "Hava durumu", accent);
                    let t = if s.sky == crate::state::Sky::Failed { "Şu an ulaşılamıyor" } else { "Bakılıyor…" };
                    return center(c, t, r.cx(), r.cy() + 8.0, 13.0, Weight::Medium, WHITE.a(0.7));
                };
                let (i, k) = weather::look(w.code, w.day);
                c.sky(i, (r.x + 42.0, r.y + 40.0), 46.0, k);
                let l = c.text.line(&weather::degrees(w.temp), 34.0 * c.s, Weight::Bold);
                c.draw(&l, r.x + 74.0, r.y + 38.0, WHITE);
                let x = r.x + 84.0 + l.width / c.s;
                c.label_fit(weather::describe(w.code), x, r.y + 30.0, 13.5, Weight::Bold, WHITE, r.x + r.w - 12.0 - x);
                c.label_fit(&city.name, x, r.y + 48.0, 12.0, Weight::Medium, WHITE.a(0.66), r.x + r.w - 12.0 - x);
                c.fill(Rect::new(r.x + 14.0, r.y + 76.0, r.w - 28.0, 1.0), 0.5, WHITE.a(0.12));
                let days: Vec<_> = w.days.iter().skip(1).take(5).collect();
                let step = (r.w - 20.0) / days.len().max(1) as f32;
                for (n, d) in days.into_iter().enumerate() {
                    let x = r.x + 10.0 + (n as f32 + 0.5) * step;
                    center(c, date::short(d.weekday as usize), x, r.y + 91.0, 11.5, Weight::SemiBold, WHITE.a(0.66));
                    let (i, k) = weather::look(d.code, true);
                    c.sky(i, (x, r.y + 112.0), 20.0, k);
                    center(c, &weather::degrees(d.hi), x, r.y + 133.0, 12.5, Weight::Bold, WHITE);
                    center(c, &weather::degrees(d.lo), x, r.y + 147.0, 10.5, Weight::Medium, WHITE.a(0.55));
                }
            }
            Kind::System => {
                let v = &s.vitals;
                for (n, (name, f)) in [("İşlemci", v.cpu), ("RAM", v.mem)].into_iter().enumerate() {
                    let m = (r.x + 45.0 + n as f32 * 74.0, r.y + 52.0);
                    let col = if f > 0.88 { quick::RED } else { accent };
                    c.ring(m, 28.0, 5.5, f, WHITE.a(0.14), col);
                    let l = c.text.line_tabular(&format!("%{:.0}", f * 100.0), 14.0 * c.s, Weight::Bold);
                    c.draw(&l, m.0 - l.width / c.s / 2.0, m.1, WHITE);
                    center(c, name, m.0, r.y + 100.0, 12.0, Weight::SemiBold, WHITE.a(0.7));
                }
                let x = r.x + 168.0;
                let free = v.disk.map_or("-".into(), |g| format!("{g} GB boş"));
                for (n, (i, t)) in [(Icon::Disk, free), (Icon::Down, speed(v.down)), (Icon::Up, speed(v.up))].into_iter().enumerate() {
                    let y = r.y + 32.0 + n as f32 * 30.0;
                    c.icon(i, (x, y), 13.5, accent);
                    c.label_fit(&t, x + 13.0, y, 12.0, Weight::SemiBold, WHITE.a(0.9), r.x + r.w - 8.0 - x - 13.0);
                }
            }
            Kind::Music => {
                let Some(m) = &s.media else {
                    c.icon(Icon::Music, (r.cx(), r.y + 40.0), 24.0, WHITE.a(0.5));
                    return center(c, "Şu an çalan bir şey yok", r.cx(), r.y + 74.0, 13.0, Weight::Medium, WHITE.a(0.7));
                };
                art(c, m, Rect::new(r.x + 12.0, r.y + 12.0, 88.0, 88.0), 14.0);
                let (x, w) = (r.x + 112.0, r.w - 124.0);
                c.own(|c| c.label_fit(&m.title, x, r.y + 24.0, 14.5, Weight::Bold, WHITE, w));
                c.label_fit(&m.artist, x, r.y + 43.0, 12.5, Weight::Medium, WHITE.a(0.68), w);
                for (n, i) in [Icon::Prev, if m.playing { Icon::Pause } else { Icon::Play }, Icon::Next].into_iter().enumerate() {
                    let p = song_button(r, n);
                    if hot == Some([Hit::Prev, Hit::Toggle, Hit::Next][n]) {
                        c.fill(Rect::new(p.0 - 15.0, p.1 - 15.0, 30.0, 30.0), 15.0, WHITE.a(0.16));
                    }
                    c.icon(i, p, if n == 1 { 20.0 } else { 16.0 }, WHITE.a(0.95));
                }
                if m.dur > 0.5 {
                    let l = c.text.line_tabular(&time(m.position(ctx.now)), 11.0 * c.s, Weight::SemiBold);
                    c.draw(&l, r.x + r.w - 13.0 - l.width / c.s, r.y + 76.0, WHITE.a(0.6));
                    let t = Rect::new(x, r.y + 97.0, w, 3.0);
                    c.fill(t, 1.5, WHITE.a(0.18));
                    c.fill(Rect { w: (w * m.fraction(ctx.now)).max(3.0), ..t }, 1.5, accent);
                }
            }
            Kind::Calendar => {
                let t = &s.clock;
                let y = t.year as i32;
                c.label(date::month(t.month), r.x + 18.0, r.y + 23.0, 15.0, Weight::Bold, WHITE);
                let l = c.text.line(&y.to_string(), 13.0 * c.s, Weight::SemiBold);
                c.draw(&l, r.x + r.w - 18.0 - l.width / c.s, r.y + 23.0, WHITE.a(0.55));
                let step = (r.w - 20.0) / 7.0;
                let at = |n: usize| r.x + 10.0 + (n as f32 + 0.5) * step;
                for (n, d) in (0..7).map(date::short).enumerate() {
                    center(c, d, at(n), r.y + 48.0, 11.0, Weight::SemiBold, WHITE.a(0.5));
                }
                for (n, (d, off)) in date::grid(y, t.month).into_iter().enumerate() {
                    if off != 0 {
                        continue;
                    }
                    let p = (at(n % 7), r.y + 71.0 + (n / 7) as f32 * 27.5);
                    let today = d == t.day;
                    if today {
                        c.fill(Rect::new(p.0 - 13.0, p.1 - 13.0, 26.0, 26.0), 13.0, accent);
                    }
                    let col = if today {
                        DARK
                    } else if date::holiday(y, t.month, d).is_some() {
                        accent
                    } else {
                        WHITE.a(if n % 7 > 4 { 0.6 } else { 0.92 })
                    };
                    let l = c.text.line_tabular(&d.to_string(), 13.0 * c.s, if today { Weight::Bold } else { Weight::SemiBold });
                    c.draw(&l, p.0 - l.width / c.s / 2.0, p.1, col);
                    if !today && s.notes.items.iter().any(|i| !i.done && crate::remind::find(&i.text).is_some_and(|w| crate::remind::on_day(w, y, t.month, d))) {
                        c.fill(Rect::new(p.0 - 1.5, p.1 + 9.5, 3.0, 3.0), 1.5, accent);
                    }
                }
            }
            Kind::Focus => {
                let button = |c: &mut Canvas, q: Rect, h: Hit, strong: bool| {
                    let over = hot == Some(h);
                    c.fill(q, 12.0, if strong { accent.a(if over { 1.0 } else { 0.88 }) } else { WHITE.a(if over { 0.2 } else { 0.1 }) });
                };
                let Some(t) = &s.timer else {
                    Self::head(c, r, Icon::Target, "Odak ve sayaç", accent);
                    let l = c.text.line(&format!("{} dk çalış, {} dk mola", ctx.cfg.focus, ctx.cfg.rest), 12.0 * c.s, Weight::Medium);
                    c.draw(&l, r.x + 16.0, r.y + 45.0, WHITE.a(0.6));
                    let q = chip(r, 0);
                    button(c, q, Hit::Loop, true);
                    c.icon(Icon::Play, (q.x + 19.0, q.cy()), 13.0, DARK);
                    c.label("Başla", q.x + 33.0, q.cy(), 13.0, Weight::Bold, DARK);
                    for (n, m) in MINUTES.into_iter().enumerate() {
                        let q = chip(r, n + 1);
                        button(c, q, Hit::Start(m), false);
                        center(c, &format!("{m} dk"), q.cx(), q.cy(), 12.0, Weight::SemiBold, WHITE);
                    }
                    return;
                };
                let on = t.running();
                let m = (r.x + 56.0, r.cy());
                c.ring(m, 39.0, 5.5, t.fraction(ctx.now), WHITE.a(0.14), if on { accent } else { WHITE.a(0.5) });
                let text = t.text(ctx.now);
                let l = c.text.line_tabular(&text, if text.len() > 5 { 14.0 } else { 19.0 } * c.s, Weight::Bold);
                c.draw(&l, m.0 - l.width / c.s / 2.0, m.1, WHITE.a(if on { 1.0 } else { 0.7 }));
                let name = match t.kind {
                    Count::Count => "Geri sayım",
                    Count::Focus => "Odak",
                    Count::Rest => "Mola",
                };
                c.label(if on { name } else { "Duraklatıldı" }, r.x + 113.0, r.y + 27.0, 15.0, Weight::Bold, WHITE);
                if t.kind != Count::Count {
                    c.label(&format!("{}. tur", t.round), r.x + 113.0, r.y + 46.0, 12.0, Weight::Medium, WHITE.a(0.62));
                }
                for (n, h) in [Hit::Toggle, Hit::Stop].into_iter().enumerate() {
                    let q = timer_button(r, n);
                    button(c, q, h, n == 0);
                    match n {
                        0 => c.icon(if on { Icon::Pause } else { Icon::Play }, (q.cx(), q.cy()), 15.0, DARK),
                        _ => center(c, "Bitir", q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE),
                    }
                }
            }
            Kind::Water => {
                let n = s.board.water;
                Self::head(c, r, Icon::Drop, "Su", BLUE);
                let t = if n >= GLASSES { "Bugünlük tamam!".into() } else { format!("{n} / {GLASSES} bardak") };
                let l = c.text.line(&t, 13.0 * c.s, Weight::Bold);
                c.draw(&l, r.x + r.w - 16.0 - l.width / c.s, r.y + 22.0, if n >= GLASSES { BLUE } else { WHITE });
                for k in 0..GLASSES {
                    let q = drop_at(r, k);
                    let over = hot == Some(Hit::Glass(k));
                    c.icon(Icon::Drop, (q.cx(), q.cy()), 23.0, if k < n { BLUE.a(if over { 0.8 } else { 1.0 }) } else { WHITE.a(if over { 0.32 } else { 0.16 }) });
                }
                let q = more(r);
                c.fill(q, 13.0, BLUE.a(if hot == Some(Hit::More) { 1.0 } else { 0.88 }));
                c.icon(Icon::Plus, (q.cx(), q.cy()), 15.0, DARK);
            }
            Kind::Day => {
                let t = &s.clock;
                let name = &upper(date::day(t.monday() as usize));
                let units: f32 = name.chars().map(|l| letter(l).0 + SPACE).sum::<f32>() - SPACE;
                let h = (52.0f32).min((r.w - 24.0) / units);
                let (x, y) = (r.cx() - units * h / 2.0, r.y + 20.0);
                // Acik duvar kagidinda da okunsun diye once genis ve soluk bir golge.
                for (w, a) in [(h * 0.36, 0.10), (h * 0.22, 0.16)] {
                    write(c, name, (x, y + 1.5), h, w, crate::gfx::BLACK.a(a * (1.0 - c.tone())));
                }
                write(c, name, (x, y), h, (h * 0.088).max(2.0), WHITE);
                let wide = |c: &mut Canvas, s: &str, y: f32, size: f32, gap: f32, col: Rgba| {
                    let v: Vec<_> = s.chars().map(|l| c.text.line(&l.to_string(), size * c.s, Weight::Bold)).collect();
                    let w: f32 = v.iter().map(|l| l.width / c.s + gap).sum::<f32>() - gap;
                    let mut x = r.cx() - w / 2.0;
                    for l in &v {
                        c.draw(l, x, y + 1.0, crate::gfx::BLACK.a(0.45 * (1.0 - c.tone())));
                        c.draw(l, x, y, col);
                        x += l.width / c.s + gap;
                    }
                };
                wide(c, &format!("{} {} {}", t.day, upper(date::month(t.month)), t.year), r.y + 98.0, 14.5, 3.2, accent);
                wide(c, &t.time(ctx.cfg.clock24), r.y + 124.0, 16.0, 2.4, WHITE);
            }
            Kind::Lyrics => {
                let put = |c: &mut Canvas, t: &str, y: f32, size: f32, w: Weight, a: f32| {
                    let l = c.text.line_fit(t, size * c.s, w, (r.w - 20.0) * c.s);
                    let x = r.cx() - l.width / c.s / 2.0;
                    for (dx, dy) in [(0.0, 1.5), (1.0, 0.5), (-1.0, 0.5)] {
                        c.draw(&l, x + dx, y + dy, crate::gfx::BLACK.a(0.34 * a * (1.0 - c.tone())));
                    }
                    c.draw(&l, x, y, WHITE.a(a));
                };
                if !ctx.cfg.lyrics {
                    return put(c, "Şarkı sözlerini açmak için tıkla", r.cy(), 18.0, Weight::Bold, 0.85);
                }
                match (s.verse(ctx.now), &s.media) {
                    (Some((n, v)), _) => {
                        let pos = s.media.as_ref().map_or(0.0, |m| m.elapsed(ctx.now));
                        let look = super::verse::Look { size: 38.0, glow: ctx.cfg.accent, shade: true, mood: super::verse::mood(ctx, v), clip: None };
                        super::verse::stage(c, r, v, n, pos, self.turn.x.clamp(0.0, 1.0), &look);
                    }
                    (None, Some(m)) => {
                        c.own(|c| put(c, &m.title, r.y + 48.0, 25.0, Weight::Bold, 0.95));
                        put(c, &m.artist, r.y + 80.0, 15.0, Weight::SemiBold, 0.62);
                    }
                    // Sarki yokken masaustu temiz kalsin.
                    _ if self.mouse.is_some() => put(c, "Şarkı çalınca sözleri burada akar", r.cy(), 16.0, Weight::SemiBold, 0.7),
                    _ => {}
                }
            }
        }
    }
}

impl Surface for Card {
    fn widget(&self) -> Option<Kind> {
        Some(self.kind)
    }
    fn vitals(&self) -> bool {
        self.kind == Kind::System
    }
    fn shrink(&self, _: &Ctx) -> f32 {
        self.zoom
    }
    fn bounds(&self, _: &Ctx) -> Rect {
        let s = self.kind.size();
        Rect::new(self.pos.0 - PAD, self.pos.1 - PAD, s.0 + 2.0 * PAD, s.1 + 2.0 * PAD)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        let line = ctx.state.verse(ctx.now).map(|v| v.0).filter(|_| self.kind == Kind::Lyrics);
        if std::mem::replace(&mut self.line, line) != line {
            self.turn.jump(0.0);
            self.turn.to(1.0);
        }
        let new = self.sign(ctx);
        std::mem::replace(&mut self.seen, new) != new
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.turn.step(dt * ctx.cfg.speed)
    }
    fn sings(&self) -> bool {
        self.kind == Kind::Lyrics && self.line.is_some()
    }
    fn each_second(&self) -> bool {
        matches!(self.kind, Kind::Music | Kind::Focus)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let (old_mouse, old) = (self.mouse, self.mouse.and_then(|p| self.hit(ctx, p)));
        self.mouse = p;
        // Cercevesiz widget'in yeri fare gelince ince bir cizgiyle belli olur.
        (self.kind.bare() && (old_mouse.is_some() != p.is_some())) || old != p.and_then(|p| self.hit(ctx, p)) && old != Some(Hit::Open)
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = (!ctx.state.board.locked && self.panel().has(p)).then_some((p, self.pos, false));
        None
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        let (from, free, moved) = self.grab.as_mut()?;
        // `p` pencerenin o anki yerine goredir; serbest yer yapismadan bagimsiz ilerler.
        let to = (self.pos.0 + p.0 - from.0, self.pos.1 + p.1 - from.1);
        *moved |= (to.0 - free.0).hypot(to.1 - free.1) > 5.0;
        if !*moved {
            return None;
        }
        let k = self.zoom;
        let s = self.kind.size();
        let mut near = self.others(ctx);
        // Ekranin kenar bosluklari da hizalanma cizgisidir.
        near.push(Rect::new(24.0, 64.0, ctx.screen.0 * k - 48.0, ctx.screen.1 * k - 64.0 - 84.0));
        let at = snap(Rect::new(to.0 * k, to.1 * k, s.0 * k, s.1 * k), &near);
        self.pos = (
            (at.0 / k).clamp(0.0, (ctx.screen.0 - s.0).max(0.0)),
            (at.1 / k).clamp(0.0, (ctx.screen.1 - s.1).max(0.0)),
        );
        None
    }
    fn moved(&mut self) -> bool {
        self.grab.is_some_and(|g| g.2)
    }
    fn cancel(&mut self, _: &Ctx) {
        if let Some((_, from, true)) = self.grab.take() {
            self.pos = from;
        }
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b == Button::Right {
            return Some(Action::WidgetMenu(self.kind));
        }
        if self.grab.take().is_some_and(|g| g.2) {
            let (s, k) = (self.kind.size(), self.zoom);
            let r = Rect::new(self.pos.0 * k, self.pos.1 * k, s.0 * k, s.1 * k);
            let at = settle(r, &self.others(ctx), (ctx.screen.0 * k, ctx.screen.1 * k));
            self.pos = (at.0 / k, at.1 / k);
            return Some(Action::PlaceWidget(self.kind, (self.pos.0 * self.zoom, self.pos.1 * self.zoom)));
        }
        if b != Button::Left {
            return None;
        }
        Some(match self.hit(ctx, p)? {
            Hit::Open if self.kind == Kind::System => Action::Panel(Panel::System),
            Hit::Open if self.kind == Kind::Lyrics => Action::ToggleLyrics,
            // Sehir secilmediyse once o sorulur.
            Hit::Open if self.kind == Kind::Weather && ctx.cfg.city.is_some() => Action::Panel(Panel::Weather),
            Hit::Open => Action::Panel(Panel::Calendar),
            Hit::Prev => Action::MediaPrev,
            Hit::Next => Action::MediaNext,
            Hit::Toggle if self.kind == Kind::Music => Action::MediaToggle,
            Hit::Toggle => Action::TimerToggle,
            Hit::Stop => Action::TimerStop,
            Hit::Start(m) => Action::StartTimer(Count::Count, m),
            Hit::Loop => Action::StartTimer(Count::Focus, ctx.cfg.focus),
            Hit::More => Action::SetWater((ctx.state.board.water + 1).min(GLASSES)),
            // Son dolu damlaya basmak onu bosaltir.
            Hit::Glass(n) => Action::SetWater(if n + 1 == ctx.state.board.water { n } else { n + 1 }),
        })
    }
    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        match self.kind {
            Kind::Focus if ctx.state.timer.is_some() => Some(Action::TimerAdd(steps)),
            Kind::Music => Some(Action::VolumeStep(steps)),
            _ => None,
        }
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        // Masaustunde buyuk ve seyrek duran parcalar: kenar kalin bir mercek gibi kirar, isigi belirgin yansitir.
        let g = ctx.glass();
        let g = Glass { lens: g.lens.max(0.9), bezel: g.bezel * 1.5 + 8.0, shine: g.shine.max(1.0), clear: (g.clear + 0.08).min(0.97), split: g.split.max(0.22), blur: g.blur * 0.7, ..g };
        if self.kind.bare() {
            if !ctx.state.board.locked {
                // Goze gorunmez ama tutulur; yerleri kilitliyken tiklama alttaki masaustune gecer.
                super::edge(c, r);
            }
            if self.mouse.is_some() && !ctx.state.board.locked {
                c.outline(r.inset(1.0), 33.0, 1.0, WHITE.a(0.28));
            }
            // Bu ikisi dogrudan duvar kagidina yazilir: cam yok, yazi hep beyaz.
            return self.body(ctx, c, r);
        }
        c.glass(r, 26.0, &ctx.back, &g);
        self.body(ctx, c, r);
    }
}

// ---- widget secme paneli ----

const W: f32 = 340.0;
const IN: f32 = 14.0;
const HEAD: f32 = 42.0;
const TILE: f32 = 56.0;
const H: f32 = HEAD + Kind::ALL.len().div_ceil(2) as f32 * (TILE + 10.0) + 44.0 + 10.0 + 24.0 + 44.0 + IN;

/// Hazir duzenler: (ad, widget'lar). Yerler ekranin boyuna gore hesaplanir.
pub const LAYOUTS: [(&str, &[Kind]); 3] = [
    ("Sade", &[Kind::Day, Kind::Lyrics]),
    ("Günlük", &[Kind::Day, Kind::Weather, Kind::Calendar, Kind::Music, Kind::Water]),
    ("Dolu", &[Kind::Day, Kind::Weather, Kind::System, Kind::Calendar, Kind::Clock, Kind::Music, Kind::Focus, Kind::Water]),
];

/// Hazir duzenin widget'lari, yerleriyle: ortada yazilar, solda ve sagda kutular.
pub fn layout(n: usize, screen: usize, area: (f32, f32)) -> Vec<Widget> {
    let Some((_, kinds)) = LAYOUTS.get(n) else { return Vec::new() };
    let boxes = kinds.iter().filter(|k| !k.bare()).count();
    let mut y = [64.0, 64.0];
    let mut seen = 0;
    let mut out = Vec::new();
    for k in kinds.iter() {
        let (w, h) = k.size();
        let pos = if k.bare() {
            free_spot(&Board::default(), *k, screen, area)
        } else {
            // Ilk yarisi sola, kalani saga; asagi sigmayan obur yana gecer.
            let mut side = (seen >= boxes.div_ceil(2)) as usize;
            if y[side] + h > area.1 - 84.0 {
                side = 1 - side;
            }
            seen += 1;
            let p = (if side == 0 { 24.0 } else { area.0 - 24.0 - w }, y[side]);
            y[side] += h + GAP;
            p
        };
        if pos.1 + h <= area.1 {
            out.push(Widget { kind: *k, pos, screen, size: 1 });
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    Kind(Kind),
    Lock,
    Layout(usize),
}

pub struct Gallery {
    mouse: Option<(f32, f32)>,
}

impl Gallery {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None }
    }
    fn panel() -> Rect {
        Rect::new(PAD, 6.0, W, H)
    }
    fn tile(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN - 10.0) / 2.0;
        Rect::new(r.x + IN + (n % 2) as f32 * (w + 10.0), r.y + HEAD + (n / 2) as f32 * (TILE + 10.0), w, TILE)
    }
    fn lock() -> Rect {
        let r = Self::panel();
        Rect::new(r.x + IN, r.y + HEAD + Kind::ALL.len().div_ceil(2) as f32 * (TILE + 10.0), W - 2.0 * IN, 44.0)
    }
    fn layout(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN - 16.0) / 3.0;
        Rect::new(r.x + IN + n as f32 * (w + 8.0), r.y + r.h - 44.0 - IN + 2.0, w, 42.0)
    }
    fn hit(p: (f32, f32)) -> Option<Pick> {
        (0..Kind::ALL.len()).find(|n| Self::tile(*n).has(p)).map(|n| Pick::Kind(Kind::ALL[n].0)).or_else(|| Self::lock().has(p).then_some(Pick::Lock)).or_else(|| (0..LAYOUTS.len()).find(|n| Self::layout(*n).has(p)).map(Pick::Layout))
    }
}

impl Surface for Gallery {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, H + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, H + 30.0)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let old = self.mouse.and_then(Self::hit);
        self.mouse = p;
        old != p.and_then(Self::hit)
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::Back)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&Self::hit(p))
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        (0..Kind::ALL.len()).map(Self::tile).chain([Self::lock()]).chain((0..LAYOUTS.len()).map(Self::layout)).map(Spot::button).collect()
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let at = Self::panel();
        if super::backs(ctx, at, at.y + 22.0, p, b) {
            return Some(Action::Back);
        }
        if b != Button::Left {
            return None;
        }
        Some(match Self::hit(p)? {
            Pick::Kind(k) => Action::ToggleWidget(k),
            Pick::Lock => Action::LockWidgets,
            Pick::Layout(n) => Action::Layout(n),
        })
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        let b = &ctx.state.board;
        let hot = self.mouse.and_then(Self::hit);
        let accent = ctx.cfg.accent;
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 22.0, self.mouse);
        c.label("Masaüstü widget'ları", r.x + IN + 4.0 + back, r.y + 22.0, 15.0, Weight::Bold, WHITE);
        for (n, (k, _, name, icon)) in Kind::ALL.into_iter().enumerate() {
            let q = Self::tile(n);
            let on = b.items.iter().any(|w| w.kind == k);
            c.fill(q, 16.0, WHITE.a(if hot == Some(Pick::Kind(k)) { 0.14 } else { 0.08 }));
            let m = (q.x + 25.0, q.cy());
            c.fill(Rect::new(m.0 - 15.0, m.1 - 15.0, 30.0, 30.0), 15.0, if on { accent } else { WHITE.a(0.12) });
            c.icon(icon, m, 16.0, if on { DARK } else { WHITE.a(0.9) });
            c.label_fit(name, q.x + 48.0, q.cy() - 8.0, 12.5, Weight::SemiBold, WHITE, q.w - 54.0);
            c.label(if on { "Masaüstünde" } else { "Kapalı" }, q.x + 48.0, q.cy() + 9.0, 11.0, Weight::Medium, WHITE.a(0.6));
        }
        let q = Self::lock();
        c.fill(q, 14.0, WHITE.a(if hot == Some(Pick::Lock) { 0.14 } else { 0.08 }));
        c.icon(if b.locked { Icon::Lock } else { Icon::Unlock }, (q.x + 24.0, q.cy()), 16.0, if b.locked { accent } else { WHITE.a(0.9) });
        c.label(if b.locked { "Yerleri kilitli" } else { "Yerlerini kilitle" }, q.x + 46.0, q.cy(), 13.0, Weight::SemiBold, WHITE);
        let l = c.text.line("sağ tık: boyut", 11.5 * c.s, Weight::Medium);
        c.draw(&l, q.x + q.w - 14.0 - l.width / c.s, q.cy(), WHITE.a(0.5));
        c.label("Hazır düzen", r.x + IN + 4.0, q.y + q.h + 20.0, 12.5, Weight::SemiBold, WHITE.a(0.7));
        for (n, (name, _)) in LAYOUTS.into_iter().enumerate() {
            let q = Self::layout(n);
            c.fill(q, 13.0, WHITE.a(if hot == Some(Pick::Layout(n)) { 0.17 } else { 0.1 }));
            center(c, name, q.cx(), q.cy(), 13.0, Weight::SemiBold, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        for (k, ..) in Kind::ALL {
            let pos = free_spot(&c.state.board, k, 0, c.screen);
            c.state.board.items.push(Widget { kind: k, pos, screen: 0, size: 1 });
        }
        c
    }

    #[test]
    fn yeni_widget_ustune_binmez() {
        let c = ctx();
        let v: Vec<Rect> = c.state.board.items.iter().map(rect).collect();
        for (n, a) in v.iter().enumerate() {
            assert!(a.x >= 0.0 && a.y + a.h <= 1000.0);
            assert!(v[n + 1..].iter().all(|b| !overlap(a, b)), "{n}");
        }
    }

    #[test]
    fn dosyaya_yazilip_okunur() {
        let mut b = ctx().state.board;
        (b.locked, b.water, b.day, b.items[2].size) = (true, 3, (2026, 12, 28), 2);
        assert_eq!(Board::parse(&b.render()), b);
        assert_eq!(Board::parse("sacma\nsaat x y"), Board::default());
    }

    #[test]
    fn surukle_yapis_birak() {
        let mut c = ctx();
        c.state.board.items.truncate(2);
        let w = c.state.board.items[1];
        let mut k = Card::new(&w);
        // Titreyen el tasimaz, tiklama sayilir.
        k.press(&c, (60.0, 60.0));
        k.drag(&c, (62.0, 61.0));
        assert!(!k.moved());
        assert_eq!(k.click(&c, (62.0, 61.0), Button::Left), Some(Action::Panel(Panel::Calendar)));
        let mut in_city = ctx();
        in_city.cfg.city = Some(crate::weather::City { name: "Van".into(), at: None });
        assert_eq!(k.click(&in_city, (62.0, 61.0), Button::Left), Some(Action::Panel(Panel::Weather)));
        // Saatin sag kenarina yaklasinca hizalanir.
        k.press(&c, (60.0, 60.0));
        let clock = rect(&c.state.board.items[0]);
        k.drag(&c, (60.0 + clock.w + GAP + 5.0, 60.0 + clock.y - w.pos.1 + 6.0));
        assert_eq!(k.click(&c, (60.0, 60.0), Button::Left), Some(Action::PlaceWidget(Kind::Weather, (clock.x + clock.w + GAP, clock.y))));
    }

    #[test]
    fn ustune_birakilan_yana_kayar() {
        let v = [Rect::new(100.0, 100.0, 260.0, 158.0), Rect::new(372.0, 100.0, 260.0, 158.0)];
        let r = Rect::new(130.0, 120.0, 260.0, 116.0);
        let p = settle(r, &v, (1920.0, 1080.0));
        let q = Rect::new(p.0, p.1, r.w, r.h);
        assert!(!v.iter().any(|o| overlap(&q, o)), "{p:?}");
        assert!((p.0 - r.x).hypot(p.1 - r.y) < 170.0);
        assert_eq!(settle(Rect::new(800.0, 500.0, 260.0, 116.0), &v, (1920.0, 1080.0)), (800.0, 500.0));
    }

    #[test]
    fn hazir_duzen_ekrana_sigar() {
        for area in [(1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1440.0)] {
            for n in 0..LAYOUTS.len() {
                let v: Vec<Rect> = layout(n, 0, area).iter().map(rect).collect();
                assert!(!v.is_empty() && v.iter().all(|r| r.x >= 0.0 && r.x + r.w <= area.0 && r.y + r.h <= area.1), "{n} {area:?}");
                for (i, a) in v.iter().enumerate() {
                    assert!(v[i + 1..].iter().all(|b| !overlap(a, b)), "{n} {area:?}");
                }
            }
        }
    }

    #[test]
    fn su_sayilir() {
        let mut c = ctx();
        let mut k = Card::new(&c.state.board.items[6]);
        let r = k.panel();
        let mut tap = |c: &Ctx, q: Rect| {
            k.press(c, (q.cx(), q.cy()));
            k.click(c, (q.cx(), q.cy()), Button::Left)
        };
        assert_eq!(tap(&c, more(r)), Some(Action::SetWater(1)));
        c.state.board.water = 3;
        assert_eq!(tap(&c, drop_at(r, 2)), Some(Action::SetWater(2)));
        assert_eq!(tap(&c, drop_at(r, 5)), Some(Action::SetWater(6)));
        assert!(date::DAYS.iter().chain(&date::DAYS_AZ).all(|n| upper(n).chars().all(|l| l == ' ' || !letter(l).1.is_empty())), "her harfin cizimi var");
        assert_eq!((speed(2048), speed(3 << 20)), ("2 KB/sn".into(), "3,0 MB/sn".into()));
    }

    /// `BUGU_RESIM`: 1200x700 BGRA duvar kagidi; ustune widget'lar ve kiyas icin dock cizilir, `.widget` yazar.
    #[test]
    #[ignore]
    fn widget_resmi() {
        use crate::gfx::{Backdrop, GlassCache};
        let file = std::env::var("BUGU_RESIM").unwrap();
        let (w, h) = (1200usize, 700usize);
        let mut px = std::fs::read(&file).unwrap();
        let map = tiny_skia::Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(w as u32, h as u32).unwrap()).unwrap();
        // Programdaki gibi yarim boyda
        let mut half = tiny_skia::Pixmap::new(600, 350).unwrap();
        for (n, o) in half.data_mut().chunks_exact_mut(4).enumerate() {
            o.copy_from_slice(&map.data()[(n / 600 * 2 * w + n % 600 * 2) * 4..][..4]);
        }
        let mut c = Ctx::empty((w as f32, h as f32));
        (c.cfg.clear, c.cfg.lens, c.cfg.decor, c.cfg.pal) = (0.85, 0.56, crate::ui::decor::Style::Off, false);
        c.back = Backdrop::new(half);
        (c.state.clock.hour, c.state.clock.minute, c.state.clock.day, c.state.clock.month, c.state.clock.year) = (19, 24, 29, 12, 2026);
        let now = std::time::Instant::now();
        (c.now, c.cfg.lyrics, c.cfg.verse) = (now, true, 1);
        c.state.media = Some(crate::state::Media { title: "Deneme".into(), artist: "Bugu".into(), art: None, playing: false, pos: 11.6, dur: 100.0, at: now, can_seek: false });
        let (mut end, mut words) = (0, Vec::new());
        let t = "Sabaha kadar söyler rüzgar";
        for (n, w) in t.split_inclusive(' ').enumerate() {
            end += w.len();
            words.push(crate::lyrics::Word { end, from: 10.0 + n as f64 * 0.8, to: 10.8 + n as f64 * 0.8 });
        }
        c.state.words = crate::state::Words::Lines(std::sync::Arc::new(vec![crate::lyrics::Line { at: 10.0, text: t.into(), words }]));
        let mut text = crate::text::Text::new(&[], |_| None);
        let mut all: Vec<Box<dyn Surface>> = vec![Box::new(crate::ui::dock::Dock::new(&c))];
        for (k, pos) in [(Kind::Clock, (40.0, 40.0)), (Kind::Calendar, (40.0, 200.0)), (Kind::Focus, (420.0, 60.0)), (Kind::Water, (420.0, 260.0)), (Kind::Day, (610.0, 60.0)), (Kind::Lyrics, (610.0, 330.0))] {
            all.push(Box::new(Card::new(&Widget { kind: k, pos, screen: 0, size: 1 })));
        }
        for s in &mut all {
            s.changed(&c);
            for _ in 0..200 {
                s.tick(&c, 0.02);
            }
            let b = s.bounds(&c);
            let (bw, bh) = (b.w.ceil() as usize, b.h.ceil() as usize);
            let mut buf = vec![0u8; bw * bh * 4];
            let mut cache = GlassCache::default();
            s.paint(&c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, 1.0, (b.x.round(), b.y.round()), &mut text, &mut cache).unwrap());
            for (n, q) in buf.chunks_exact(4).enumerate() {
                let (x, y) = (b.x as i32 + (n % bw) as i32, b.y as i32 + (n / bw) as i32);
                if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                    let i = (y as usize * w + x as usize) * 4;
                    (0..3).for_each(|j| px[i + j] = (q[j] as u32 + px[i + j] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                }
            }
        }
        std::fs::write(file + ".widget", px).unwrap();
    }
}
