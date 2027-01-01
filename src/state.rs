//! Ekranda gosterilen her seyin verisi. Windows tarafi burayi doldurur, `ui` buradan okur.

use crate::config::Config;
use crate::date;
use crate::gfx::{Backdrop, Glass};
use crate::icons::Icon;
use crate::lyrics::Line;
use crate::theme::Look;
use crate::timer::{Kind, Timer};
use crate::ui::widgets::Kind as WidgetKind;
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

/// Dock simgesinin sag ustundeki isaret
#[derive(Clone, PartialEq)]
pub enum Badge {
    Count(u32),
    /// Uygulamanin kendi verdigi, kirmizi olmayan isaret (cevrimici, sessizde...)
    Picture(Arc<Pixmap>),
}

/// Uygulamanin gorev cubuguna bildirdikleri
#[derive(Clone, Default, PartialEq)]
pub struct Mark {
    pub badge: Option<Badge>,
    /// Suren isin ne kadari bitti, 0..1
    pub done: Option<f32>,
    pub busy: bool,
    pub stuck: bool,
}

/// Bilgisayarda bulunan kablosuz donanim
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Radios {
    pub wifi: bool,
    pub bluetooth: bool,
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
    pub fn hello(&self) -> String {
        let s = match self.hour {
            5..=10 => "Günaydın",
            11..=16 => "İyi günler",
            17..=21 => "İyi akşamlar",
            _ => "İyi geceler",
        };
        crate::lang::tr(s).into_owned()
    }
    pub fn date(&self) -> String {
        format!("{} {}, {}", self.day, date::month(self.month), date::day(self.monday() as usize))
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
#[derive(Clone, Debug, Default)]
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
    /// Ekran kartinin yuzdesi
    pub gpu: f32,
    /// Gorunen bir penceresi var mi?
    pub open: bool,
    /// Saniyede okudugu ve yazdigi bayt
    pub io: u64,
    pub path: Option<String>,
}

pub const HISTORY: usize = 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub name: String,
    pub load: f32,
    /// Kullanilan ve toplam bellek, bayt
    pub used: u64,
    pub total: u64,
}

/// Gorev yoneticisinde bakilan zaman araligi
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Span {
    #[default]
    Live,
    Hour,
    Day,
    Week,
    Month,
}

/// Gecmisteki bir araligin ozeti
#[derive(Clone, Debug, Default)]
pub struct Hist {
    pub span: Span,
    /// Ilk dilimin baslangici (yerel saatle 1970'ten beri saniye) ve bir dilimin suresi
    pub from: u64,
    pub step: u32,
    /// Islemci, RAM, ekran karti yuzdesi; o sirada bilgisayar kapaliysa ya da kayit yoksa None
    pub loads: Vec<[Option<f32>; 3]>,
    /// Inen ve cikan bayt
    pub net: Vec<(u64, u64)>,
    pub apps: Vec<HistApp>,
    /// Buğu ne zamandan beri kaydediyor?
    pub since: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct HistApp {
    pub key: String,
    pub name: String,
    pub path: String,
    pub icon: Option<Arc<Pixmap>>,
    /// Islemcide gecen sure, saniye
    pub cpu: f32,
    /// Ortalama RAM, MB
    pub mem: f32,
    /// Acik kaldigi sure
    pub minutes: u32,
    /// Penceresi olan bir uygulama mi?
    pub open: bool,
    pub down: u64,
    pub up: u64,
}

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
    /// Her cekirdegin yuzdesi
    pub cores: Vec<f32>,
    pub gpu: Option<f32>,
    /// Ekran kartlari; ilki en guclusu
    pub cards: Vec<Card>,
    pub gpu_hist: Vec<f32>,
    /// Saniyede bayt: disk, inen, cikan
    pub disk: u64,
    pub down: u64,
    pub up: u64,
    /// Inen ve cikan toplam
    pub net_hist: Vec<f32>,
    pub procs: u32,
    pub threads: u32,
    /// Bilgisayar acilali kac saniye oldu
    pub uptime: u64,
    /// Kacinci olcum; grafik yenisi gelince kayar.
    pub tick: u64,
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

/// Masaustundeki bir widget. Yer mantiksal birimle, ekranin sol ustune gore.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widget {
    pub kind: WidgetKind,
    pub pos: (f32, f32),
    pub screen: usize,
    /// 0 kucuk, 1 normal, 2 buyuk
    pub size: u8,
}

impl Widget {
    pub fn zoom(&self) -> f32 {
        [0.84, 1.0, 1.25][self.size.min(2) as usize]
    }
}

