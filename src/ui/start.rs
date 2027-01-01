//! Baslat menusu: dock'taki uygulamalar, sik kullanilanlar, butun uygulamalar ve guc dugmeleri.
//! Yazmaya baslayinca hizli aramanin sonuclari cikar.

use super::launcher::{fold, Launcher, HEAD, ROW};
use super::quick::{POWERS, RED};
use super::{center, compact, dock, mark, panel_glass, foot, Button, Confirm, Key, Surface, PAD};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Entry, Power};
use crate::text::Weight;

const W: f32 = 648.0;
const SIDE: f32 = 24.0;
const COLS: usize = 6;
const CELL: (f32, f32) = ((W - 2.0 * SIDE) / COLS as f32, 84.0);
const TITLE: f32 = 36.0;
const FOOT: f32 = 60.0;
const ICON: f32 = 36.0;
/// Dock ile menu arasindaki bosluk.
const GAP: f32 = 8.0;

/// Ustteki bolumde duran uygulama: dock'taki ya da sik acilan.
enum Fav {
    /// Dock anahtari; acik penceresi varsa o one gelir.
    Dock(String),
    Used(Entry),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    /// Once ustteki bolum, sonra butun uygulamalar.
    Cell(usize),
    Found(usize),
    Windows,
    Settings,
    Pow(Power),
}

pub struct Start {
    find: Launcher,
    favs: Vec<Fav>,
    all: Vec<Entry>,
    sel: Option<usize>,
    /// Butun uygulamalarda en ustteki satir
    top: usize,
    scroll: Spring,
    mouse: Option<(f32, f32)>,
    confirm: Confirm<Power>,
    asked: Vec<String>,
}

fn rows(n: usize) -> usize {
    n.div_ceil(COLS)
}

impl Start {
    pub fn new(ctx: &Ctx) -> Self {
        let mut s = Self {
            find: Launcher::new(ctx),
            favs: Vec::new(),
            all: Vec::new(),
            sel: None,
            top: 0,
            scroll: Spring::new(0.0, 0.24, 0.0),
            mouse: None,
            confirm: Confirm::new(),
            asked: Vec::new(),
        };
        s.fill(ctx);
        s
    }

