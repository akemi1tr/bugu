//! Ekrandaki parcalar. Yeni bir parca eklemek icin:
//!   1. `Surface` arayuzunu uygulayan bir dosya yaz (ornek: bar.rs),
//!   2. `all()` listesine ekle.
//! Pencere, cizim dongusu, fare ve DPI isleri kendiliginden halledilir.

pub mod ask;
pub mod bar;
pub mod calendar;
pub mod clips;
pub mod decor;
pub mod desk;
pub mod dock;
pub mod field;
pub mod flow;
mod forecast;
pub mod island;
pub mod launcher;
pub mod menu;
pub mod mixer;
pub mod notes;
pub mod pal;
pub mod peek;
pub mod quick;
pub mod settings;
pub mod setup;
pub mod start;
pub mod strip;
pub mod verse;
pub mod style;
pub mod system;
pub mod themes;
pub mod walls;
pub mod widgets;

use crate::anim::Spring;
use crate::gfx::{Canvas, Glass, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel};
use crate::text::Weight;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// Birakilan dosyalara ne olur?
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drops {
    /// Dosya rafina konur; yer fark etmez.
    Shelf,
    /// Altindaki uygulamayla acilir ya da dock'a sabitlenir.
    Apps,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Back,
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    /// Sekme; `true` = Shift ile, geriye
    Tab(bool),
    Edit(Edit),
}

/// Yazi alanindaki kisayollar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    /// `true` = Shift basili, giderken secer
    Go(Go, bool),
    Delete,
    WordBack,
    WordDelete,
    All,
    Copy,
    Cut,
    Undo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Left,
    Right,
    WordLeft,
    WordRight,
    Home,
    End,
}

/// Klavyeyle gezilebilen bir yer: dugme ya da (`slide`) kaydirici.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub at: Rect,
    pub slide: bool,
}

impl Spot {
    pub fn button(at: Rect) -> Self {
        Self { at, slide: false }
    }
    pub fn slide(at: Rect) -> Self {
        Self { at, slide: true }
    }
    pub fn mid(&self) -> (f32, f32) {
        (self.at.cx(), self.at.cy())
    }
}

/// Bir tus gezilen yerlerde ne yapar?
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Walk {
    To(usize),
    /// Secili dugmeye bas.
    Press(usize),
    /// Secili kaydiriciyi oynat.
    Slide(usize, i32),
}

pub fn walk(spots: &[Spot], now: Option<usize>, k: Key) -> Option<Walk> {
    if spots.is_empty() {
        return None;
    }
    let now = now.filter(|n| *n < spots.len());
    let Some(n) = now else {
        return match k {
            Key::Tab(true) => Some(Walk::To(spots.len() - 1)),
            Key::Tab(false) | Key::Up | Key::Down | Key::Left | Key::Right => Some(Walk::To(0)),
            _ => None,
        };
    };
    let (len, a) = (spots.len(), spots[n]);
    let dir = match k {
        Key::Tab(back) => return Some(Walk::To((n + if back { len - 1 } else { 1 }) % len)),
        Key::Enter | Key::Char(' ') if !a.slide => return Some(Walk::Press(n)),
        Key::Left if a.slide => return Some(Walk::Slide(n, -1)),
        Key::Right if a.slide => return Some(Walk::Slide(n, 1)),
        Key::Left => (-1.0, 0.0),
        Key::Right => (1.0, 0.0),
        Key::Up => (0.0, -1.0),
        Key::Down => (0.0, 1.0),
        _ => return None,
    };
    // O yondeki en yakin yer; yana kacan daha uzak sayilir.
    let far = |s: &Spot| {
        let (x, y) = (s.at.cx() - a.at.cx(), s.at.cy() - a.at.cy());
        let (on, off) = (x * dir.0 + y * dir.1, (x * dir.1).abs() + (y * dir.0).abs());
        (on > 1.0 && (dir.0 == 0.0 || off < a.at.h)).then_some(on + 2.0 * off)
    };
    let best = spots.iter().enumerate().filter_map(|(i, s)| Some((i, far(s)?))).min_by(|a, b| a.1.total_cmp(&b.1));
    Some(Walk::To(best.map_or(n, |b| b.0)))
}

