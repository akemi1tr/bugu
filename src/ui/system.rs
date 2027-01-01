//! Gorev yoneticisi: islemci, RAM, ekran karti ve ag; altinda once acik uygulamalar, sonra arka plan
//! islemleri, isme gore. Sutun basliklarina basinca siralanir, yazinca arar. Grafik canli olani ya da son
//! 30 gune kadar gecmisi gosterir; gecmiste liste de o araligin toplamlarina doner.

use super::field::{hint, Field, Ink, Typed};
use super::launcher::fold;
use super::{center, corner, mark, panel_glass, squeeze, Button, Confirm, Key, Spot, Surface, PAD};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Card, Ctx, Hist, HistApp, Proc, Span, HISTORY};
use crate::text::Weight;
use std::collections::HashMap;

const W: f32 = 640.0;
const IN: f32 = 14.0;
const HEAD: f32 = 50.0;
const CARD: f32 = 72.0;
const PLOT: f32 = 150.0;
const TITLES: f32 = 25.0;
const ROW: f32 = 29.0;
pub const ROWS: usize = 9;
const FOOT: f32 = 46.0;
/// Listenin basladigi yer
const LIST: f32 = HEAD + CARD + 10.0 + PLOT + 8.0 + TITLES;
const H: f32 = LIST + ROWS as f32 * ROW + FOOT;
const RED: Rgba = Rgba(255, 92, 104, 1.0);

/// Bir olcum: kart, grafik ve sutun ayni rengi tasir.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Cpu,
    Mem,
    Gpu,
    Net,
}

const KINDS: [Kind; 4] = [Kind::Cpu, Kind::Mem, Kind::Gpu, Kind::Net];

impl Kind {
    fn name(self) -> &'static str {
        ["İşlemci", "RAM", "Ekran kartı", "Ağ"][self as usize]
    }
    fn icon(self) -> Icon {
        [Icon::Cpu, Icon::Memory, Icon::Monitor, Icon::Wifi][self as usize]
    }
    fn color(self) -> Rgba {
        [Rgba(64, 156, 255, 1.0), Rgba(48, 209, 190, 1.0), Rgba(255, 159, 28, 1.0), Rgba(62, 214, 104, 1.0)][self as usize]
    }
}

/// Siralama sutunu. Son sutun uygulamanin okudugu ve yazdigi veridir.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    Name,
    Cpu,
    Mem,
    Gpu,
    Io,
}

const COLUMNS: [(Sort, &str, f32); 5] = [(Sort::Name, "Ad", 0.0), (Sort::Cpu, "İşlemci", 78.0), (Sort::Mem, "RAM", 84.0), (Sort::Gpu, "Ekran k.", 78.0), (Sort::Io, "Veri", 92.0)];
/// Gecmisteki sutunlarin adlari; yerleri aynidir.
const PAST: [&str; 5] = ["Ad", "İşlemci", "Ort. RAM", "Açık", "Ağ"];

const SPANS: [(Span, &str); 5] = [(Span::Live, "Canlı"), (Span::Hour, "1 saat"), (Span::Day, "24 saat"), (Span::Week, "7 gün"), (Span::Month, "30 gün")];

/// Listenin bolumleri
const GROUPS: [&str; 3] = ["Uygulamalar", "Arka plan işlemleri", "Windows işlemleri"];

/// Bir uygulamanin bolumu; gorunen penceresi olan ustte durur.
fn group(p: &Proc) -> usize {
    if p.open { 0 } else if p.system { 2 } else { 1 }
}

/// Listedeki satir: bolum basligi (bolum, kac tane) ya da `shown` icindeki sira
#[derive(Clone, Copy, PartialEq, Debug)]
enum Line {
    Head(usize, usize),
    Row(usize),
}

pub struct System {
    kind: Kind,
    sort: Sort,
    query: Field,
    mouse: Option<(f32, f32)>,
    hot: Option<usize>,
    /// Secili uygulama
    pick: Option<String>,
    /// Kapatma icin onay bekleyen program.
    confirm: Confirm<String>,
    shown: Vec<Proc>,
    /// Gecmiste gosterilen uygulamalar
    past: Vec<HistApp>,
    lines: Vec<Line>,
    span: Span,
    /// Gecmis yeni istendi: secili kartin kaydi yoksa dolu olana gecilir.
    fresh: bool,
    /// En ustteki satir
    top: usize,
    /// Satirlarin listedeki yeri; sira degisince kayarak gecerler.
    slots: HashMap<String, Spring>,
    /// Yeni olcum gelince grafik bir adim sola kayar.
    slide: Spring,
    tick: u64,
    /// Kartlardaki sayilar yeni degerine akar.
    dials: [Spring; 4],
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Card(usize),
    Column(usize),
    /// `shown` icindeki sira
    Row(usize),
    Close,
    Reveal,
    Span(usize),
}

pub fn mem_text(b: u64) -> String {
    let mb = b as f64 / 1048576.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1024.0).replace('.', ",")
    } else {
        format!("{:.0} MB", mb)
    }
}

/// Saniyede aktarilan veri
fn rate(b: u64) -> String {
    match b {
        0..1024 => "0".into(),
        1024..1_024_000 => format!("{} KB/s", b >> 10),
        _ => format!("{:.1} MB/s", b as f64 / 1048576.0).replace('.', ","),
    }
}

fn percent(v: f32) -> String {
    if v < 0.05 { "0".into() } else { format!("%{v:.1}").replace('.', ",") }
}

fn since(s: u64) -> String {
    let (d, h, m) = (s / 86400, s / 3600 % 24, s / 60 % 60);
    match (d, h) {
        (0, 0) => format!("{m} dk"),
        (0, _) => format!("{h} sa {m} dk"),
        _ => format!("{d} gün {h} sa"),
    }
}

/// Islemcide gecen sure
fn spent(s: f32) -> String {
    match s as u64 {
        0..60 => format!("{:.0} sn", s.max(1.0)),
        60..3600 => format!("{} dk", s as u64 / 60),
        n => format!("{:.1} sa", n as f64 / 3600.0).replace('.', ","),
    }
}