    fn fill(&mut self, ctx: &Ctx) {
        // Sonuclar alttaki guc dugmelerinin ustune tasmasin.
        self.find.max = ((Self::panel(ctx).h - HEAD - FOOT) / ROW) as usize;
        self.find.changed(ctx);
        let pinned: Vec<_> = ctx.state.apps.iter().filter(|a| a.pinned).take(2 * COLS).collect();
        let mut used: Vec<&Entry> = ctx.state.entries.iter().filter(|e| e.uses > 0 && !pinned.iter().any(|a| a.name == e.name)).collect();
        used.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.name.cmp(&b.name)));
        self.favs = pinned.iter().map(|a| Fav::Dock(a.key.clone())).collect();
        self.favs.extend(used.into_iter().take(2 * COLS - pinned.len()).map(|e| Fav::Used(e.clone())));
        // Kaldirma programlari listeyi doldurmasin; aramada yine cikarlar.
        let mut all: Vec<(String, &Entry)> =
            ctx.state.entries.iter().map(|e| (fold(&e.name), e)).filter(|(n, _)| !n.contains("uninstall") && !n.ends_with("kaldir")).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        self.all = all.into_iter().map(|x| x.1.clone()).collect();
        self.sel = self.sel.filter(|n| *n < self.count());
        self.go(ctx, self.top);
    }

    fn count(&self) -> usize {
        self.favs.len() + self.all.len()
    }

    /// Menunun toplam satir sayisi; kucuk ekranda azalir.
    fn lines(ctx: &Ctx) -> usize {
        let room = ctx.screen.1 - foot(ctx) - 2.0 * GAP - Self::fixed();
        // Ekranin ucte ikisinden cogunu kaplamasin; fazlasi kaydirilir.
        let room = room.min(ctx.screen.1 * 0.66 - Self::fixed());
        ((room / CELL.1) as usize).clamp(3, 6)
    }
    fn fixed() -> f32 {
        HEAD + 2.0 * TITLE + 8.0 + FOOT
    }
    fn panel(ctx: &Ctx) -> Rect {
        Rect::new(PAD, PAD, W, Self::fixed() + Self::lines(ctx) as f32 * CELL.1)
    }
    /// Butun uygulamalardan ayni anda gorunen satir sayisi.
    fn shown(&self, ctx: &Ctx) -> usize {
        Self::lines(ctx) - rows(self.favs.len())
    }
    /// Butun uygulamalarin basladigi yer.
    fn list_y(&self, r: Rect) -> f32 {
        let f = rows(self.favs.len());
        r.y + HEAD + TITLE + if f > 0 { TITLE + f as f32 * CELL.1 } else { 0.0 }
    }
    fn go(&mut self, ctx: &Ctx, top: usize) {
        self.top = top.min(rows(self.all.len()).saturating_sub(self.shown(ctx)));
        self.scroll.to(self.top as f32);
    }
    fn cell(&self, r: Rect, n: usize, scroll: f32) -> Rect {
        let (n, y) = match n.checked_sub(self.favs.len()) {
            Some(n) => (n, self.list_y(r) - scroll * CELL.1),
            None => (n, r.y + HEAD + TITLE),
        };
        Rect::new(r.x + SIDE + (n % COLS) as f32 * CELL.0, y + (n / COLS) as f32 * CELL.1, CELL.0, CELL.1)
    }
    /// Su an ekranda olan hucreler.
    fn visible(&self, ctx: &Ctx, top: usize, extra: usize) -> impl Iterator<Item = usize> {
        let f = self.favs.len();
        let end = (f + (top + self.shown(ctx) + extra) * COLS).min(self.count());
        (0..f).chain((f + top * COLS).min(end)..end)
    }
    /// Alttaki dugmeler, soldan saga.
    fn button(r: Rect, n: usize) -> Rect {
        let k = 2 + POWERS.len();
        Rect::new(r.x + r.w - SIDE - (k - n) as f32 * 42.0 + 4.0, r.y + r.h - FOOT / 2.0 - 19.0, 38.0, 38.0)
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = Self::panel(ctx);
        if let Some(n) = (0..2 + POWERS.len()).find(|n| Self::button(r, *n).has(p)) {
            return Some(match n {
                0 => Hit::Windows,
                1 => Hit::Settings,
                n => Hit::Pow(POWERS[n - 2].0),
            });
        }
        if self.find.typing() {
            return self.find.at(r, p).map(Hit::Found);
        }
        self.visible(ctx, self.top, 0).find(|n| self.cell(r, *n, self.top as f32).has(p)).map(Hit::Cell)
    }
    fn open(&self, n: usize) -> Option<Action> {
        Some(match self.favs.get(n) {
            Some(Fav::Dock(k)) => Action::App(k.clone()),
            Some(Fav::Used(e)) => Action::Launch(e.target.clone()),
            None => Action::Launch(self.all.get(n - self.favs.len())?.target.clone()),
        })
    }
    /// Ok tuslariyla gezinme.
    fn step(&self, k: Key) -> Option<usize> {
        let (f, all) = (self.favs.len(), self.count());
        let Some(n) = self.sel else { return (all > 0).then_some(0) };
        let col = |n: usize| if n < f { n % COLS } else { (n - f) % COLS };
        Some(match k {
            Key::Left => n.saturating_sub(1),
            Key::Right => (n + 1).min(all - 1),
            Key::Down if n < f && n / COLS + 1 < rows(f) => (n + COLS).min(f - 1),
            Key::Down if n < f => (f + col(n)).min(all - 1),
            Key::Down if (n - f) / COLS + 1 < rows(all - f) => (n + COLS).min(all - 1),
            Key::Up if n < f && n >= COLS => n - COLS,
            Key::Up if n >= f + COLS => n - COLS,
            Key::Up if n >= f && f > 0 => ((rows(f) - 1) * COLS + col(n)).min(f - 1),
            _ => n,
        })
    }

    fn paint_cell(&self, ctx: &Ctx, c: &mut Canvas, n: usize, q: Rect) {
        let s = &ctx.state;
        let gone = |e: &Entry| s.no_icon.contains(&e.target);
        let (name, icon, none) = match self.favs.get(n) {
            Some(Fav::Dock(k)) => match s.apps.iter().find(|a| &a.key == k) {
                Some(a) => (a.name.as_str(), a.icon.as_ref(), true),
                None => return,
            },
            Some(Fav::Used(e)) => (e.name.as_str(), s.entry_icons.get(&e.target), gone(e)),
            None => match self.all.get(n - self.favs.len()) {
                Some(e) => (e.name.as_str(), s.entry_icons.get(&e.target), gone(e)),
                None => return,
            },
        };
        let on = self.sel == Some(n);
        if on {
            c.fill(q.inset(3.0), 16.0, WHITE.a(0.12));
        }
        let i = Rect::new(q.cx() - ICON / 2.0, q.y + 9.0, ICON, ICON);
        super::app_icon(c, icon, none, i);
        let lines = c.own(|c| c.text.wrap(name, 11.5 * c.s, Weight::SemiBold, (q.w - 12.0) * c.s, 2));
        for (k, l) in lines.iter().enumerate() {
            c.draw(l, q.cx() - l.width / c.s / 2.0, q.y + 58.0 + k as f32 * 13.0, WHITE.a(if on { 1.0 } else { 0.86 }));
        }
    }

    fn paint_apps(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let title = |c: &mut Canvas, s: &str, y: f32| c.label(s, r.x + SIDE + 8.0, y + TITLE / 2.0 + 3.0, 13.0, Weight::Bold, WHITE.a(0.92));
        if !self.favs.is_empty() {
            title(c, "Sık kullanılanlar", r.y + HEAD);
        }
        let y = self.list_y(r);
        title(c, "Tüm uygulamalar", y - TITLE);
        let note = if self.all.is_empty() { "Uygulamalar okunuyor…".into() } else { format!("{} uygulama", self.all.len()) };
        let l = c.text.line(&note, 12.0 * c.s, Weight::Medium);
        c.draw(&l, r.x + r.w - SIDE - 8.0 - l.width / c.s, y - TITLE / 2.0 + 3.0, WHITE.a(0.5));

        let h = self.shown(ctx) as f32 * CELL.1;
        for n in self.visible(ctx, self.scroll.x.max(0.0) as usize, 1) {
            let q = self.cell(r, n, self.scroll.x);
            // Kaydirirken kenardan tasan satir solarak kaybolur; tuvalde kirpma yok.
            let out = if n < self.favs.len() { 0.0 } else { (y - q.y).max(q.y + q.h - y - h).max(0.0) / CELL.1 };
            c.with_alpha(1.0 - 2.5 * out, |c| self.paint_cell(ctx, c, n, q));
        }
        let total = rows(self.all.len()) as f32;
        let shown = self.shown(ctx) as f32;
        if total > shown {
            let bar = (h * shown / total).max(28.0);
            let at = (self.scroll.x / (total - shown)).clamp(0.0, 1.0);
            c.fill(Rect::new(r.x + r.w - 12.0, y + (h - bar) * at, 4.0, bar), 2.0, WHITE.a(0.22));
        }
    }

    fn paint_foot(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let y = r.y + r.h - FOOT;
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        c.fill(Rect::new(r.x + 16.0, y, r.w - 32.0, 1.0), 0.0, WHITE.a(0.10));
        let cy = y + FOOT / 2.0;
        let a = Rect::new(r.x + SIDE + 6.0, cy - 16.0, 32.0, 32.0);
        c.fill(a, 16.0, ctx.cfg.accent);
        let user = ctx.state.user.trim();
        let first: String = user.chars().take(1).flat_map(char::to_uppercase).collect();
        center(c, &first, a.cx(), a.cy(), 15.0, Weight::Bold, Rgba(20, 16, 30, 1.0));

        let mut hint = None;
        let mut button = |c: &mut Canvas, n: usize, icon: Icon, name: &str, h: Hit| {
            let q = Self::button(r, n);
            let sure = matches!(h, Hit::Pow(p) if self.confirm.waits(&p));
            if sure || hot == Some(h) {
                c.fill(q, 13.0, if sure { RED.a(0.85) } else { WHITE.a(0.14) });
            }
            c.icon(icon, (q.cx(), q.cy()), 18.0, WHITE.a(0.9));
            if sure {
                hint = Some(format!("{name}: emin misin? Bir daha bas."));
            } else if hot == Some(h) && self.confirm.what().is_none() {
                hint = Some(name.to_string());
            }
        };
        button(c, 0, Icon::Windows, "Windows'un kendi menüsü", Hit::Windows);
        button(c, 1, Icon::Sliders, "Windows ayarları", Hit::Settings);
        for (n, (p, icon, name)) in POWERS.into_iter().enumerate() {
            button(c, n + 2, icon, name, Hit::Pow(p));
        }
        let x = a.x + a.w + 11.0;
        let max = Self::button(r, 0).x - x - 10.0;
        match hint {
            Some(t) => c.label_fit(&t, x, cy, 13.0, Weight::SemiBold, WHITE.a(0.75), max),
            None => c.own(|c| c.label_fit(user, x, cy, 14.0, Weight::SemiBold, WHITE.a(0.94), max)),
        };
    }
}