/// Yanlislikla basilmasin diye iki tiklama ister. Cift tiklama tek sayilir.
pub struct Confirm<T>(Option<(T, std::time::Instant)>);

/// Ikinci basis en az bu kadar sonra gelmeli.
const SURE: std::time::Duration = std::time::Duration::from_millis(550);

impl<T: PartialEq> Confirm<T> {
    pub fn new() -> Self {
        Self(None)
    }
    /// Bu ikinci ve bilerek yapilmis basissa true.
    pub fn ask(&mut self, what: T) -> bool {
        let now = std::time::Instant::now();
        match &self.0 {
            Some((w, t)) if *w == what => {
                let sure = now - *t >= SURE;
                if sure {
                    self.0 = None;
                }
                sure
            }
            _ => {
                self.0 = Some((what, now));
                false
            }
        }
    }
    pub fn waits(&self, what: &T) -> bool {
        self.0.as_ref().is_some_and(|w| w.0 == *what)
    }
    pub fn what(&self) -> Option<&T> {
        self.0.as_ref().map(|w| &w.0)
    }
    pub fn clear(&mut self) {
        self.0 = None;
    }
    #[cfg(test)]
    pub fn wait(&mut self) {
        if let Some(w) = &mut self.0 {
            w.1 -= SURE;
        }
    }
}