/// Yerel saatle 1970'ten beri saniye -> araliga uygun yazi
fn clock(t: u64, s: Span) -> String {
    if matches!(s, Span::Hour | Span::Day | Span::Live) {
        return format!("{:02}:{:02}", t / 3600 % 24, t / 60 % 60);
    }
    // Gun sayisindan tarih (Howard Hinnant'in yontemi)
    let z = t as i64 / 86400 + 719_468;
    let e = z.rem_euclid(146_097);
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let d = e - (365 * y + y / 4 - y / 100);
    let m = (5 * d + 2) / 153;
    let (day, month) = (d - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    format!("{day} {}", crate::date::month(month as u8).chars().take(3).collect::<String>())
}

/// Binlik ayracli sayi
fn many(n: u32) -> String {
    if n < 1000 { n.to_string() } else { format!("{}.{:03}", n / 1000, n % 1000) }
}

impl System {
    pub fn new(ctx: &Ctx) -> Self {
        let mut s = Self {
            kind: Kind::Cpu,
            sort: Sort::Name,
            query: Field::new(40),
            mouse: None,
            hot: None,
            pick: None,
            confirm: Confirm::new(),
            shown: Vec::new(),
            past: Vec::new(),
            lines: Vec::new(),
            span: Span::Live,
            fresh: false,
            top: 0,
            slots: HashMap::new(),
            slide: Spring::new(0.0, 0.45, 0.0),
            tick: ctx.state.sys.tick,
            dials: [(); 4].map(|_| Spring::new(0.0, 0.5, 0.0)),
        };
        s.refresh(ctx);
        s
    }

    /// Istenen araligin gecmisi geldiyse
    fn hist<'a>(&self, ctx: &'a Ctx) -> Option<&'a Hist> {
        ctx.state.hist.as_deref().filter(|h| h.span == self.span && self.span != Span::Live)
    }

    fn refresh(&mut self, ctx: &Ctx) {
        let q = fold(self.query.text().trim());
        let fits = |name: &str, key: &str| q.is_empty() || fold(name).contains(&q) || key.contains(&q);
        if self.span != Span::Live {
            let empty = |h: &Hist, k: Kind| k != Kind::Net && h.loads.iter().all(|l| l[k as usize].is_none());
            if let Some(h) = self.hist(ctx) {
                let none = empty(h, self.kind);
                if std::mem::take(&mut self.fresh) && none {
                    (self.kind, self.sort) = (Kind::Net, Sort::Io);
                }
            }
            let live = |a: &HistApp| a.open || ctx.state.sys.rows.iter().any(|p| p.open && p.key == a.key);
            let mut v: Vec<HistApp> = self.hist(ctx).map_or(Vec::new(), |h| h.apps.iter().filter(|a| fits(&a.name, &a.key)).cloned().collect());
            match self.sort {
                Sort::Name => v.sort_by_cached_key(|a| fold(&a.name)),
                Sort::Cpu => v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
                Sort::Mem => v.sort_by(|a, b| b.mem.total_cmp(&a.mem)),
                Sort::Gpu => v.sort_by_key(|a| std::cmp::Reverse(a.minutes)),
                Sort::Io => v.sort_by_key(|a| std::cmp::Reverse(a.down + a.up)),
            }
            v.iter_mut().for_each(|a| a.open = live(a));
            v.sort_by_key(|a| !a.open);
            let n = v.iter().filter(|a| a.open).count();
            self.lines.clear();
            for (g, r) in [0..n, n..v.len()].into_iter().enumerate().filter(|x| !x.1.is_empty()) {
                self.lines.push(Line::Head(g, r.len()));
                self.lines.extend(r.map(Line::Row));
            }
            self.past = v;
        } else if self.hot.is_some() || self.confirm.what().is_some() {
            // Fare bir satirin ustundeyken siralama degismesin; yanlis programa basilmasin.
            for p in &mut self.shown {
                match ctx.state.sys.rows.iter().find(|r| r.key == p.key) {
                    Some(n) => *p = Proc { open: p.open, ..n.clone() },
                    None => (p.cpu, p.mem, p.gpu, p.io, p.count) = (0.0, 0, 0.0, 0, 0),
                }
            }
            if self.confirm.what().is_some_and(|k| !self.shown.iter().any(|p| &p.key == k && p.count > 0)) {
                self.confirm.clear();
            }
        } else {
            let mut v: Vec<Proc> = ctx.state.sys.rows.iter().filter(|p| fits(&p.name, &p.key)).cloned().collect();
            v.sort_by_cached_key(|p| fold(&p.name));
            // Esit olanlar isme gore kalir.
            match self.sort {
                Sort::Name => {}
                Sort::Cpu => v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
                Sort::Mem => v.sort_by_key(|p| std::cmp::Reverse(p.mem)),
                Sort::Gpu => v.sort_by(|a, b| b.gpu.total_cmp(&a.gpu)),
                Sort::Io => v.sort_by_key(|p| std::cmp::Reverse(p.io)),
            }
            v.sort_by_key(group);
            self.lines.clear();
            for g in 0..GROUPS.len() {
                let n = v.iter().filter(|p| group(p) == g).count();
                if n > 0 {
                    self.lines.push(Line::Head(g, n));
                    self.lines.extend(v.iter().enumerate().filter(|x| group(x.1) == g).map(|x| Line::Row(x.0)));
                }
            }
            self.shown = v;
        }
        self.top = self.top.min(self.lines.len().saturating_sub(ROWS));
        let ids: Vec<String> = self.lines.iter().map(|l| self.id(l)).collect();
        self.slots.retain(|k, _| ids.contains(k));
        for (n, id) in ids.into_iter().enumerate() {
            self.slots.entry(id).or_insert_with(|| Spring::new(n as f32, 0.34, 0.08)).to(n as f32);
        }
        let s = &ctx.state.sys;
        for (n, d) in self.dials.iter_mut().enumerate() {
            d.to(Self::share(s, KINDS[n]));
        }
        if s.tick != self.tick {
            self.tick = s.tick;
            self.slide.jump(1.0);
            self.slide.to(0.0);
        }
    }

    /// Satirin kimligi; sira degisince kendi yerine kayar.
    fn id(&self, l: &Line) -> String {
        match l {
            Line::Head(g, _) => format!("#{g}"),
            Line::Row(n) if self.span == Span::Live => self.shown[*n].key.clone(),
            Line::Row(n) => self.past[*n].key.clone(),
        }
    }

    /// Baska araliga gecer; gecmis hazirlanana kadar "Hazirlaniyor" yazar.
    fn go(&mut self, ctx: &Ctx, s: Span) -> Option<Action> {
        if s == self.span {
            return None;
        }
        // Gecmiste en cok kullanan basta, canlida isme gore durur.
        self.sort = if s == Span::Live { Sort::Name } else if self.kind == Kind::Net { Sort::Io } else { Sort::Cpu };
        (self.span, self.pick, self.hot, self.top, self.fresh) = (s, None, None, 0, true);
        self.confirm.clear();
        self.slots.clear();
        self.refresh(ctx);
        (s != Span::Live).then_some(Action::History(s))
    }

    /// Bu olcumun o anki yuzdesi; ag icin son bir dakikanin en yuksegine gore.
    fn share(s: &crate::state::Sys, k: Kind) -> f32 {
        match k {
            Kind::Cpu => s.cpu,
            Kind::Mem => if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 * 100.0 } else { 0.0 },
            Kind::Gpu => s.gpu.unwrap_or(0.0),
            Kind::Net => (s.down + s.up) as f32 / Self::peak(&s.net_hist) * 100.0,
        }
    }
    /// Ag grafiginin tepesi; bosta duran hat dev dalgalar gibi gorunmesin.
    fn peak(h: &[f32]) -> f32 {
        h.iter().cloned().fold(256.0 * 1024.0, f32::max) * 1.1
    }
    fn past(s: &crate::state::Sys, k: Kind) -> Vec<f32> {
        match k {
            Kind::Cpu => s.cpu_hist.clone(),
            Kind::Mem => s.mem_hist.clone(),
            Kind::Gpu => s.gpu_hist.clone(),
            Kind::Net => {
                let top = Self::peak(&s.net_hist);
                s.net_hist.iter().map(|v| v / top * 100.0).collect()
            }
        }
    }

    fn panel() -> Rect {
        Rect::new(PAD, 6.0, W, H)
    }
    fn search() -> Rect {
        let r = Self::panel();
        Rect::new(r.x + r.w - IN - 220.0, r.y + 11.0, 220.0, 30.0)
    }
    fn card(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN - 30.0) / 4.0;
        Rect::new(r.x + IN + n as f32 * (w + 10.0), r.y + HEAD, w, CARD)
    }
    fn plot() -> Rect {
        let r = Self::panel();
        Rect::new(r.x + IN, r.y + HEAD + CARD + 10.0, W - 2.0 * IN, PLOT)
    }
    /// Sutunun sag kenari ve eni
    fn column(n: usize) -> (f32, f32) {
        let r = Self::panel();
        let after: f32 = COLUMNS[n + 1..].iter().map(|c| c.2).sum();
        let w = if n == 0 { W - 2.0 * IN - COLUMNS[1..].iter().map(|c| c.2).sum::<f32>() - 8.0 } else { COLUMNS[n].2 };
        (r.x + W - IN - 8.0 - after, w)
    }
    fn title(n: usize) -> Rect {
        let (right, w) = Self::column(n);
        Rect::new(right - w, Self::panel().y + LIST - TITLES, w, TITLES)
    }
    fn span_at(n: usize) -> Rect {
        let q = Self::plot();
        Rect::new(q.x + 10.0 + n as f32 * 62.0, q.y + 9.0, 60.0, 23.0)
    }
    /// Grafigin cizildigi yer
    fn graph() -> Rect {
        let q = Self::plot();
        Rect::new(q.x + 14.0, q.y + 41.0, q.w - 200.0, q.h - 41.0 - 24.0)
    }
    /// Listenin `at`. sirasi; kayarken kesirli olabilir.
    fn row(at: f32) -> Rect {
        let r = Self::panel();
        Rect::new(r.x + IN - 4.0, r.y + LIST + at * ROW, W - 2.0 * IN + 8.0, ROW)
    }
    /// Gorunen uygulama satirlari: (`shown` ya da `past` icindeki sira, yeri)
    fn rows(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        (self.top..self.lines.len().min(self.top + ROWS)).filter_map(move |n| match self.lines[n] {
            Line::Row(i) => Some((i, Self::row((n - self.top) as f32))),
            _ => None,
        })
    }
    fn picked(&self) -> Option<&Proc> {
        self.shown.iter().find(|p| self.span == Span::Live && Some(&p.key) == self.pick.as_ref() && p.count > 0)
    }
    fn close_at(&self) -> Rect {
        let r = Self::panel();
        let sure = self.pick.as_ref().is_some_and(|k| self.confirm.waits(k));
        let w = if sure { 118.0 } else { 78.0 };
        Rect::new(r.x + W - IN - w, r.y + H - FOOT + 8.0, w, 30.0)
    }
    fn reveal_at(&self) -> Rect {
        let q = self.close_at();
        Rect::new(q.x - 118.0, q.y, 110.0, q.h)
    }
    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        if let Some(n) = (0..4).find(|n| Self::card(*n).has(p)) {
            return Some(Hit::Card(n));
        }
        if let Some(n) = (0..COLUMNS.len()).find(|n| Self::title(*n).has(p)) {
            return Some(Hit::Column(n));
        }
        if let Some(n) = (0..SPANS.len()).find(|n| Self::span_at(*n).has(p)) {
            return Some(Hit::Span(n));
        }
        if let Some(a) = self.picked() {
            if !a.system && self.close_at().has(p) {
                return Some(Hit::Close);
            }
            if a.path.is_some() && self.reveal_at().has(p) {
                return Some(Hit::Reveal);
            }
        }
        self.rows().find(|x| x.1.has(p)).map(|x| Hit::Row(x.0))
    }

    fn end(&mut self) -> Option<Action> {
        let key = self.picked().filter(|p| !p.system)?.key.clone();
        self.confirm.ask(key.clone()).then_some(Action::EndApp(key))
    }
    fn order(&mut self, ctx: &Ctx, s: Sort) {
        self.sort = s;
        (self.hot, self.top) = (None, 0);
        self.confirm.clear();
        self.refresh(ctx);
    }
    /// Klavyeyle secim; secili satir gorunur kalir.
    fn walk(&mut self, by: isize) {
        let rows: Vec<usize> = (0..self.lines.len()).filter(|n| matches!(self.lines[*n], Line::Row(_))).collect();
        if rows.is_empty() {
            return;
        }
        let now = rows.iter().position(|n| Some(self.id(&self.lines[*n])) == self.pick);
        let i = rows[now.map_or(0, |i| (i as isize + by).clamp(0, rows.len() as isize - 1) as usize)];
        self.pick = Some(self.id(&self.lines[i]));
        self.top = self.top.min(i).max((i + 1).saturating_sub(ROWS));
        self.confirm.clear();
    }
}