/// Widget'larin yerleri ve gunun suyu. `widgetlar.txt` olarak saklanir.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Board {
    pub items: Vec<Widget>,
    pub locked: bool,
    /// Bugun icilen bardak ve hangi gune ait oldugu
    pub water: u8,
    pub day: (u16, u8, u8),
}

impl Board {
    pub fn parse(src: &str) -> Self {
        let mut b = Self::default();
        for l in src.lines() {
            let mut w = l.split_whitespace();
            let Some(name) = w.next() else { continue };
            let n: Vec<f32> = w.map_while(|v| v.parse().ok().filter(|v: &f32| v.is_finite())).collect();
            match (name, n.as_slice()) {
                ("#kilitli", _) => b.locked = true,
                ("#su", [y, m, d, n]) => (b.day, b.water) = ((*y as u16, *m as u8, *d as u8), *n as u8),
                (k, [x, y, s, z]) => {
                    let Some(kind) = WidgetKind::find(k).filter(|k| !b.items.iter().any(|i| i.kind == *k)) else { continue };
                    b.items.push(Widget { kind, pos: (*x, *y), screen: s.clamp(0.0, 9.0) as usize, size: z.clamp(0.0, 2.0) as u8 });
                }
                _ => {}
            }
        }
        b
    }
    pub fn render(&self) -> String {
        let mut s = String::new();
        if self.locked {
            s += "#kilitli\n";
        }
        if self.water > 0 {
            s += &format!("#su {} {} {} {}\n", self.day.0, self.day.1, self.day.2, self.water);
        }
        for w in &self.items {
            s += &format!("{} {:.0} {:.0} {} {}\n", w.kind.key(), w.pos.0, w.pos.1, w.screen, w.size);
        }
        s
    }
    /// Yeni gun: bardak sayaci sifirlanir. Degistiyse true.
    pub fn new_day(&mut self, c: &Clock) -> bool {
        let day = (c.year, c.month, c.day);
        let old = self.day != day && self.water > 0;
        if self.day != day {
            (self.day, self.water) = (day, 0);
        }
        old
    }
}

/// Sistem widget'inin olculeri; oranlar 0..1.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vitals {
    pub cpu: f32,
    pub mem: f32,
    /// Windows'un diskinde bos yer, GB
    pub disk: Option<u64>,
    /// Saniyede inen ve cikan bayt
    pub down: u64,
    pub up: u64,
}

/// Arka plan galerisinin gorunen sayfasi.
#[derive(Clone, Default)]
pub struct Online {
    pub query: crate::gallery::Query,
    pub view: usize,
    pub shots: Vec<(crate::gallery::Shot, Arc<Pixmap>)>,
    pub busy: bool,
    pub fail: bool,
    /// Sonraki sayfa var mi?
    pub more: bool,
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

/// Pano gecmisinin bir satiri: ne, ne zaman, hangi uygulamadan
#[derive(Clone)]
pub struct Kept {
    pub what: Clip,
    pub at: Instant,
    /// Uygulamanin adi ve simgesi; bilinmiyorsa bos
    pub app: String,
    pub icon: Option<Arc<Pixmap>>,
}

/// Kopyalanan sey
#[derive(Clone)]
pub enum Clip {
    Text(String),
    Files(Vec<String>),
    Image(Arc<Shot>),
}

/// Kopyalanan resim; asli sikistirilmis durur.
pub struct Shot {
    pub png: Vec<u8>,
    pub small: Arc<Pixmap>,
    pub size: (u32, u32),
    /// Piksellerin ozeti: ayni resim listede bir kez durur.
    pub mark: u64,
}

impl PartialEq for Clip {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Clip::Text(a), Clip::Text(b)) => a == b,
            (Clip::Files(a), Clip::Files(b)) => a == b,
            (Clip::Image(a), Clip::Image(b)) => (a.mark, a.size) == (b.mark, b.size),
            _ => false,
        }
    }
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

/// Aramada bulunan dosya ya da klasor
#[derive(Clone, Debug, PartialEq)]
pub struct FileHit {
    pub name: String,
    /// Durdugu klasor, okunur halde
    pub place: String,
    pub path: String,
}