/// Farenin altindaki seyin parmak izi (bkz. `Surface::under`).
pub fn mark<T: std::fmt::Debug>(t: &T) -> u64 {
    format!("{t:?}").bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

pub trait Surface {
    /// Pencerenin ekrandaki yeri (mantiksal birim). Icerigin alabilecegi en buyuk alan;
    /// bos yerler saydamdir ve tiklamayi alttaki pencereye gecirir.
    fn bounds(&self, ctx: &Ctx) -> Rect;
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas);
    /// Veri degisti. Yeniden cizmek gerekiyorsa true.
    fn changed(&mut self, ctx: &Ctx) -> bool;
    /// Animasyonu ilerlet. Hareket surdukce true; false donunce cizim durur.
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool;
    /// Fare konumu; None = fare ayrildi. Yeniden cizmek gerekiyorsa true.
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool;
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action>;
    fn wheel(&mut self, _ctx: &Ctx, _p: (f32, f32), _steps: i32) -> Option<Action> {
        None
    }
    /// Sol tusa basildi. Kaydirici tutulacaksa burada tutulur; baska yerde baslayan surukleme
    /// ustunden gecti diye tutulmaz.
    fn press(&mut self, _ctx: &Ctx, _p: (f32, f32)) -> Option<Action> {
        None
    }
    /// Sol tus basiliyken fare oynadi.
    fn drag(&mut self, _ctx: &Ctx, _p: (f32, f32)) -> Option<Action> {
        None
    }
    /// Bir sey tutulmus surukleniyor mu? Oyleyse birakilan yer onemsizdir ve hep yeniden cizilir.
    fn moved(&mut self) -> bool {
        false
    }
    /// Buradaki seyi ayirt eden sayi (`mark`). Basilan ve birakilan yer farkliysa tiklama sayilmaz.
    fn under(&self, _ctx: &Ctx, _p: (f32, f32)) -> u64 {
        0
    }
    /// Klavyeyle gezilebilen yerler, sirayla.
    fn spots(&self, _ctx: &Ctx) -> Vec<Spot> {
        Vec::new()
    }
    /// Sigmiyorsa ne kadar kuculsun, buyukse ne kadar buyusun? 1 = oldugu gibi.
    fn shrink(&self, _ctx: &Ctx) -> f32 {
        1.0
    }
    /// Basili tus Windows tarafindan elimizden alindi (Alt+Tab, izin penceresi): surukleme iptal.
    fn cancel(&mut self, _ctx: &Ctx) {}
    /// Klavye odagi geldi ya da gitti.
    fn focus(&mut self, _ctx: &Ctx, _on: bool) -> Option<Action> {
        None
    }
    fn key(&mut self, _ctx: &Ctx, _k: Key) -> Option<Action> {
        None
    }
    /// Bu uygulamanin dock'taki simgesinin ekrandaki yeri; kuculen pencere oraya akar.
    fn slot(&self, _ctx: &Ctx, _key: &str) -> Option<Rect> {
        None
    }
    /// Fare boyutlandirma yerinde mi? Oyleyse ok yukari asagi okuna doner.
    fn resizes(&self, _ctx: &Ctx) -> bool {
        false
    }
    /// Sag tik menusu mu? Oyleyse odagi alir, disina tiklaninca kapanir.
    fn menu(&self) -> bool {
        false
    }
    /// Masaustu widget'i mi? Oyleyse butun pencerelerin altinda durur.
    fn widget(&self) -> Option<widgets::Kind> {
        None
    }
    /// Klavye odagi alabilen, istenirse digerlerinin altinda kalabilen pencere mi?
    /// None = her zaman ustte duran, odak calmayan parca (dock gibi).
    fn floating(&self, _ctx: &Ctx) -> Option<bool> {
        None
    }
    /// Sarki calarken ya da sayac sayarken saniyede bir yeniden cizilsin mi?
    fn each_second(&self) -> bool {
        false
    }
    /// Kendi kendine oynayan bir seyi (isiklar, penguen) varsa kac ms'de bir ilerlesin?
    fn plays(&self, _ctx: &Ctx) -> Option<u32> {
        None
    }
    fn play(&mut self, _ctx: &Ctx, _dt: f32) {}
    /// Kelime kelime dolan sarki sozu gosteriyor mu?
    fn sings(&self) -> bool {
        false
    }
    /// Islemci ve RAM olculeri gosteriliyor mu? Gosterilmiyorsa hic olculmez.
    fn vitals(&self) -> bool {
        false
    }
    /// Kullanici su an bu parcayla ilgileniyor mu? Ilgileniyorsa haber kaybolmaz.
    fn held(&self) -> bool {
        false
    }
    /// Simge gibi, cizmek icin eksik olan bir sey var mi? Uygulama listesi gelince sorulur.
    fn needs(&mut self, _ctx: &Ctx) -> Option<Action> {
        None
    }
    /// Yalnizca bilgi mi verir? Oyleyse fareyle isi olmaz, tiklama altindaki pencereye gecer.
    fn passive(&self) -> bool {
        false
    }
    /// Her ekranda bir tane mi durur? Digerleri tektir ve ekran degistirir.
    fn each_screen(&self) -> bool {
        false
    }
    /// Buyuk pencerenin ustundeki siyah serit mi? (`strip.rs`)
    fn strip(&self) -> bool {
        false
    }
    /// Ekranin altina saklanan parca su an gorunuyor mu? None: hic saklanmaz.
    fn risen(&self, _ctx: &Ctx) -> Option<bool> {
        None
    }
    /// Ekranin bu kenarinda yer ayrilir mi?
    fn reserves(&self) -> bool {
        true
    }
    /// Haberler bu parcada mi gorunur? Oyleyse haber gelince cekilmis olsa da cikar.
    fn shows_news(&self) -> bool {
        false
    }
    /// Uzerine dosya birakilabilir mi?
    fn takes_files(&self) -> Option<Drops> {
        None
    }
    /// Suruklenen dosyalar farenin su anki yerine birakilabilir mi? (Yalnizca `Drops::Apps`)
    fn wants_files(&self, _ctx: &Ctx) -> bool {
        true
    }
    fn drop_files(&mut self, _ctx: &Ctx, _p: (f32, f32), _files: Vec<String>) -> Option<Action> {
        None
    }
    /// Fare hangi uygulamanin ustunde: Some((anahtar, ekrandaki x)). Pencere onizlemesi bununla
    /// acilir. Distaki None: bu parcanin onizlemeyle ilgisi yok.
    fn over_app(&self, _ctx: &Ctx) -> Option<Option<(String, f32)>> {
        None
    }
    /// Windows'un canli pencere goruntusu koyacagi yerler: (pencere, ekrandaki yer, gorunurluk).
    fn holes(&self) -> &[(isize, Rect, f32)] {
        &[]
    }
}

/// Yaziyi ortalayarak yazar.
pub fn center(c: &mut Canvas, s: &str, cx: f32, cy: f32, size: f32, w: Weight, col: Rgba) {
    let l = c.text.line(s, size * c.s, w);
    let x = cx - l.width / c.s / 2.0;
    c.draw(&l, x, cy, col);
}

