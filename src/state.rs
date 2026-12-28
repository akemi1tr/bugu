//! Ekranda gosterilen her seyin verisi. Windows tarafi burayi doldurur, `ui` buradan okur.

use crate::config::Config;
use crate::date;
use crate::gfx::{Backdrop, Glass};
use crate::icons::Icon;
use crate::lyrics::Line;
use crate::theme::Look;
use crate::timer::{Kind, Timer};
use crate::weather::{City, Place, Weather};
use std::sync::Arc;
use std::time::Instant;
use tiny_skia::Pixmap;

#[derive(Clone)]
pub struct App {
    pub key: String,
    pub name: String,
    pub target: String,
    pub icon: Option<Arc<Pixmap>>,
    pub pinned: bool,
    pub windows: Vec<isize>,
    pub active: bool,
    pub attention: bool,
}

#[derive(Clone)]
pub struct Media {
    pub title: String,
    pub artist: String,
    pub art: Option<Arc<Pixmap>>,
    pub playing: bool,
    pub pos: f64,
    pub dur: f64,
    pub at: Instant,
    pub can_seek: bool,
}

impl Media {
    pub fn position(&self, now: Instant) -> f64 {
        let run = if self.playing { now.saturating_duration_since(self.at).as_secs_f64() } else { 0.0 };
        (self.pos + run).clamp(0.0, self.dur.max(0.0))
    }
    /// Sarki basindan beri gecen sure; suresi bilinmeyen yayinda da ilerler.
    pub fn elapsed(&self, now: Instant) -> f64 {
        self.pos + if self.playing { now.saturating_duration_since(self.at).as_secs_f64() } else { 0.0 }
    }
    pub fn fraction(&self, now: Instant) -> f32 {
        if self.dur > 0.5 { (self.position(now) / self.dur) as f32 } else { 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volume {
    pub level: f32,
    pub muted: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Net {
    Wifi,
    Wired,
    Off,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Clock {
    pub hour: u8,
    pub minute: u8,
    pub weekday: u8, // 0 = Pazar
    pub day: u8,
    pub month: u8, // 1..12
    pub year: u16,
}

impl Clock {
    pub fn time(&self, h24: bool) -> String {
        if h24 {
            return format!("{:02}:{:02}", self.hour, self.minute);
        }
        let h = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        format!("{}:{:02} {}", h, self.minute, if self.hour < 12 { "ÖÖ" } else { "ÖS" })
    }
    pub fn date(&self) -> String {
        format!("{} {}, {}", self.day, date::month(self.month), date::DAYS[self.monday() as usize])
    }
    /// 0 = Pazartesi
    pub fn monday(&self) -> u8 {
        (self.weekday + 6) % 7
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Sky {
    #[default]
    Idle,
    Loading,
    Failed,
}

/// Takvim panelindeki sehir aramasinin durumu.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Places {
    #[default]
    None,
    Searching,
    Found(Vec<Place>),
    Failed,
}

/// Dock'un ustunde acilan pencere onizlemesi.
#[derive(Clone)]
pub struct Peek {
    pub key: String,
    pub icon: Option<Arc<Pixmap>>,
    /// Kartin ortalanacagi yer, ekranda (mantiksal).
    pub x: f32,
    pub wins: Vec<PeekWin>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeekWin {
    pub id: isize,
    pub title: String,
    /// en / boy
    pub ratio: f32,
    /// Canli goruntu var mi? Yoksa uygulamanin simgesi cizilir.
    pub live: bool,
}

/// Sistem panelindeki bir satir: ayni programin butun islemleri tek satirda toplanir.
#[derive(Clone, Debug)]
pub struct Proc {
    /// exe adi, kucuk harf
    pub key: String,
    pub name: String,
    pub icon: Option<Arc<Pixmap>>,
    /// Butun islemciye gore yuzde
    pub cpu: f32,
    pub mem: u64,
    pub count: u32,
    pub pids: Vec<u32>,
    /// Windows'un kendi parcasi; kapatma dugmesi gosterilmez.
    pub system: bool,
    /// Daha once kapanmasi istendi ama hala acik.
    pub asked: bool,
}

pub const HISTORY: usize = 60;

#[derive(Clone, Debug, Default)]
pub struct Sys {
    pub cpu: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub own_mem: u64,
    pub own_cpu: f32,
    pub rows: Vec<Proc>,
    pub cpu_hist: Vec<f32>,
    pub mem_hist: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
    pub done: bool,
}

/// Not kutusu. `notlar.txt` olarak saklanir; dosya elle de okunup duzenlenebilir.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Notes {
    pub items: Vec<Note>,
    pub open: bool,
    /// Diger pencerelerin ustunde dursun.
    pub on_top: bool,
    /// Sol ust kose; None = sagdaki varsayilan yer.
    pub pos: Option<(f32, f32)>,
    /// Hangi ekranda; 0 = ana ekran
    pub screen: usize,
    /// Yazilip henuz Enter'a basilmamis not
    pub draft: String,
}

impl Notes {
    pub fn parse(src: &str) -> Self {
        let mut n = Notes::default();
        for l in src.trim_start_matches('\u{feff}').lines() {
            let l = l.trim();
            if let Some(c) = l.strip_prefix('#') {
                let mut w = c.split_whitespace();
                match w.next() {
                    Some("acik") => n.open = true,
                    Some("ustte") => n.on_top = true,
                    Some("taslak") => n.draft = c.trim_start().trim_start_matches("taslak").trim().into(),
                    Some("konum") => {
                        let mut f = || w.next()?.parse::<f32>().ok().filter(|v| v.is_finite());
                        n.pos = f().zip(f());
                        n.screen = f().map_or(0, |s| s.clamp(0.0, 9.0) as usize);
                    }
                    _ => {}
                }
            } else if !l.is_empty() {
                let (done, text) = match l.strip_prefix("[x]").or(l.strip_prefix("[X]")) {
                    Some(t) => (true, t),
                    None => (false, l.strip_prefix("[ ]").unwrap_or(l)),
                };
                if !text.trim().is_empty() {
                    n.items.push(Note { text: text.trim().into(), done });
                }
            }
        }
        n
    }

    pub fn render(&self) -> String {
        let mut s = String::new();
        if self.open {
            s += "#acik\n";
        }
        if self.on_top {
            s += "#ustte\n";
        }
        if let Some((x, y)) = self.pos {
            s += &format!("#konum {x:.0} {y:.0} {}\n", self.screen);
        }
        if !self.draft.trim().is_empty() {
            s += &format!("#taslak {}\n", self.draft.trim().replace(['\n', '\r'], " "));
        }
        for i in &self.items {
            s += &format!("[{}] {}\n", if i.done { 'x' } else { ' ' }, i.text.replace(['\n', '\r'], " "));
        }
        s
    }
}

/// Rafta duran dosya. Dosyanin kendisi yerinden oynamaz, yalnizca yolu saklanir.
#[derive(Clone)]
pub struct Item {
    pub path: String,
    pub name: String,
    /// Kucuk resim ya da dosya turunun simgesi
    pub icon: Option<Arc<Pixmap>>,
}

impl Item {
    pub fn new(path: &str) -> Self {
        let name = path.trim_end_matches('\\').rsplit('\\').next().unwrap_or(path);
        Self { path: path.into(), name: name.into(), icon: None }
    }
}

/// Rafin alabilecegi en cok dosya.
const SHELF_MAX: usize = 60;

/// Yeni birakilanlar basa gelir; ayni dosya iki kez durmaz.
pub fn put_on_shelf(shelf: &mut Vec<Item>, paths: &[String]) {
    let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    let mut fresh: Vec<Item> = Vec::new();
    for p in paths.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        if !fresh.iter().any(|i| same(&i.path, p)) {
            let old = shelf.iter().position(|i| same(&i.path, p)).map(|n| shelf.remove(n));
            fresh.push(old.unwrap_or_else(|| Item::new(p)));
        }
    }
    fresh.append(shelf);
    fresh.truncate(SHELF_MAX);
    *shelf = fresh;
}

/// Adada gorunen kisa haber: Windows bildirimi ya da sayacin bitisi.
#[derive(Clone)]
pub struct Toast {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub body: String,
    pub icon: Option<Arc<Pixmap>>,
    /// Resim yoksa cizilecek simge
    pub glyph: Icon,
    /// Uzerine tiklaninca
    pub act: Option<Box<Action>>,
    /// Bilgisayar basinda kimse yoksa gorulene kadar beklesin (hatirlatma gibi).
    pub stay: bool,
    /// Kullanicinin istedigi bir isin cevabi: ada cekilmisse bile cikip gosterir.
    pub now: bool,
    /// Sagdaki kucuk dugme ("10 dk ertele")
    pub extra: Option<(String, Box<Action>)>,
}

impl Toast {
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn new(app: &str, title: impl Into<String>, body: impl Into<String>, glyph: Icon) -> Self {
        Self { id: 0, app: app.into(), title: title.into(), body: body.into(), icon: None, glyph, act: None, stay: false, now: false, extra: None }
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn on_click(mut self, a: Action) -> Self {
        self.act = Some(Box::new(a));
        self
    }
}

/// Su an mikrofonu ya da kamerayi kullanan uygulama.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub key: String,
    pub name: String,
    pub mic: bool,
    pub cam: bool,
}

/// Bagli Bluetooth kulaklik.
#[derive(Clone, Debug, PartialEq)]
pub struct Headset {
    pub name: String,
    pub percent: u8,
}

/// Calan sarkinin sozleri.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Words {
    #[default]
    None,
    Loading,
    /// Serviste yok
    Missing,
    /// Servise ulasilamadi
    Failed,
    Lines(Arc<Vec<Line>>),
}

/// Ses panelindeki bir uygulama: ya ses cikariyor ya da mikrofonu dinliyor.
#[derive(Clone)]
pub struct Voice {
    /// exe yolu, kucuk harf; mikrofon satirinda basinda "mik|" durur
    pub key: String,
    /// Uygulamanin mikrofondan aldigi ses
    pub mic: bool,
    pub name: String,
    pub icon: Option<Arc<Pixmap>>,
    pub level: f32,
    pub muted: bool,
    /// Su an ses cikariyor ya da dinliyor
    pub live: bool,
}

/// Hizli aramada cikan bir uygulama.
#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub target: String,
    pub uses: u32,
}

pub struct State {
    /// Oturumu acan kisinin gorunen adi
    pub user: String,
    pub apps: Vec<App>,
    pub active_name: String,
    pub active_icon: Option<Arc<Pixmap>>,
    pub media: Option<Media>,
    pub battery: Option<Battery>,
    pub volume: Option<Volume>,
    pub net: Net,
    pub clock: Clock,
    pub sys: Sys,
    pub entries: Arc<Vec<Entry>>,
    /// Arama ve baslat menusunun simgeleri. Yeniden okumak saniyeler surebildigi icin durur (~1 MB).
    pub entry_icons: std::collections::HashMap<String, Arc<Pixmap>>,
    /// Simgesi bulunamayanlar
    pub no_icon: std::collections::HashSet<String>,
    /// 0..1; None = ekran parlaklik ayarini desteklemiyor.
    pub brightness: Option<f32>,
    pub dark: bool,
    pub notes: Notes,
    pub weather: Option<Weather>,
    pub sky: Sky,
    pub places: Places,
    pub peek: Option<Peek>,
    /// Masaustundeki simgeler gorunuyor mu?
    pub desk_icons: bool,
    pub timer: Option<Timer>,
    pub shelf: Vec<Item>,
    /// Adanin uzerinde suruklenen dosya sayisi
    pub dropping: Option<usize>,
    /// Dock'un ustunde suruklenen dosyalar
    pub carry: Vec<String>,
    pub toast: Option<Toast>,
    /// Ses panel disindan her degistiginde artar; ada seridi gosterir.
    pub loud: u32,
    /// Sirada bekleyen haber sayisi
    pub toasts_more: usize,
    pub game: bool,
    pub voices: Vec<Voice>,
    /// Ses listesi okundu mu?
    pub voices_ready: bool,
    pub uses: Vec<Use>,
    /// Butun mikrofonlar susturuldu
    pub mic_off: bool,
    /// Gorusmelerde kullanilan mikrofonun seviyesi; None = mikrofon yok
    pub mic: Option<f32>,
    pub headset: Option<Headset>,
    pub words: Words,
}

impl State {
    /// Sarkinin o anda soylenen satiri: (sira, satirlar). Ilk satirdan once None.
    pub fn verse(&self, now: Instant) -> Option<(usize, &[Line])> {
        match (&self.media, &self.words) {
            (Some(m), Words::Lines(l)) => Some((crate::lyrics::at(l, m.elapsed(now))?, l)),
            _ => None,
        }
    }
    pub fn mic_used(&self) -> bool {
        self.uses.iter().any(|u| u.mic)
    }
    pub fn cam_used(&self) -> bool {
        self.uses.iter().any(|u| u.cam)
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            user: String::new(),
            apps: Vec::new(),
            active_name: String::new(),
            active_icon: None,
            media: None,
            battery: None,
            volume: None,
            net: Net::Off,
            clock: Clock::default(),
            sys: Sys::default(),
            entries: Arc::default(),
            entry_icons: Default::default(),
            no_icon: Default::default(),
            brightness: None,
            dark: true,
            notes: Notes::default(),
            weather: None,
            sky: Sky::Idle,
            places: Places::None,
            peek: None,
            desk_icons: true,
            timer: None,
            shelf: Vec::new(),
            dropping: None,
            carry: Vec::new(),
            toast: None,
            loud: 0,
            toasts_more: 0,
            game: false,
            voices: Vec::new(),
            voices_ready: false,
            uses: Vec::new(),
            mic_off: false,
            mic: None,
            headset: None,
            words: Words::None,
        }
    }
}

/// Parcalarin cizim ve yerlesim sirasinda gordugu ortam.
pub struct Ctx {
    pub cfg: Config,
    pub state: State,
    pub back: Backdrop,
    /// O an cizilen ekran, mantiksal birimlerle.
    pub screen: (f32, f32),
    pub scale: f32,
    /// Sigmadigi icin kucultulen parcada 1'den azdir; `scale` ve `screen` buna gore verilir.
    pub fit: f32,
    /// O ekranin ustu dolu: bar ve panelleri dock'un hizasinda, sag altta durur.
    pub low: bool,
    pub now: Instant,
}

impl Ctx {
    #[cfg(test)]
    pub fn empty(screen: (f32, f32)) -> Self {
        Self {
            cfg: Config::default(),
            state: State::default(),
            back: Backdrop::plain(80, 80, crate::gfx::BLACK),
            screen,
            scale: 1.0,
            fit: 1.0,
            low: false,
            now: Instant::now(),
        }
    }

    pub fn glass(&self) -> Glass {
        Glass { tint: self.cfg.tint, dye: crate::theme::vivid(self.cfg.accent), shadow: self.cfg.shadow, clear: self.cfg.clear }
    }
}

/// Bir parcanin Windows'tan yapmasini istedigi is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    System,
    Quick,
    Launcher,
    /// Baslat menusu
    Start,
    Calendar,
    Themes,
    /// Ses paneli: ana ses, mikrofon ve uygulama basina ses
    Mixer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Lock,
    Sleep,
    Restart,
    Off,
}

/// Dock'ta yeni yer: verilen anahtardan once, None = bolumun sonuna.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    /// Sabitlerin arasina
    Pin(Option<String>),
    /// Acik uygulamalarin arasina
    Rest(Option<String>),
    /// Sabitlerden cikar
    Off,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Paneli ac; zaten aciksa kapat.
    Panel(Panel),
    ClosePanel,
    /// Programi kapat. Once kibarca ister; `Proc::asked` ise zorla.
    EndApp(String),
    /// Aramadan uygulama ac.
    Launch(String),
    /// Bilgisayarda dosya ara.
    FindFiles(String),
    /// Bu hedeflerin simgesi gerekli.
    NeedIcons(Vec<String>),
    SetVolume(f32),
    SetBrightness(f32),
    ToggleDark,
    /// Not kutusunu ac/kapat.
    ToggleNotes,
    SaveNotes(Notes),
    /// Sehir adini servise sor.
    FindCity(String),
    /// None = hava durumunu kapat.
    SetCity(Option<City>),
    /// Hazir temayi uygula.
    SetLook(Look),
    /// Renkleri duvar kagidindan al.
    WallpaperColors,
    /// Cam saydamligi; `true` = birakildi, dosyaya yaz.
    SetClear(f32, bool),
    ToggleIsland,
    /// Masaustundeki simgeleri goster/gizle.
    ToggleDesk,
    /// Pencereyi one getir / kapat.
    Focus(isize),
    CloseWindow(isize),
    /// Yeni sayac: tur ve dakika
    StartTimer(Kind, u32),
    TimerToggle,
    TimerAdd(i32),
    /// Odak dongusunde bir sonraki bolume gec
    TimerSkip,
    TimerStop,
    /// Raftaki dosyayi surukle; None = hepsini
    DragOut(Option<usize>),
    ShelfOpen(usize),
    /// None = rafi bosalt
    ShelfRemove(Option<usize>),
    /// Windows bildirimi: uygulamanin kimligi, adi ve bildirimin numarasi
    OpenNote(String, String, u32),
    /// Ayar sayfasi ya da dosya ac
    Open(String),
    ToastOpen,
    /// Haberin sagdaki dugmesi
    ToastExtra,
    ToastClose,
    ToggleGame,
    /// Mikrofonun seviyesi
    SetMic(f32),
    SetAppVolume(String, f32),
    ToggleAppMute(String),
    Screenshot,
    WindowsQuick,
    Power(Power),
    /// Windows'un kendi baslat menusu
    Start,
    /// Uygulamaya tiklandi: ac, one getir ya da kucult.
    App(String),
    /// Yeni pencere/kopya ac.
    AppNew(String),
    AppMenu(String),
    /// Baslat menusundeki ya da aramadaki uygulamanin sag tik menusu: (ad, hedef)
    EntryMenu(String, String),
    MainMenu,
    /// Dock'ta suruklenen uygulama buraya birakildi.
    DockPlace(String, Spot),
    /// Bu dosyalari (exe, kisayol) dock'a sabitle; verilen anahtardan once, None = sona.
    PinFiles(Vec<String>, Option<String>),
    /// Dosyalari bu programla ac.
    OpenWith(String, Vec<String>),
    /// Pencere onizlemesini kapat.
    HideCard,
    MediaPrev,
    MediaToggle,
    MediaNext,
    /// 0..1
    MediaSeek(f32),
    Notifications,
    Tray,
    VolumeStep(i32),
    VolumeMute,
    /// Butun mikrofonlari sustur / ac
    ToggleMic,
    ToggleLyrics,
    /// Ekrandan yer sectirip icindeki yaziyi kopyala
    ReadScreen,
    /// Panoya yaz ve haber ver
    Copy(String),
    /// Bu notu biraz sonra yine hatirlat
    Snooze(String),
    /// Not kutusunu ac ve bu yaziyla basla
    NoteFrom(String),
    /// Panoya sessizce yaz (yazi kutusunda Ctrl+C)
    Clip(String),
    /// Hatirlatmadaki isi bitmis say
    FinishNote(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sarki_konumu_ilerler_ama_sureyi_asmaz() {
        let t = Instant::now();
        let mut m = Media {
            title: String::new(), artist: String::new(), art: None,
            playing: true, pos: 10.0, dur: 12.0, at: t, can_seek: true,
        };
        assert_eq!(m.position(t + Duration::from_secs(1)), 11.0);
        assert_eq!(m.position(t + Duration::from_secs(60)), 12.0);
        m.playing = false;
        assert_eq!(m.position(t + Duration::from_secs(60)), 10.0);
        m.dur = 0.0;
        assert_eq!(m.fraction(t), 0.0);
    }

    #[test]
    fn notlar_kaydedilip_geri_okunur() {
        let n = Notes {
            items: vec![
                Note { text: "Sunucuyu yedekle".into(), done: false },
                Note { text: "Çöpü çıkar [acil]".into(), done: true },
            ],
            open: true,
            on_top: false,
            pos: Some((1500.0, 80.0)),
            screen: 1,
            draft: "yarım kalan".into(),
        };
        assert_eq!(Notes::parse(&n.render()), n);
        // Elle yazilmis duz satirlar da not sayilir.
        assert_eq!(Notes::parse("süt al\r\n\r\n[x] bitti\n#konum NaN 3").items.len(), 2);
    }

    #[test]
    fn raf_adi_yoldan_cikar() {
        assert_eq!(Item::new(r"C:\Belgeler\fatura.pdf").name, "fatura.pdf");
        assert_eq!(Item::new(r"C:\Belgeler\Tatil\").name, "Tatil");
        assert_eq!(Item::new(r"D:\").name, "D:");
    }

    #[test]
    fn rafa_ayni_dosya_iki_kez_girmez() {
        let p = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let names = |s: &[Item]| s.iter().map(|i| i.path.clone()).collect::<Vec<_>>();
        let mut s = Vec::new();
        put_on_shelf(&mut s, &p(&[r"C:\a", r"C:\b", "", " ", r"C:\A"]));
        assert_eq!(names(&s), [r"C:\a", r"C:\b"]);
        put_on_shelf(&mut s, &p(&[r"C:\c", r"C:\B"]));
        assert_eq!(names(&s), [r"C:\c", r"C:\b", r"C:\a"]);
        put_on_shelf(&mut s, &(0..99).map(|n| format!("D:\\{n}")).collect::<Vec<_>>());
        assert_eq!(s.len(), SHELF_MAX);
    }

    #[test]
    fn saat_bicimleri() {
        let c = |hour| Clock { hour, minute: 5, weekday: 0, day: 27, month: 12, year: 2026 };
        assert_eq!(c(0).time(true), "00:05");
        assert_eq!(c(0).time(false), "12:05 ÖÖ");
        assert_eq!(c(13).time(false), "1:05 ÖS");
        assert_eq!(c(1).date(), "27 Aralık, Pazar");
    }
}