pub struct State {
    /// Son dosya aramasinin sonuclari
    pub files: Vec<FileHit>,
    /// Oturumu acan kisinin gorunen adi
    pub user: String,
    pub apps: Vec<App>,
    pub active_name: String,
    pub active_icon: Option<Arc<Pixmap>>,
    pub media: Option<Media>,
    pub battery: Option<Battery>,
    pub volume: Option<Volume>,
    pub net: Net,
    pub radios: Radios,
    /// Kullanicinin Windows gorev cubugu kendiliginden gizleniyor mu?
    pub auto_bar: bool,
    /// Acik panel ve ekrani
    pub panel: Option<(Panel, usize)>,
    /// Acik panele Ayarlar'dan mi gelindi?
    pub back: bool,
    pub hist: Option<Arc<Hist>>,
    /// Sag tik menusu hangi ekranda acik?
    pub menu: Option<usize>,
    /// Uygulama anahtari -> bildirim sayisi ve ilerleme
    pub marks: std::collections::HashMap<String, Mark>,
    /// Bir pencere bu ekranin dock'una akiyor ya da oradan cikiyor
    pub genie: Option<usize>,
    /// Cop kutusunun o anki simgesi (dolu ya da bos)
    pub bin: Option<Arc<Pixmap>>,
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
    /// Son kopyalananlar, yenisi basta
    pub clips: Vec<Kept>,
    /// Panoda secili resmin buyugu: ozeti ve resim
    pub clip_big: Option<(u64, Arc<Pixmap>)>,
    /// Windows ile basliyor mu?
    pub boot: bool,
    pub talk: crate::ask::Talk,
    /// Arka plan panelinin kucuk resimleri; panel kapaninca atilir.
    pub walls: Vec<Arc<Pixmap>>,
    pub wall_busy: bool,
    pub online: Online,
    pub liked: Vec<crate::gallery::Shot>,
    /// Bagli ekran sayisi ve "yalnizca bu ekran" secimi
    pub screens: usize,
    pub wall_one: bool,
    /// Bizden onceki arka plan sakli mi?
    pub old_wall: bool,
    pub board: Board,
    pub vitals: Vitals,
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
    /// Dosyanin en son suruklendigi ekran; yalnizca oradaki ada acilir
    pub drop_at: usize,
    /// Dock'un ustunde suruklenen dosyalar
    pub carry: Vec<String>,
    pub toast: Option<Toast>,
    /// Bostaki adanin goz hareketi: turu ve basladigi an
    pub wink: Option<(u32, Instant)>,
    /// Adada kisa sure gorunen selam
    pub hello: Option<String>,
    /// Ses panel disindan her degistiginde artar; ada seridi gosterir.
    pub loud: u32,
    /// Sirada bekleyen haber sayisi
    pub toasts_more: usize,
    pub game: bool,
    /// Ekran kendiliginden kapanmasin, bilgisayar uyumasin
    pub awake: bool,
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
            files: Vec::new(),
            user: String::new(),
            apps: Vec::new(),
            active_name: String::new(),
            active_icon: None,
            media: None,
            battery: None,
            volume: None,
            net: Net::Off,
            radios: Radios::default(),
            auto_bar: false,
            panel: None,
            back: false,
            hist: None,
            menu: None,
            marks: Default::default(),
            genie: None,
            bin: None,
            clock: Clock::default(),
            sys: Sys::default(),
            entries: Arc::default(),
            entry_icons: Default::default(),
            no_icon: Default::default(),
            brightness: None,
            dark: true,
            notes: Notes::default(),
            clips: Vec::new(),
            clip_big: None,
            boot: false,
            talk: Default::default(),
            walls: Vec::new(),
            wall_busy: false,
            online: Online::default(),
            liked: Vec::new(),
            screens: 1,
            wall_one: false,
            old_wall: false,
            board: Board::default(),
            vitals: Vitals::default(),
            weather: None,
            sky: Sky::Idle,
            places: Places::None,
            peek: None,
            desk_icons: true,
            timer: None,
            shelf: Vec::new(),
            dropping: None,
            drop_at: 0,
            carry: Vec::new(),
            toast: None,
            wink: None,
            hello: None,
            loud: 0,
            toasts_more: 0,
            game: false,
            awake: false,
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
    /// O ekranda buyuk pencere var ve ustunde siyah serit duruyor.
    pub strip: bool,
    /// O an cizilen ekranin sirasi; 0 = ana ekran
    pub at: usize,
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
            strip: false,
            at: 0,
            now: Instant::now(),
        }
    }

    /// Bugunun susu
    pub fn decor(&self) -> Option<crate::ui::decor::Kind> {
        let t = &self.state.clock;
        self.cfg.decor.kind(t.year as i32, t.month, t.day)
    }

    /// Dock ve alttaki cubuk kullanilmayinca saklansin mi?
    pub fn hides(&self) -> bool {
        match self.cfg.dock_hide {
            0 => self.state.auto_bar,
            n => n == 1,
        }
    }

    pub fn glass(&self) -> Glass {
        Glass { tint: self.cfg.tint, dye: crate::theme::vivid(self.cfg.accent), shadow: self.cfg.shadow, clear: self.cfg.clear, lens: self.cfg.lens, bezel: self.cfg.bezel, blur: self.cfg.blur, split: self.cfg.split, shine: self.cfg.shine, bold: false, adapt: self.cfg.adapt, color: self.cfg.color }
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
    /// Masaustu widget'lari
    Widgets,
    /// Arka planlar
    Walls,
    Settings,
    /// Pano gecmisi
    Clips,
    /// Yapay zekaya sor
    Ask,
    /// Dock stili ve fare oku
    Style,
    /// Ayrintili hava durumu
    Weather,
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
    /// Bu araligin gecmisini hazirla
    History(Span),
    /// Dosyayi klasorunde gosterir
    Reveal(String),
    /// Ayarlar'dan gelindiyse oraya doner, degilse kapatir
    Back,
    /// Kapanip inen yeni surumu acar
    Renew,
    /// Programi kapat. Once kibarca ister; `Proc::asked` ise zorla.
    EndApp(String),
    /// Aramadan uygulama ac.
    Launch(String),
    /// Bilgisayarda dosya ara.
    FindFiles(String),
    /// Yazilan her harfte: Windows'un dizininde ara
    SeekFiles(String),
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
    ToggleAwake,
    /// Mikrofonun seviyesi
    SetMic(f32),
    SetAppVolume(String, f32),
    ToggleAppMute(String),
    Screenshot,
    /// Butun pencereleri indir / geri getir
    ShowDesktop,
    /// Sag tik menusunden secilen satir
    MenuPick(usize),
    MenuClose,
    /// Dock'un boyu; `true` = birakildi, kaydet
    DockSize(f32, bool),
    /// Dock'taki ayracin menusu
    DockMenu,
    /// Dock gizlensin / gizlenmesin
    DockHide,
    OpenBin,
    BinMenu,
    /// Bu dosyalari cop kutusuna at
    Recycle(Vec<String>),
    /// Ayar panelinde kaydirici cekiliyor: ekranda goster, dosyaya yazma
    TrySetting(usize, usize, i32),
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
    /// Widget'i masaustune koy / kaldir
    ToggleWidget(WidgetKind),
    /// Surukleyip buraya birakti
    PlaceWidget(WidgetKind, (f32, f32)),
    WidgetMenu(WidgetKind),
    LockWidgets,
    /// Bugun icilen bardak
    SetWater(u8),
    SetDock(crate::config::Shape),
    SetArrow(&'static str),
    SetArrowSize(u32),
    /// Ayar paneli: sekme, satir, yeni deger
    Setting(usize, usize, i32),
    SettingsFile,
    ToggleBoot,
    EmptyBin,
    /// Bu kaydi calisilan pencereye yapistir
    PasteClip(usize),
    /// Bu resmin buyugunu hazirla: kayit, en ve boy (piksel)
    BigClip(usize, u32, u32),
    /// None = hepsini sil
    DropClip(Option<usize>),
    /// Ekrandan renk al
    PickColor,
    /// Ekrandan yer sectir ve soru penceresini onunla ac
    AskShot,
    /// Soruyu yolla
    AskSend(String),
    /// Servis degistir
    AskWith(&'static str),
    /// Anahtari sakla; bos = sil
    AskKey(String),
    /// Ekteki resmi cikar / konusmayi sil
    AskNoShot,
    AskClear,
    /// Buğu'nun sahnesini arka plan yap
    SetScene(usize),
    /// Galeride ara: aranan ve kacinci sayfa
    Browse(crate::gallery::Query, usize),
    /// Galerideki bu resmi favorilere ekle / cikar
    Like(usize),
    /// Arka plan yalnizca bu ekrana mi, hepsine mi?
    WallOne(bool),
    /// Hazir widget duzeni
    Layout(usize),
    /// Hazir duzenden once ne vardiysa geri getir
    LayoutBack,
    /// Galerideki bu resmi arka plan yap
    UseShot(usize),
    /// Dosya sectir: `true` = video
    PickWall(bool),
    /// Bizden onceki arka plana don
    OldWall,
    StopVideo,
    /// Dock'un ve adanin susu
    SetDecor(crate::ui::decor::Style),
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