/// Ust barin yeri ve boyu; alt kenari kapali adayla ayni hizada biter.
pub const TOP: f32 = 4.0;
pub const PILL: f32 = 32.0;
/// Golge icin pencere kenarinda birakilan bosluk.
pub const PAD: f32 = 16.0;

/// Ana ekrandaki parcalar.
pub fn all(ctx: &Ctx) -> Vec<Box<dyn Surface>> {
    let mut v = every(ctx);
    if ctx.cfg.bar {
        v.push(Box::new(bar::Active::new()));
    }
    if ctx.state.notes.open {
        v.push(Box::new(notes::NoteBox::new(ctx)));
    }
    if ctx.cfg.island {
        v.push(Box::new(island::Island::new(ctx)));
    }
    v
}

/// Ana ekran disindakilerde duran parcalar
pub fn beside(ctx: &Ctx) -> Vec<Box<dyn Surface>> {
    let mut v = every(ctx);
    if ctx.cfg.island && ctx.cfg.islands {
        v.push(Box::new(island::Island::new(ctx)));
    }
    v
}

/// Her ekranda duran parcalar: dock ve durum cubugu.
pub fn every(ctx: &Ctx) -> Vec<Box<dyn Surface>> {
    let mut v: Vec<Box<dyn Surface>> = Vec::new();
    if ctx.cfg.bar || ctx.cfg.island {
        // Ilk kurulan en altta kalir.
        v.push(Box::new(strip::Strip));
    }
    if ctx.cfg.dock {
        v.push(Box::new(dock::Dock::new(ctx)));
    }
    if ctx.cfg.bar {
        v.push(Box::new(bar::Status::new()));
    }
    if ctx.cfg.desk_corner {
        // Durum cubugu alttayken kosesini ortmesin diye ondan sonra gelir.
        v.push(Box::new(desk::Corner::new()));
    }
    v
}

/// Panel penceresinde icerigin altinda golge icin kalan bosluk.
const UNDER: f32 = 24.0;
/// Alttan acilan panelle dock seridi arasi; golge cubuktaki dugmelerin ustune binmesin.
const LIFT: f32 = 12.0;

/// Durum cubugundan acilan panelin yeri: cubuk ustteyse altina, alttaysa ustune.
/// `h` pencerenin boyudur: 6 ust bosluk, icerik, `UNDER`.
pub fn corner(ctx: &Ctx, w: f32, h: f32) -> Rect {
    let y = if ctx.low {
        (ctx.screen.1 - (foot(ctx) + LIFT) / ctx.fit - (h - UNDER)).max(0.0)
    } else {
        (TOP + PILL + 2.0) / ctx.fit
    };
    Rect::new(ctx.screen.0 - w + PAD - 12.0, y, w, h)
}

/// Ekran kenari ile cubuk arasindaki bosluk: goze gorunmez ama fareyi yakalar. Camdan sonra
/// cizilir; once cizilirse camin hazir pikselleri kullanilamaz.
pub fn edge(c: &mut Canvas, r: Rect) {
    c.fill(r, 0.0, crate::gfx::Rgba(0, 0, 0, 0.006));
}

/// Cubugun paneli icin kalan yere gore kuculme: alcak ekranda alt satirlar ekranin disina tasmasin.
pub fn squeeze(ctx: &Ctx, h: f32) -> f32 {
    let room = ctx.screen.1 - if ctx.low { foot(ctx) + LIFT } else { TOP + PILL + 2.0 };
    ((room - 6.0) / h).clamp(0.6, 1.0)
}

/// Ortada acilan buyuk paneller her ekranda ayni orani kaplasin: 1080'den alcak ekranda (laptop, %125
/// olcek) o kadar kuculur. Yazi okunmaz olmasin diye pikselde bir sinirin altina inmez.
pub fn compact(ctx: &Ctx) -> f32 {
    let least = (0.9 / ctx.scale).min(1.0);
    (ctx.screen.1 / 1080.0).clamp(least, 1.0)
}