impl Surface for Start {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let r = Self::panel(ctx);
        let (w, h) = (r.w + 2.0 * PAD, r.h + 2.0 * PAD);
        let low = if ctx.cfg.dock { dock::height(ctx) + dock::MARGIN } else { 0.0 };
        Rect::new((ctx.screen.0 - w) / 2.0, (ctx.screen.1 - low - GAP + PAD - h).max(0.0), w, h)
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        compact(ctx)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.fill(ctx);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.scroll.step(dt * ctx.cfg.speed)
    }
    fn needs(&mut self, ctx: &Ctx) -> Option<Action> {
        if self.find.typing() {
            return self.find.needs(ctx);
        }
        // Bir satir fazlasi istenir ki kaydirinca bos kutu gorunmesin.
        let need: Vec<String> = self
            .visible(ctx, self.top, 1)
            .filter_map(|n| match self.favs.get(n) {
                Some(Fav::Dock(_)) => None,
                Some(Fav::Used(e)) => Some(e.target.clone()),
                None => self.all.get(n - self.favs.len()).map(|e| e.target.clone()),
            })
            .filter(|t| !ctx.state.entry_icons.contains_key(t) && !self.asked.contains(t))
            .collect();
        self.asked.extend(need.iter().cloned());
        (!need.is_empty()).then_some(Action::NeedIcons(need))
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        match p.and_then(|p| self.hit(ctx, p)) {
            Some(Hit::Cell(n)) => self.sel = Some(n),
            Some(Hit::Found(n)) => self.find.select(n),
            _ => {}
        }
        true
    }
    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        if self.find.typing() {
            return None;
        }
        self.go(ctx, self.top.saturating_add_signed(-steps as isize));
        self.hover(ctx, self.mouse);
        self.needs(ctx)
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if self.find.moved() {
            return self.find.click(ctx, p, b);
        }
        let hit = self.hit(ctx, p);
        if b != Button::Left {
            return match hit.filter(|_| b == Button::Right)? {
                Hit::Cell(n) => Some(match self.favs.get(n) {
                    Some(Fav::Dock(k)) => Action::AppMenu(k.clone()),
                    Some(Fav::Used(e)) => Action::EntryMenu(e.name.clone(), e.target.clone()),
                    None => self.all.get(n - self.favs.len()).map(|e| Action::EntryMenu(e.name.clone(), e.target.clone()))?,
                }),
                Hit::Found(n) => self.find.menu(n),
                _ => None,
            };
        }
        if !matches!(hit, Some(Hit::Pow(_))) {
            self.confirm.clear();
        }
        match hit? {
            Hit::Cell(n) => self.open(n),
            Hit::Found(n) => self.find.open(n),
            Hit::Windows => Some(Action::Start),
            Hit::Settings => Some(Action::Open("ms-settings:".into())),
            // Kapatma ve yeniden baslatma yanlislikla basilmasin diye iki tiklama ister.
            Hit::Pow(k @ (Power::Off | Power::Restart)) if !self.confirm.ask(k) => None,
            Hit::Pow(k) => Some(Action::Power(k)),
        }
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        // Yazi kutusu ayni yerde durur ama panel daha genistir.
        self.find.grab(Self::panel(ctx), p);
        None
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.find.drag(ctx, p)
    }
    fn moved(&mut self) -> bool {
        self.find.moved()
    }
    fn cancel(&mut self, ctx: &Ctx) {
        self.find.cancel(ctx);
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        self.confirm.clear();
        // Yazi yokken sekme de ok tuslari gibi gezdirir.
        let k = match k {
            Key::Tab(back) if !self.find.typing() => if back { Key::Left } else { Key::Right },
            k => k,
        };
        if self.find.typing() || !matches!(k, Key::Up | Key::Down | Key::Left | Key::Right | Key::Enter) {
            self.sel = None;
            // Silerek bos kutuya donunce bu listenin simgeleri eksik olabilir.
            return self.find.key(ctx, k).or_else(|| self.needs(ctx));
        }
        if k == Key::Enter {
            return self.open(self.sel?);
        }
        self.sel = self.step(k);
        if let Some(row) = self.sel.and_then(|n| n.checked_sub(self.favs.len())).map(|n| n / COLS) {
            self.go(ctx, self.top.min(row).max((row + 1).saturating_sub(self.shown(ctx))));
        }
        self.needs(ctx)
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel(ctx);
        c.glass(r, 24.0, &ctx.back, &panel_glass(ctx));
        self.find.paint_head(ctx, c, r);
        c.fill(Rect::new(r.x + 16.0, r.y + HEAD - 3.0, r.w - 32.0, 1.0), 0.0, WHITE.a(0.10));
        if self.find.typing() {
            self.find.paint_rows(ctx, c, r);
        } else {
            self.paint_apps(ctx, c, r);
        }
        self.paint_foot(ctx, c, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::gfx::Backdrop;
    use crate::state::{App, State};

    fn ctx(apps: usize, pinned: usize) -> Ctx {
        let app = |n: usize| App {
            key: format!("p{n}"), name: format!("Dock {n}"), target: String::new(), icon: None,
            pinned: true, windows: Vec::new(), active: false, attention: false,
        };
        let all = (0..apps).map(|n| Entry { name: format!("Uygulama {n:03}"), target: format!("t{n:03}"), uses: 0 }).collect::<Vec<_>>();
        Ctx {
            cfg: Config::default(),
            state: State { apps: (0..pinned).map(app).collect(), entries: all.into(), ..Default::default() },
            back: Backdrop::plain(1920, 1080, Rgba(0, 0, 0, 1.0)),
            screen: (1920.0, 1080.0),
            scale: 1.0,
            fit: 1.0,
            low: false,
            strip: false,
            at: 0,
            now: std::time::Instant::now(),
        }
    }

    fn launched(a: Option<Action>) -> String {
        match a {
            Some(Action::Launch(t)) => t,
            Some(Action::App(k)) => k,
            _ => String::new(),
        }
    }

    #[test]
    fn ekrana_sigar() {
        for h in [600.0, 720.0, 768.0, 1080.0, 1440.0] {
            let mut c = ctx(100, 8);
            c.screen.1 = h;
            let s = Start::new(&c);
            let b = s.bounds(&c);
            assert!(b.y >= 0.0 && s.shown(&c) >= 1, "{h}");
            // Dock'un ustune binmez.
            if h >= 720.0 {
                assert!(b.y + b.h - PAD <= h - dock::height(&c) - dock::MARGIN, "{h}");
            }
        }
    }

    #[test]
    fn tiklanan_uygulama_acilir() {
        let c = ctx(100, 4);
        let mut s = Start::new(&c);
        let mid = |r: Rect| (r.cx(), r.cy());
        let r = Start::panel(&c);
        assert_eq!(launched(s.click(&c, mid(s.cell(r, 1, 0.0)), Button::Left)), "p1");
        assert_eq!(launched(s.click(&c, mid(s.cell(r, 4, 0.0)), Button::Left)), "t000");
        // Bir satir kaydirinca ayni yerde bir sonraki satir durur.
        s.wheel(&c, (0.0, 0.0), -1);
        assert_eq!(launched(s.click(&c, mid(s.cell(r, 4, 0.0)), Button::Left)), "t006");
        // Sondan oteye gitmez.
        s.wheel(&c, (0.0, 0.0), -500);
        assert_eq!(s.top + s.shown(&c), rows(100));
        s.wheel(&c, (0.0, 0.0), 500);
        assert_eq!(s.top, 0);
    }

    #[test]
    fn oklarla_gezilir() {
        let c = ctx(100, 4);
        let mut s = Start::new(&c);
        for k in [Key::Down, Key::Right, Key::Down, Key::Down] {
            s.key(&c, k);
        }
        assert_eq!(launched(s.key(&c, Key::Enter)), "t007");
        s.key(&c, Key::Up);
        s.key(&c, Key::Up);
        assert_eq!(launched(s.key(&c, Key::Enter)), "p1");
        for _ in 0..60 {
            s.key(&c, Key::Down);
        }
        assert!(s.sel.unwrap() < s.count());
        assert!(s.visible(&c, s.top, 0).any(|n| Some(n) == s.sel));
    }

    #[test]
    fn yazinca_arar_guc_iki_kez_sorar() {
        let c = ctx(100, 4);
        let mut s = Start::new(&c);
        "042".chars().for_each(|x| drop(s.key(&c, Key::Char(x))));
        assert!(s.find.typing());
        assert_eq!(launched(s.key(&c, Key::Down).and(None).or_else(|| s.key(&c, Key::Up)).and(None)), "");
        let r = Start::panel(&c);
        let off = Start::button(r, 5);
        let p = (off.cx(), off.cy());
        assert!(s.click(&c, p, Button::Left).is_none());
        assert!(s.click(&c, p, Button::Left).is_none(), "cift tiklama onay sayilmaz");
        s.confirm.wait();
        assert!(matches!(s.click(&c, p, Button::Left), Some(Action::Power(Power::Off))));
    }

    #[test]
    fn uygulama_yokken_de_calisir() {
        let c = ctx(0, 0);
        let mut s = Start::new(&c);
        for k in [Key::Down, Key::Up, Key::Left, Key::Right, Key::Enter] {
            assert!(s.key(&c, k).is_none());
        }
        assert!(s.wheel(&c, (0.0, 0.0), -3).is_none());
    }

    /// Menu her ekranda yaklasik ayni orani kaplar; yazi da pikselde cok kuculmez.
    #[test]
    fn kucuk_ekranda_orantili_durur() {
        // (en, boy, olcek): 1080p, 1080p %125 ve %150, 768 laptop, 1440p, 4K %150
        for (w, h, s) in [(1920.0, 1080.0, 1.0), (1536.0, 864.0, 1.25), (1280.0, 720.0, 1.5), (1366.0, 768.0, 1.0), (2560.0, 1440.0, 1.0), (2560.0, 1440.0, 1.5)] {
            let mut c = Ctx::empty((w, h));
            c.scale = s;
            let k = Start::new(&c).shrink(&c);
            (c.screen, c.scale, c.fit) = ((w / k, h / k), s * k, k);
            let p = Start::panel(&c);
            let part = p.h * k / h;
            println!("{w}x{h} x{s}: kuculme {k:.2} oran {part:.2} satir {}", Start::lines(&c));
            assert!((0.40..=0.67).contains(&part), "{w}x{h}: {part}");
            assert!(s * k >= 0.89);
            assert!(Start::new(&c).bounds(&c).y >= 0.0);
        }
    }
}