impl Surface for System {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, 6.0 + H + 24.0)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let dt = dt * ctx.cfg.speed;
        let mut m = self.slide.step(dt);
        self.dials.iter_mut().for_each(|d| m |= d.step(dt));
        self.slots.values_mut().for_each(|s| m |= s.step(dt));
        m
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        self.hot = p.and_then(|p| self.rows().find(|x| x.1.has(p)).map(|x| x.0));
        if p.is_none() {
            self.confirm.clear();
        }
        true
    }
    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        self.top = self.top.saturating_add_signed(-steps as isize).min(self.lines.len().saturating_sub(ROWS));
        self.hover(ctx, self.mouse);
        None
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, self.bounds(ctx).h)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        // Satirlar kendiliginden yer degistirebilir; ayni yerdeki baska program sayilmaz.
        match self.hit(p) {
            Some(Hit::Row(n)) => mark(&self.id(&Line::Row(n))),
            h => mark(&(h, &self.pick)),
        }
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        (0..4).map(|n| Spot::button(Self::card(n))).chain(self.rows().map(|x| Spot::button(x.1))).collect()
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        match k {
            Key::Esc if !self.query.is_empty() => {
                self.query.clear();
                self.refresh(ctx);
            }
            Key::Esc => return Some(Action::ClosePanel),
            Key::Down => self.walk(1),
            Key::Up => self.walk(-1),
            Key::Edit(super::Edit::Delete) if self.query.is_empty() => return self.end(),
            k => match self.query.key(k) {
                Some(Typed::Copy(t, _)) => return Some(Action::Clip(t)),
                Some(Typed::Changed) => {
                    (self.hot, self.top) = (None, 0);
                    self.confirm.clear();
                    self.refresh(ctx);
                }
                _ => {}
            },
        }
        None
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b != Button::Left {
            return None;
        }
        match self.hit(p) {
            Some(Hit::Close) => return self.end(),
            Some(Hit::Reveal) => return self.picked().and_then(|p| p.path.clone()).map(Action::Reveal),
            // Kart yalnizca grafigi degistirir; liste sirasi basliklardan secilir.
            Some(Hit::Card(n)) => self.kind = KINDS[n],
            Some(Hit::Span(n)) => return self.go(ctx, SPANS[n].0),
            Some(Hit::Column(n)) => self.order(ctx, COLUMNS[n].0),
            Some(Hit::Row(n)) => {
                self.confirm.clear();
                let k = self.id(&Line::Row(n));
                self.pick = (self.pick.as_ref() != Some(&k)).then_some(k);
            }
            None => self.confirm.clear(),
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        c.glass(r, 24.0, &ctx.back, &panel_glass(ctx));
        self.paint_head(ctx, c, r);
        for (n, k) in KINDS.into_iter().enumerate() {
            self.paint_card(ctx, c, Self::card(n), k, n);
        }
        self.paint_plot(ctx, c, Self::plot());
        self.paint_list(ctx, c, r);
        self.paint_foot(ctx, c, r);
    }
}

impl System {
    fn paint_head(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let (y, s) = (r.y + HEAD / 2.0 + 1.0, &ctx.state.sys);
        c.icon(Icon::Gauge, (r.x + IN + 12.0, y), 19.0, ctx.cfg.accent);
        let w = c.label("Görev yöneticisi", r.x + IN + 29.0, y, 15.5, Weight::Bold, WHITE);
        if s.procs > 0 {
            let t = format!("{} işlem  ·  {} açık", many(s.procs), since(s.uptime));
            c.label(&t, r.x + IN + 41.0 + w, y + 0.5, 11.5, Weight::Medium, WHITE.a(0.55));
        }
        let q = Self::search();
        c.fill(q, 10.0, WHITE.a(0.09));
        c.icon(Icon::Search, (q.x + 16.0, q.cy()), 13.0, WHITE.a(0.6));
        let k = Ink { size: 13.0, weight: Weight::SemiBold, col: WHITE, accent: ctx.cfg.accent, focus: true };
        if self.query.is_empty() {
            hint(c, &k, "Uygulama ara…", q.x + 28.0, q.cy(), q.w - 38.0);
        } else {
            self.query.paint(c, &k, q.x + 29.0, q.cy(), q.w - 42.0);
        }
    }