pub fn panel(which: Panel, ctx: &Ctx) -> Box<dyn Surface> {
    match which {
        Panel::System => Box::new(system::System::new(ctx)),
        Panel::Quick => Box::new(quick::Quick::new(ctx)),
        Panel::Launcher => Box::new(launcher::Launcher::alive(ctx)),
        Panel::Start => Box::new(start::Start::new(ctx)),
        Panel::Calendar => Box::new(calendar::Calendar::new(ctx)),
        Panel::Themes => Box::new(themes::Themes::new(ctx)),
        Panel::Mixer => Box::new(mixer::Mixer::new(ctx)),
        Panel::Widgets => Box::new(widgets::Gallery::new(ctx)),
        Panel::Walls => Box::new(walls::Walls::new(ctx)),
        Panel::Settings => Box::new(settings::Settings::new(ctx)),
        Panel::Clips => Box::new(clips::Clips::new(ctx)),
        Panel::Ask => Box::new(ask::Ask::new(ctx)),
        Panel::Style => Box::new(style::Style::new(ctx)),
        Panel::Weather => Box::new(forecast::Forecast::new(ctx)),
    }
}

/// Acilir panellerin ortak gorunup kaybolma hareketi.
pub struct Appear {
    t: Spring,
    /// Ne kadar uzaktan suzulur; eksi = yukaridan, arti = asagidan.
    from: f32,
}

impl Appear {
    pub fn new(from: f32) -> Self {
        // Uzaktan gelen parca biraz daha agir ve hafif sekerek yerlesir.
        let (time, bounce) = if from.abs() > 20.0 { (0.30, 0.16) } else { (0.16, 0.12) };
        let mut t = Spring::new(0.0, time, bounce);
        t.to(1.0);
        Self { t, from }
    }
    pub fn close(&mut self) {
        self.t = Spring::new(self.t.x.min(1.0), 0.12, 0.0);
        self.t.to(0.0);
    }
    pub fn closing(&self) -> bool {
        self.t.target == 0.0
    }
    pub fn closed(&self) -> bool {
        self.closing() && self.t.x < 0.02
    }
    pub fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.t.step(dt * ctx.cfg.speed)
    }
    pub fn alpha(&self) -> f32 {
        // Acilirken hemen belirir, kayarak yerlesir; kapanirken duz soner.
        (self.t.x * if self.closing() { 1.0 } else { 2.5 }).clamp(0.0, 1.0)
    }
    pub fn from(&self) -> f32 {
        self.from
    }
    pub fn slide(&self) -> f32 {
        (1.0 - self.t.x) * self.from
    }
}

/// Uygulama simgesi. Henuz okunmadiysa soluk bir kutu, hic yoksa genel bir isaret durur.
pub fn app_icon(c: &mut Canvas, icon: Option<&std::sync::Arc<tiny_skia::Pixmap>>, none: bool, r: Rect) {
    match icon {
        Some(m) => c.picture(m, r),
        None => {
            c.fill(r, r.w * 0.27, WHITE.a(0.09));
            if none {
                c.icon(Icon::App, (r.cx(), r.cy()), r.w * 0.56, WHITE.a(0.7));
            }
        }
    }
}

/// Panel basliginin solundaki geri oku. Yalnizca Ayarlar'dan gelindiyse vardir; donen, basligin
/// ne kadar saga kayacagi. `y` basligin ortasi.
pub fn back(ctx: &Ctx, c: &mut Canvas, r: Rect, y: f32, mouse: Option<(f32, f32)>) -> f32 {
    if !ctx.state.back {
        return 0.0;
    }
    let q = back_at(r, y);
    c.fill(q, 13.0, WHITE.a(if mouse.is_some_and(|p| q.has(p)) { 0.22 } else { 0.10 }));
    c.icon(Icon::CaretLeft, (q.cx() - 0.8, q.cy()), 12.5, WHITE.a(0.95));
    30.0
}
fn back_at(r: Rect, y: f32) -> Rect {
    Rect::new(r.x + 12.0, y - 13.0, 26.0, 26.0)
}
/// Geri okuna mi basildi?
pub fn backs(ctx: &Ctx, r: Rect, y: f32, p: (f32, f32), b: Button) -> bool {
    ctx.state.back && b == Button::Left && back_at(r, y).inset(-3.0).has(p)
}

pub fn panel_glass(ctx: &Ctx) -> Glass {
    let mut g = ctx.glass();
    // Paneller uygulamalarin ustune acilir: arkadaki sayfanin yazilari okunmasin diye daha
    // dolgun ve daha bulaniktir.
    g.tint.3 = (g.tint.3 + 0.2).min(0.94);
    g.clear *= 0.97;
    g.blur = (g.blur + 0.22).min(1.0);
    g
}