    fn paint_card(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, k: Kind, n: usize) {
        let (s, col) = (&ctx.state.sys, k.color());
        let (on, over) = (self.kind == k, self.mouse.is_some_and(|p| q.has(p)));
        if on {
            c.fill_gradient(q, 15.0, col.a(0.34), col.a(0.14));
            c.outline(q.inset(0.7), 14.4, 1.4, col.a(0.85));
        } else {
            c.fill(q, 15.0, WHITE.a(if over { 0.12 } else { 0.07 }));
        }
        let ring = (q.x + 27.0, q.cy());
        c.ring(ring, 17.0, 4.4, (self.dials[n].x / 100.0).clamp(0.0, 1.0), WHITE.a(0.13), col);
        c.icon(k.icon(), ring, 14.0, WHITE.a(0.94));
        let x = q.x + 53.0;
        c.label(k.name(), x, q.y + 19.0, 11.5, Weight::SemiBold, WHITE.a(0.72));
        let (big, sub) = match k {
            Kind::Cpu => (format!("%{:.0}", self.dials[n].x), format!("{} çekirdek", s.cores.len())),
            Kind::Mem => (format!("%{:.0}", self.dials[n].x), format!("{} / {:.0}", mem_text(s.mem_used).replace(" GB", ""), s.mem_total as f64 / 1073741824.0)),
            Kind::Gpu => match s.gpu {
                Some(_) => (format!("%{:.0}", self.dials[n].x), s.cards.first().map_or(String::new(), |c| c.name.clone())),
                None => ("–".into(), if s.tick < 3 { "Ölçülüyor".into() } else { "Okunamadı".into() }),
            },
            Kind::Net => (rate(s.down + s.up), format!("↓ {}", rate(s.down))),
        };
        let room = q.x + q.w - 8.0 - x;
        c.label_fit(&big, x, q.y + 38.0, if k == Kind::Net { 14.5 } else { 19.0 }, Weight::Bold, WHITE, room);
        c.label_fit(&sub, x, q.y + 57.0, 10.5, Weight::Medium, WHITE.a(0.58), room);
    }

    fn paint_plot(&self, ctx: &Ctx, c: &mut Canvas, q: Rect) {
        let (s, k) = (&ctx.state.sys, self.kind);
        let col = k.color();
        c.fill(q, 15.0, crate::gfx::BLACK.a(0.16));
        c.fill(Rect::new(q.x + 8.0, q.y + 7.0, SPANS.len() as f32 * 62.0 + 2.0, 27.0), 9.0, WHITE.a(0.07));
        for (n, (sp, name)) in SPANS.into_iter().enumerate() {
            let b = Self::span_at(n);
            let on = self.span == sp;
            if on {
                c.fill(b, 7.5, col.a(0.75));
            } else if self.mouse.is_some_and(|p| b.has(p)) {
                c.fill(b, 7.5, WHITE.a(0.10));
            }
            center(c, name, b.cx(), b.cy(), 11.5, if on { Weight::Bold } else { Weight::SemiBold }, WHITE.a(if on { 1.0 } else { 0.7 }));
        }
        let g = Self::graph();
        for i in 0..=4 {
            c.fill(Rect::new(g.x, g.y + g.h * i as f32 / 4.0, g.w, 1.0), 0.0, WHITE.a(if i == 4 { 0.16 } else { 0.07 }));
        }
        let d = Rect::new(g.x + g.w + 20.0, q.y + 13.0, q.x + q.w - 14.0 - g.x - g.w - 20.0, q.h - 26.0);
        if self.span != Span::Live {
            return self.paint_past(ctx, c, g, d);
        }
        let v = Self::past(s, k);
        let step = g.w / (HISTORY - 1) as f32;
        let at: Vec<Option<(f32, f32)>> = (0..v.len()).map(|i| Some((g.x + g.w - (v.len() - 1 - i) as f32 * step + self.slide.x * step, v[i]))).collect();
        if v.len() > 1 {
            Self::curve(c, g, &at, col, true);
        } else {
            center(c, "Ölçülüyor…", g.cx(), g.cy(), 12.5, Weight::Medium, WHITE.a(0.5));
        }
        c.label("60 sn önce", g.x, g.y + g.h + 12.0, 10.0, Weight::Medium, WHITE.a(0.42));
        let l = c.text.line("şimdi", 10.0 * c.s, Weight::Medium);
        c.draw(&l, g.x + g.w - l.width / c.s, g.y + g.h + 12.0, WHITE.a(0.42));
        match k {
            Kind::Cpu => Self::paint_cores(c, d, &s.cores, col),
            Kind::Gpu => Self::paint_cards(c, d, &s.cards, col),
            Kind::Mem => Self::facts(c, d, &[("Kullanılan", mem_text(s.mem_used)), ("Boş", mem_text(s.mem_total.saturating_sub(s.mem_used))), ("Toplam", mem_text(s.mem_total)), ("Buğu", mem_text(s.own_mem))]),
            Kind::Net => Self::facts(c, d, &[("İnen", rate(s.down)), ("Çıkan", rate(s.up)), ("En yüksek", rate((Self::peak(&s.net_hist) / 1.1) as u64)), ("Disk", rate(s.disk))]),
        }
    }

    /// Sagdaki ad ve deger satirlari
    fn facts(c: &mut Canvas, d: Rect, rows: &[(&str, String)]) {
        for (n, (name, v)) in rows.iter().enumerate() {
            let y = d.y + 10.0 + n as f32 * (d.h - 20.0) / (rows.len().max(2) - 1) as f32;
            c.label(name, d.x, y, 11.5, Weight::Medium, WHITE.a(0.6));
            let l = c.text.line_tabular(v, 12.5 * c.s, Weight::Bold);
            c.draw(&l, d.x + d.w - l.width / c.s, y, WHITE);
        }
    }

    /// Her ekran karti kendi adi, yuku ve bellegiyle; asil kart ustte.
    fn paint_cards(c: &mut Canvas, d: Rect, v: &[Card], col: Rgba) {
        if v.is_empty() {
            return Self::facts(c, d, &[("Ekran kartı", "–".into())]);
        }
        for (n, k) in v.iter().take(2).enumerate() {
            let y = d.y + n as f32 * 62.0;
            let ink = WHITE.a(if n == 0 { 1.0 } else { 0.7 });
            let l = c.text.line_tabular(&format!("%{:.0}", k.load), 12.5 * c.s, Weight::Bold);
            c.draw(&l, d.x + d.w - l.width / c.s, y + 8.0, ink);
            c.label_fit(&k.name, d.x, y + 8.0, 12.0, Weight::Bold, ink, d.w - l.width / c.s - 8.0);
            let bar = Rect::new(d.x, y + 21.0, d.w, 5.0);
            c.fill(bar, 2.5, WHITE.a(0.13));
            let f = if k.total > 0 { k.used as f32 / k.total as f32 } else { 0.0 }.clamp(0.0, 1.0);
            c.fill(Rect { w: (bar.w * f).max(5.0), ..bar }, 2.5, col.a(if n == 0 { 1.0 } else { 0.6 }));
            let t = format!("{} / {}", mem_text(k.used), mem_text(k.total));
            c.label(&t, d.x, y + 38.0, 11.0, Weight::Medium, WHITE.a(0.58));
        }
    }

    /// Noktalardan gecen yumusak egri ve altindaki dolgu. Kayit olmayan yerde egri kopar.
    fn curve(c: &mut Canvas, g: Rect, v: &[Option<(f32, f32)>], col: Rgba, live: bool) {
        for part in v.split(|p| p.is_none()) {
            let p: Vec<(f32, f32)> = part.iter().flatten().map(|p| (p.0, g.y + g.h * (1.0 - (p.1 / 100.0).clamp(0.0, 1.0)))).collect();
            if p.len() == 1 {
                // Tek basina kalan dilim nokta olarak gorunur.
                c.fill(Rect::new(p[0].0 - 2.0, p[0].1 - 2.0, 4.0, 4.0), 2.0, col);
                continue;
            }
            if p.is_empty() {
                continue;
            }
            let mut line = Vec::with_capacity(p.len() * 4);
            for i in 0..p.len() - 1 {
                let (p0, p1, p2, p3) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(p.len() - 1)]);
                for j in 0..4 {
                    let t = j as f32 / 4.0;
                    let m = |a: f32, b: f32| (b - a) * 0.25;
                    let (h00, h10) = ((1.0 + 2.0 * t) * (1.0 - t).powi(2), t * (1.0 - t).powi(2));
                    let (h01, h11) = (t * t * (3.0 - 2.0 * t), t * t * (t - 1.0));
                    let y = h00 * p1.1 + h10 * m(p0.1, p2.1) + h01 * p2.1 + h11 * m(p1.1, p3.1);
                    line.push((p1.0 + (p2.0 - p1.0) * t, y.clamp(g.y, g.y + g.h)));
                }
            }
            line.push(p[p.len() - 1]);
            // Kayarken iki uctan tasan parca kesilir.
            line.retain(|p| p.0 >= g.x && p.0 <= g.x + g.w + 0.5);
            if let (Some(a), Some(b), true) = (line.first().copied(), line.last().copied(), line.len() > 1) {
                let mut fill = line.clone();
                fill.extend([(b.0, g.y + g.h), (a.0, g.y + g.h)]);
                c.area(&fill, col.a(0.46), col.a(0.03));
                c.line(&line, 2.0, col);
                if live {
                    c.glow(b, 11.0, col.a(0.7));
                    c.fill(Rect::new(b.0 - 3.2, b.1 - 3.2, 6.4, 6.4), 3.2, WHITE);
                }
            }
        }
    }

    /// Secili araligin gecmisi: ag cubuklarla, digerleri egriyle. Fare gelince o anin degeri okunur.
    fn paint_past(&self, ctx: &Ctx, c: &mut Canvas, g: Rect, d: Rect) {
        let (k, col) = (self.kind, self.kind.color());
        let Some(h) = self.hist(ctx) else {
            return center(c, "Hazırlanıyor…", g.cx(), g.cy(), 12.5, Weight::Medium, WHITE.a(0.55));
        };
        let n = h.net.len().max(1);
        let step = g.w / n as f32;
        let over = self.mouse.filter(|p| g.inset(-4.0).has(*p)).map(|p| (((p.0 - g.x) / step) as usize).min(n - 1));
        let mid = |i: usize| g.x + (i as f32 + 0.5) * step;
        if let Some(i) = over {
            c.fill(Rect::new(mid(i) - 0.5, g.y, 1.0, g.h), 0.0, WHITE.a(0.35));
        }
        let (tip, facts): (Option<String>, Vec<(&str, String)>) = if k == Kind::Net {
            let top = h.net.iter().map(|v| v.0 + v.1).max().unwrap_or(0).max(1) as f32;
            let w = (step * 0.72).max(1.5);
            for (i, (down, up)) in h.net.iter().enumerate() {
                let (a, b) = (*down as f32 / top * g.h, *up as f32 / top * g.h);
                if a + b < 0.4 {
                    continue;
                }
                let lit = if over.is_none_or(|o| o == i) { 1.0 } else { 0.55 };
                // Altta inen, ustunde cikan
                let q = Rect::new(mid(i) - w / 2.0, g.y + g.h - a - b, w, a + b);
                c.fill(q, (w * 0.3).min(4.0), crate::theme::mix(col, WHITE, 0.55).a(lit));
                c.fill(Rect { y: g.y + g.h - a, h: a.max(0.5), ..q }, (w * 0.3).min(4.0), col.a(lit));
            }
            let (down, up) = h.net.iter().fold((0, 0), |s, v| (s.0 + v.0, s.1 + v.1));
            let peak = h.net.iter().map(|v| v.0 + v.1).max().unwrap_or(0);
            let each = match self.span { Span::Hour => "En çok, dk", Span::Day => "En çok, 15 dk", Span::Week => "En çok, 2 sa", _ => "En çok, gün" };
            (over.map(|i| format!("↓ {}   ↑ {}", mem_text(h.net[i].0), mem_text(h.net[i].1))), vec![("İnen", mem_text(down)), ("Çıkan", mem_text(up)), ("Toplam", mem_text(down + up)), (each, mem_text(peak))])
        } else {
            let at = |i: usize| h.loads.get(i).and_then(|l| l[k as usize]);
            let v: Vec<_> = (0..n).map(|i| at(i).map(|y| (mid(i), y))).collect();
            Self::curve(c, g, &v, col, false);
            let known: Vec<f32> = v.iter().flatten().map(|p| p.1).collect();
            if known.is_empty() {
                center(c, &format!("{} geçmişi yeni başladı", k.name()), g.cx(), g.cy() - 8.0, 12.5, Weight::SemiBold, WHITE.a(0.7));
                center(c, "Windows bunu saklamıyor; Buğu açıkken doldukça burada görünecek", g.cx(), g.cy() + 10.0, 11.0, Weight::Medium, WHITE.a(0.45));
            }
            if let Some((i, y)) = over.and_then(|i| Some((i, at(i)?))) {
                let p = (mid(i), g.y + g.h * (1.0 - y / 100.0));
                c.fill(Rect::new(p.0 - 3.5, p.1 - 3.5, 7.0, 7.0), 3.5, WHITE);
            }
            let mean = known.iter().sum::<f32>() / known.len().max(1) as f32;
            let show = |v: f32| if known.is_empty() { "–".to_string() } else { format!("%{v:.0}") };
            (over.map(|i| at(i).map_or("kayıt yok".into(), |y| format!("%{y:.0}"))), vec![("Ortalama", show(mean)), ("En yüksek", show(known.iter().cloned().fold(0.0, f32::max))), ("En düşük", show(known.iter().cloned().fold(100.0, f32::min))), ("Kayıt", format!("%{:.0}", known.len() as f32 / n as f32 * 100.0))])
        };
        Self::facts(c, d, &facts);
        if k != Kind::Net {
            // Windows bunlarin gecmisini saklamaz; 30 gun doluncaya kadar eksik gorunmesinin nedeni yazilsin.
            let t = h.since.map_or("Kayıt yeni başladı".into(), |t| format!("Kayıt {} günü başladı", clock(t, Span::Month)));
            let l = c.text.line(&t, 10.5 * c.s, Weight::SemiBold);
            let x = Self::span_at(SPANS.len() - 1);
            c.draw(&l, (g.x + g.w - l.width / c.s).max(x.x + x.w + 8.0), x.cy(), WHITE.a(0.55));
        }
        // Zaman ekseni: esit aralikli bes yazi
        for i in 0..5 {
            let t = h.from + (h.step as u64 * n as u64) * i / 4;
            let l = c.text.line(&if i == 4 { "şimdi".into() } else { clock(t, self.span) }, 10.0 * c.s, Weight::Medium);
            let x = g.x + g.w * i as f32 / 4.0 - [0.0, 0.5, 0.5, 0.5, 1.0][i as usize] * l.width / c.s;
            c.draw(&l, x, g.y + g.h + 12.0, WHITE.a(0.42));
        }
        if let (Some(i), Some(t)) = (over, tip) {
            let when = clock(h.from + h.step as u64 * i as u64, if self.span == Span::Week { Span::Hour } else { self.span });
            let day = if self.span == Span::Week { format!("{} ", clock(h.from + h.step as u64 * i as u64, Span::Month)) } else { String::new() };
            let l = c.text.line(&format!("{day}{when}   {t}"), 11.5 * c.s, Weight::Bold);
            let w = l.width / c.s + 18.0;
            let q = Rect::new((mid(i) - w / 2.0).clamp(g.x, (g.x + g.w - w).max(g.x)), g.y - 5.0, w, 22.0);
            c.fill(q, 7.0, Rgba(18, 20, 28, 0.92));
            c.on_dark(|c| c.draw(&l, q.x + 9.0, q.cy(), WHITE));
        }
    }

    /// Her cekirdek icin dikey bir cubuk; cok cekirdekte iki sira.
    fn paint_cores(c: &mut Canvas, q: Rect, v: &[f32], col: Rgba) {
        if v.is_empty() {
            return;
        }
        c.label("Çekirdekler", q.x, q.y + 6.0, 11.0, Weight::SemiBold, WHITE.a(0.6));
        let rows = if v.len() > 12 { 2 } else { 1 };
        let per = v.len().div_ceil(rows);
        let top = q.y + 18.0;
        let high = (q.h - 18.0 - (rows - 1) as f32 * 7.0) / rows as f32;
        let step = q.w / per as f32;
        let w = (step * 0.62).clamp(3.0, 13.0);
        for (n, p) in v.iter().enumerate() {
            let b = Rect::new(q.x + (n % per) as f32 * step, top + (n / per) as f32 * (high + 7.0), w, high);
            c.fill(b, w * 0.4, WHITE.a(0.09));
            let h = (high * p / 100.0).max(w * 0.5);
            c.fill_gradient(Rect::new(b.x, b.y + high - h, w, h), w * 0.4, crate::theme::mix(col, WHITE, 0.35), col);
        }
    }

    fn paint_list(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let live = self.span == Span::Live;
        for (n, (s, name, _)) in COLUMNS.into_iter().enumerate() {
            let name = if live { name } else { PAST[n] };
            let q = Self::title(n);
            let on = self.sort == s;
            let over = self.mouse.is_some_and(|p| q.has(p));
            let ink = WHITE.a(if on { 1.0 } else if over { 0.85 } else { 0.55 });
            if n == 0 {
                let w = c.label(name, r.x + IN + 8.0, q.cy(), 11.5, Weight::SemiBold, ink);
                if on {
                    c.icon(Icon::Caret, (r.x + IN + 18.0 + w, q.cy() + 0.5), 8.5, ctx.cfg.accent);
                }
            } else {
                let l = c.text.line(name, 11.5 * c.s, Weight::SemiBold);
                let x = q.x + q.w - 8.0 - l.width / c.s;
                c.draw(&l, x, q.cy(), ink);
                if on {
                    c.icon(Icon::Caret, (x - 9.0, q.cy() + 0.5), 8.5, ctx.cfg.accent);
                }
            }
        }
        c.fill(Rect::new(r.x + IN, r.y + LIST - 1.0, r.w - 2.0 * IN, 1.0), 0.0, WHITE.a(0.10));
        let most = |f: fn(&Proc) -> f32| self.shown.iter().map(f).fold(0.0, f32::max);
        let (io, mem) = (most(|p| p.io as f32).max(4.0e6), most(|p| p.mem as f32).max(1.0e9));
        let far = |f: fn(&HistApp) -> f32| self.past.iter().map(f).fold(1.0, f32::max);
        let old = (far(|a| a.cpu), far(|a| a.mem), far(|a| a.minutes as f32), far(|a| (a.down + a.up) as f32));
        for (n, l) in self.lines.iter().enumerate() {
            // Yeni yerine kayan satir listenin disina cikinca soner.
            let at = self.slots.get(&self.id(l)).map_or(n as f32, |s| s.x) - self.top as f32;
            let show = (at + 1.0).min(ROWS as f32 - at).clamp(0.0, 1.0);
            if show < 0.01 {
                continue;
            }
            let q = Self::row(at);
            c.with_alpha(show, |c| match *l {
                Line::Head(g, n) => {
                    c.fill(Rect::new(q.x + 4.0, q.y + 2.0, q.w - 8.0, q.h - 4.0), 8.0, ctx.cfg.accent.a(0.16));
                    let w = c.label(GROUPS[g], q.x + 12.0, q.cy() + 0.5, 13.0, Weight::Bold, WHITE);
                    c.label(&many(n as u32), q.x + 19.0 + w, q.cy() + 1.5, 11.5, Weight::SemiBold, WHITE.a(0.45));
                }
                Line::Row(i) if live => self.paint_row(ctx, c, q, i, &self.shown[i], io, mem),
                Line::Row(i) => self.paint_old(ctx, c, q, i, &self.past[i], old),
            });
        }
        if self.lines.is_empty() {
            let t = match (live, self.query.is_empty(), self.hist(ctx).is_some()) {
                (true, true, _) => "Ölçülüyor…",
                (true, ..) => "Böyle bir uygulama çalışmıyor",
                (_, _, false) => "Hazırlanıyor…",
                _ => "Bu aralıkta böyle bir uygulama yok",
            };
            center(c, t, r.cx(), r.y + LIST + 40.0, 13.0, Weight::Medium, WHITE.a(0.6));
        }
        if self.lines.len() > ROWS {
            let (all, h) = (self.lines.len() as f32, ROWS as f32 * ROW);
            let bar = (h * ROWS as f32 / all).max(28.0);
            c.fill(Rect::new(r.x + r.w - 6.0, r.y + LIST + (h - bar) * self.top as f32 / (all - ROWS as f32), 3.0, bar), 1.5, WHITE.a(0.24));
        }
    }

    /// Gecmisteki bir uygulama: `most` her sutunun en buyugu
    fn paint_old(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, n: usize, a: &HistApp, most: (f32, f32, f32, f32)) {
        let b = Rect { h: q.h - 2.0, ..q };
        if self.pick.as_ref() == Some(&a.key) {
            c.fill(b, 9.0, ctx.cfg.accent.a(0.30));
        } else if self.hot == Some(n) {
            c.fill(b, 9.0, WHITE.a(0.09));
        }
        let cy = b.cy();
        let i = Rect::new(q.x + 11.0, cy - 9.0, 18.0, 18.0);
        match &a.icon {
            Some(m) => c.picture(m, i),
            None => c.icon(Icon::App, (i.cx(), i.cy()), 15.0, WHITE.a(0.5)),
        }
        c.own(|c| c.label_fit(&a.name, q.x + 39.0, cy, 13.0, Weight::SemiBold, WHITE.a(0.95), Self::title(0).w - 50.0));
        let net = a.down + a.up;
        let none = || "–".to_string();
        let cells = [
            (if a.cpu > 0.0 { spent(a.cpu) } else { none() }, a.cpu / most.0, KINDS[0]),
            (if a.mem > 0.0 { mem_text((a.mem as f64 * 1048576.0) as u64) } else { none() }, a.mem / most.1, KINDS[1]),
            (if a.minutes > 0 { since(a.minutes as u64 * 60) } else { none() }, a.minutes as f32 / most.2 * 0.6, KINDS[2]),
            (if net > 0 { mem_text(net) } else { none() }, net as f32 / most.3, KINDS[3]),
        ];
        Self::cells(c, b, cells);
    }

    /// Sayi hucreleri: ne kadar cok kullaniyorsa o kadar renkli.
    fn cells(c: &mut Canvas, b: Rect, cells: [(String, f32, Kind); 4]) {
        for (n, (t, heat, k)) in cells.into_iter().enumerate() {
            let (right, w) = Self::column(n + 1);
            let a = heat.max(0.0).sqrt().min(1.0) * 0.42;
            if a > 0.03 {
                c.fill(Rect::new(right - w + 5.0, b.y + 2.0, w - 7.0, b.h - 4.0), 6.5, k.color().a(a));
            }
            let l = c.text.line_tabular(&t, 12.0 * c.s, Weight::SemiBold);
            c.draw(&l, right - 8.0 - l.width / c.s, b.cy(), WHITE.a(if matches!(t.as_str(), "0" | "–") { 0.32 } else { 0.95 }));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_row(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, n: usize, p: &Proc, io: f32, mem: f32) {
        let (on, gone) = (self.pick.as_ref() == Some(&p.key), p.count == 0);
        let b = Rect { h: q.h - 2.0, ..q };
        if on {
            c.fill(b, 10.0, ctx.cfg.accent.a(0.30));
        } else if self.hot == Some(n) {
            c.fill(b, 10.0, WHITE.a(0.09));
        }
        let cy = b.cy();
        let i = Rect::new(q.x + 11.0, cy - 9.0, 18.0, 18.0);
        match &p.icon {
            Some(m) => c.picture(m, i),
            None => c.icon(Icon::App, (i.cx(), i.cy()), 16.0, WHITE.a(0.5)),
        }
        let ink = WHITE.a(if gone { 0.4 } else { 0.95 });
        let room = Self::title(0).w - 74.0;
        let w = c.own(|c| c.label_fit(&p.name, q.x + 39.0, cy, 13.0, Weight::SemiBold, ink, room));
        if p.count > 1 {
            c.label(&many(p.count), q.x + 45.0 + w, cy + 0.5, 10.5, Weight::SemiBold, WHITE.a(0.4));
        }
        if gone {
            let (right, _) = Self::column(1);
            let l = c.text.line("kapandı", 12.0 * c.s, Weight::Medium);
            return c.draw(&l, right - 8.0 - l.width / c.s, cy, ink);
        }
        Self::cells(c, b, [
            (percent(p.cpu), p.cpu / 30.0, KINDS[0]),
            (mem_text(p.mem), p.mem as f32 / mem * 0.8, KINDS[1]),
            (percent(p.gpu), p.gpu / 60.0, KINDS[2]),
            (rate(p.io), p.io as f32 / io * 0.64, KINDS[3]),
        ]);
    }

    fn paint_foot(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let s = &ctx.state.sys;
        let y = r.y + H - FOOT / 2.0;
        let over = |q: Rect| self.mouse.is_some_and(|m| q.has(m));
        if self.span != Span::Live {
            let a = self.past.iter().find(|a| Some(&a.key) == self.pick.as_ref());
            let t = match (a, self.hist(ctx).and_then(|h| h.since)) {
                (Some(a), _) => format!("{}:  inen {}, çıkan {}, işlemcide {}", a.name, mem_text(a.down), mem_text(a.up), spent(a.cpu)),
                (_, Some(t)) => format!("İşlemci, RAM ve ekran kartı {} tarihinden beri kaydediliyor; ağ Windows'un kaydından gelir", clock(t, Span::Month)),
                _ => "Ağ Windows'un kaydından gelir; diğerlerini Buğu yazmaya yeni başladı".into(),
            };
            c.label_fit(&t, r.x + IN + 6.0, y, 11.5, Weight::Medium, WHITE.a(0.62), r.w - 2.0 * IN - 12.0);
            return;
        }
        let Some(p) = self.picked() else {
            let own = format!("Buğu {}, {} işlemci", mem_text(s.own_mem), percent(s.own_cpu));
            let w = c.label(&own, r.x + IN + 6.0, y, 11.5, Weight::SemiBold, ctx.cfg.accent);
            c.label("Seçmek için bir satıra tıkla", r.x + IN + 20.0 + w, y, 11.5, Weight::Medium, WHITE.a(0.45));
            return;
        };
        let q = self.close_at();
        if p.system {
            let t = "Windows'un parçası, kapatılamaz";
            let l = c.text.line(t, 11.5 * c.s, Weight::Medium);
            c.draw(&l, r.x + W - IN - 6.0 - l.width / c.s, y, WHITE.a(0.55));
        } else {
            let sure = self.confirm.waits(&p.key);
            c.fill(q, 10.0, RED.a(match (sure, over(q)) { (true, true) => 1.0, (true, _) => 0.85, (_, true) => 0.7, _ => 0.45 }));
            center(c, if !sure { "Kapat" } else if p.asked { "Zorla kapat" } else { "Emin misin?" }, q.cx(), q.cy(), 12.5, Weight::Bold, WHITE);
            if p.path.is_some() {
                let q = self.reveal_at();
                c.fill(q, 10.0, WHITE.a(if over(q) { 0.2 } else { 0.11 }));
                center(c, "Dosyanın yeri", q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE.a(0.95));
            }
        }
        let room = if p.system { 220.0 } else { self.reveal_at().x - r.x - IN - 22.0 };
        c.label_fit(&p.name, r.x + IN + 6.0, y - 7.0, 13.0, Weight::Bold, WHITE, room);
        c.label_fit(&format!("{}  ·  {} işlem", p.key, many(p.count)), r.x + IN + 6.0, y + 9.0, 10.5, Weight::Medium, WHITE.a(0.55), room);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let p = |k: &str, cpu: f32, mem: u64, system: bool| Proc { open: matches!(k, "Discord" | "Brave"), key: format!("{k}.exe"), name: k.into(), cpu, mem: mem << 20, count: 1, system, path: Some("C:\\x".into()), ..Default::default() };
        c.state.sys.rows = vec![p("Discord", 2.0, 600, false), p("Brave", 9.0, 3000, false), p("Explorer", 1.0, 200, true), p("Çizim", 0.0, 50, false)];
        c.state.sys.rows.extend((0..20).map(|n| p(&format!("arka{n}"), 0.0, 1, false)));
        c
    }

    #[test]
    fn gruplar_arar_kapatir() {
        let mut c = ctx();
        let mut s = System::new(&c);
        let names = |s: &System, n: usize| s.shown.iter().take(n).map(|p| p.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&s, 4), ["Brave", "Discord", "arka0", "arka1"], "acik uygulamalar ustte, icinde isme gore");
        assert_eq!((s.lines[0], s.lines[3]), (Line::Head(0, 2), Line::Head(1, 21)));
        assert!(s.lines.contains(&Line::Head(2, 1)));
        let mid = |q: Rect| (q.cx(), q.cy());
        s.click(&c, mid(System::title(2)), Button::Left);
        assert_eq!((s.sort, names(&s, 3)), (Sort::Mem, vec!["Brave".into(), "Discord".into(), "Çizim".into()]), "siralama bolumlerin icindedir");
        "cız".chars().for_each(|x| drop(s.key(&c, Key::Char(x))));
        assert_eq!((s.shown.len(), s.lines.len()), (1, 2));
        assert_eq!((s.key(&c, Key::Esc), s.shown.len()), (None, 24), "Esc once aramayi siler");
        // Kart yalnizca grafigi degistirir.
        s.click(&c, mid(System::card(3)), Button::Left);
        assert_eq!((s.kind, s.sort), (Kind::Net, Sort::Mem));
        s.click(&c, mid(System::row(0.0)), Button::Left);
        assert_eq!(s.pick, None, "baslik secilmez");
        s.click(&c, mid(System::row(2.0)), Button::Left);
        assert_eq!(s.pick.as_deref(), Some("Discord.exe"));
        assert_eq!(s.click(&c, mid(s.close_at()), Button::Left), None, "once sorar");
        s.confirm.wait();
        assert_eq!(s.click(&c, mid(s.close_at()), Button::Left), Some(Action::EndApp("Discord.exe".into())));
        assert_eq!(s.click(&c, mid(s.reveal_at()), Button::Left), Some(Action::Reveal("C:\\x".into())));
        s.pick = Some("Explorer.exe".into());
        assert_eq!(s.end(), None, "Windows'un parcasi kapatilmaz");
        // Fare satirin ustundeyken sira degismez.
        s.hover(&c, Some(mid(System::row(1.0))));
        c.state.sys.rows[0].mem = 9000 << 20;
        s.changed(&c);
        assert_eq!(s.shown[0].name, "Brave");
        s.hover(&c, None);
        s.changed(&c);
        assert_eq!(s.shown[0].name, "Discord");
        (0..15).for_each(|_| s.walk(1));
        assert!(s.top > 0, "secim listeyi kaydirir");
    }

    fn past() -> Hist {
        let app = |k: &str, cpu: f32, down: u64| HistApp { key: format!("{k}.exe"), name: k.into(), cpu, mem: 400.0, minutes: 300, open: k != "Oyun", down: down << 20, up: 40 << 20, ..Default::default() };
        Hist {
            span: Span::Month,
            from: 20_788 * 86400,
            step: 86400,
            loads: (0..30).map(|i| if i < 12 { [None; 3] } else { [Some(20.0 + (i * 7 % 40) as f32), Some(50.0 + (i % 5) as f32), Some((i * 13 % 70) as f32)] }).collect(),
            net: (0..30).map(|i| ((i * 977 % 23) << 30, (i * 31 % 5) << 29)).collect(),
            apps: vec![app("Brave", 9000.0, 48_000), app("Discord", 4000.0, 21_000), app("Oyun", 30_000.0, 100)],
            since: Some(20_800 * 86400),
        }
    }

    #[test]
    fn gecmise_gecilir() {
        let mut c = ctx();
        let mut s = System::new(&c);
        let mid = |q: Rect| (q.cx(), q.cy());
        assert_eq!(s.click(&c, mid(System::span_at(4)), Button::Left), Some(Action::History(Span::Month)));
        assert!(s.lines.is_empty() && s.hist(&c).is_none());
        c.state.hist = Some(std::sync::Arc::new(past()));
        s.changed(&c);
        assert_eq!((s.sort, s.past[0].name.as_str(), s.lines.len()), (Sort::Cpu, "Brave", 5));
        s.click(&c, mid(System::title(4)), Button::Left);
        assert_eq!(s.past[0].name, "Brave");
        assert_eq!((s.lines[0], s.lines[3]), (Line::Head(0, 2), Line::Head(1, 1)), "gecmis de bolumlu");
        s.click(&c, mid(System::row(1.0)), Button::Left);
        assert_eq!(s.pick.as_deref(), Some("Brave.exe"));
        assert_eq!(s.end(), None, "gecmisten uygulama kapatilmaz");
        assert_eq!(s.click(&c, mid(System::span_at(0)), Button::Left), None);
        assert_eq!((s.span, s.sort, s.shown.len()), (Span::Live, Sort::Name, 24));
        assert_eq!((clock(20_816 * 86400 + 3660, Span::Month), clock(3660, Span::Day)), ("29 Ara".into(), "01:01".into()));
    }

    #[test]
    fn sayilar_okunur() {
        assert_eq!((rate(500), rate(20 << 10), rate(3 << 20)), ("0".into(), "20 KB/s".into(), "3,0 MB/s".into()));
        assert_eq!((since(300), since(9000), since(200_000)), ("5 dk".into(), "2 sa 30 dk".into(), "2 gün 7 sa".into()));
        assert_eq!((many(42), many(4120), percent(0.0), percent(3.25)), ("42".into(), "4.120".into(), "0".into(), "%3,2".into()));
    }

    /// `BUGU_RESIM`: panel, uydurma verilerle, canli ve 30 gun (2800x1400 BGRA)
    #[test]
    #[ignore]
    fn yonetici_resmi() {
        use crate::gfx::GlassCache;
        let mut c = ctx();
        (c.scale, c.state.sys.cpu, c.state.sys.mem_used, c.state.sys.mem_total, c.state.sys.gpu, c.state.sys.cards) = (2.0, 27.0, 17 << 30, 32 << 30, Some(41.0), vec![Card { name: "RTX 4070".into(), load: 41.0, used: 3 << 30, total: 12 << 30 }, Card { name: "AMD Radeon".into(), load: 3.0, used: 400 << 20, total: 512 << 20 }]);
        let wave = |a: f32, b: f32, k: f32| (0..60).map(|i| (a + b * (i as f32 * k).sin() + b * 0.5 * (i as f32 * k * 2.7 + 1.0).sin()).clamp(1.0, 99.0)).collect::<Vec<_>>();
        let s = &mut c.state.sys;
        (s.cpu_hist, s.mem_hist, s.gpu_hist) = (wave(30.0, 18.0, 0.35), wave(54.0, 2.0, 0.1), wave(44.0, 25.0, 0.22));
        s.net_hist = wave(3e6, 2e6, 0.4);
        (s.cores, s.down, s.up, s.disk, s.procs, s.threads, s.uptime, s.own_mem, s.own_cpu, s.tick) = (wave(40.0, 36.0, 0.9)[..16].to_vec(), 2_400_000, 180_000, 9_000_000, 312, 4120, 15_300, 34 << 20, 0.3, 9);
        for (n, r) in s.rows.iter_mut().enumerate().take(12) {
            (r.gpu, r.io, r.count) = ([12.0, 3.0, 0.4, 0.0][n % 4], [900_000, 40_000, 0, 3_000_000][n % 4], [6, 25, 1, 1][n % 4]);
        }
        c.back = crate::gfx::Backdrop::plain(1400, 1400, Rgba(46, 64, 108, 1.0));
        let mut px = vec![0u8; 2800 * 1400 * 4];
        for (n, span) in [Span::Live, Span::Month].into_iter().enumerate() {
            let (mut text, mut cache) = (crate::text::Text::new(&[], |_| None), GlassCache::default());
            c.state.hist = Some(std::sync::Arc::new(past()));
            let mut p = System::new(&c);
            p.kind = if n == 0 { Kind::Gpu } else { Kind::Net };
            p.go(&c, span);
            if n == 0 {
                p.pick = Some("Discord.exe".into());
            } else {
                let g = System::graph();
                p.hover(&c, Some((g.x + g.w * 0.55, g.cy())));
            }
            for _ in 0..200 {
                p.tick(&c, 0.02);
            }
            let mut one = vec![0u8; 1400 * 1400 * 4];
            p.paint(&c, &mut Canvas::new(&mut one, 1400, 1400, 2.0, (0.0, 0.0), &mut text, &mut cache).unwrap());
            for (y, r) in one.chunks_exact(1400 * 4).enumerate() {
                px[(y * 2800 + n * 1400) * 4..][..1400 * 4].copy_from_slice(r);
            }
        }
        std::fs::write(std::env::var("BUGU_RESIM").unwrap(), px).unwrap();
    }

    /// Kaydi olmayan karttan gecmise gecince dolu olan ag acilir.
    #[test]
    fn bos_gecmis_aga_gecer() {
        let mut c = ctx();
        let mut s = System::new(&c);
        s.go(&c, Span::Month);
        let mut h = past();
        h.loads = vec![[None; 3]; 30];
        c.state.hist = Some(std::sync::Arc::new(h));
        s.changed(&c);
        assert_eq!((s.kind, s.sort), (Kind::Net, Sort::Io));
        s.kind = Kind::Cpu;
        s.changed(&c);
        assert_eq!(s.kind, Kind::Cpu, "kullanici secince geri atlamaz");
    }
}