/// Ustte ayrilacak yukseklik (mantiksal). Buyutulen pencere adaya bosluksuz dayanir.
pub fn reserved_top(ctx: &Ctx) -> f32 {
    if ctx.cfg.island && ctx.cfg.mac_island {
        island::NOTCH_H.max(TOP + PILL)
    } else if ctx.cfg.bar || ctx.cfg.island {
        TOP + PILL
    } else {
        0.0
    }
}

/// Altta ayrilacak yukseklik. Gizlenen dock yer ayirmaz.
pub fn reserved_bottom(ctx: &Ctx) -> f32 {
    if ctx.hides() { 0.0 } else { foot(ctx) }
}

/// Kullanilmayinca ekranin altina saklanan parca: 0 = gorunur, 1 = sakli.
pub struct Hide {
    t: Spring,
    /// Fare ayrilali ne kadar oldu, saniye
    idle: f32,
}

/// Fare ayrildiktan sonra saklanmadan onceki bekleme.
const STAY: f32 = 0.4;

impl Hide {
    pub fn new() -> Self {
        Self { t: Spring::new(0.0, 0.19, 0.03), idle: 0.0 }
    }
    /// `keep`: su an kullaniliyor. Hareket ya da bekleme suruyorsa true.
    pub fn step(&mut self, ctx: &Ctx, on: bool, keep: bool, dt: f32) -> bool {
        let mut wait = false;
        if !on || keep {
            self.idle = 0.0;
            self.t.to(0.0);
        } else if self.t.target == 0.0 {
            self.idle += dt;
            wait = self.idle < STAY;
            if !wait {
                self.t.to(1.0);
            }
        }
        self.t.step(dt * ctx.cfg.speed) | wait
    }
    pub fn at(&self) -> f32 {
        self.t.x.max(0.0)
    }
    /// Ekranda gorunen bir yeri var mi? Son yuzde uclukte parca hala tamamen asagidadir.
    pub fn risen(&self) -> bool {
        self.t.x < 0.97
    }
}

/// Dock seridinin yuksekligi; alttan acilan paneller bunun ustunde durur.
pub fn foot(ctx: &Ctx) -> f32 {
    if ctx.cfg.dock { dock::height(ctx) + dock::MARGIN + 6.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klavyeyle_gezilir() {
        let b = |x: f32, y: f32| Spot::button(Rect::new(x, y, 40.0, 40.0));
        // 0 1
        // 2 3
        // 4 (kaydirici)
        let v = [b(0.0, 0.0), b(50.0, 0.0), b(0.0, 50.0), b(50.0, 50.0), Spot::slide(Rect::new(0.0, 100.0, 90.0, 40.0))];
        let go = |n: usize, k: Key| walk(&v, Some(n), k);
        assert_eq!(walk(&v, None, Key::Tab(false)), Some(Walk::To(0)));
        assert_eq!(walk(&v, None, Key::Tab(true)), Some(Walk::To(4)));
        assert_eq!(walk(&v, None, Key::Enter), None);
        assert_eq!(go(4, Key::Tab(false)), Some(Walk::To(0)));
        assert_eq!((go(0, Key::Right), go(0, Key::Down), go(3, Key::Up)), (Some(Walk::To(1)), Some(Walk::To(2)), Some(Walk::To(1))));
        assert_eq!((go(2, Key::Down), go(4, Key::Up)), (Some(Walk::To(4)), Some(Walk::To(2))));
        assert_eq!((go(4, Key::Left), go(4, Key::Enter), go(1, Key::Enter)), (Some(Walk::Slide(4, -1)), None, Some(Walk::Press(1))));
        // Kenarda yerinde kalir, Esc panele gider.
        assert_eq!((go(1, Key::Right), go(1, Key::Esc)), (Some(Walk::To(1)), None));
        assert_eq!(walk(&[], None, Key::Tab(false)), None);
    }

    #[test]
    fn cift_tiklama_onay_sayilmaz() {
        let mut c = Confirm::new();
        assert!(!c.ask(1) && !c.ask(1) && c.waits(&1));
        c.wait();
        assert!(!c.ask(2), "baska dugme");
        c.wait();
        assert!(c.ask(2) && c.what().is_none());
    }
}
