//! Windows katmani: ana dongu ve olaylarin parcalara dagitilmasi.

mod apps;
mod ask;
mod band;
mod clip;
mod desk;
mod game;
mod files;
mod gear;
mod genie;
mod grab;
mod image;
mod keys;
mod lens;
mod live;
mod media;
mod mixer;
mod net;
mod ocr;
mod past;
mod perf;
mod pointer;
mod privacy;
mod sampler;
mod screens;
mod setup;
mod shelf;
mod sky;
mod status;
mod taskbar;
mod thumb;
mod toast;
mod update;
mod util;
mod vitals;
mod walls;
mod window;
mod words;
mod worker;

use crate::config::{put_pin, Config, Pin};
use crate::gfx::{Backdrop, Rgba};
use crate::icons::Icon;
use crate::{lyrics, remind, weather};
use crate::state::*;
use crate::anim::Spring;
use crate::text::{Text, Weight};
use crate::theme::Look;
use crate::timer::{Kind, Timer};
use crate::ui::{self, Button, Edit, Go, Key, Walk};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime};
use util::*;
use window::{Event, Win};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Power::*;
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemServices::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const M_MEDIA: u32 = WM_APP + 1;
const M_VOLUME: u32 = WM_APP + 2;
const M_DEVICE: u32 = WM_APP + 3;
const M_NET: u32 = WM_APP + 4;
const M_WORKER: u32 = WM_APP + 5;
const M_SAMPLE: u32 = WM_APP + 6;
const M_BRIGHT: u32 = WM_APP + 7;
const M_APPBAR: u32 = WM_APP + 8;
const M_TRAY: u32 = WM_APP + 9;
const M_QUIT: u32 = WM_APP + 10;
const M_FRONT: u32 = WM_APP + 11;
const M_SKY: u32 = WM_APP + 12;
/// Adanin ustunde dosya surukleniyor; w: kac dosya, 0 = ayrildi
const M_DRAG: u32 = WM_APP + 13;
const M_DROP: u32 = WM_APP + 14;
const M_TOAST: u32 = WM_APP + 15;
const M_MIX: u32 = WM_APP + 16;
const M_MIC: u32 = WM_APP + 17;
const M_MIC_DEVICE: u32 = WM_APP + 18;
const M_GEAR: u32 = WM_APP + 19;
const M_PRIVACY: u32 = WM_APP + 20;
const M_WORDS: u32 = WM_APP + 21;
const M_READ: u32 = WM_APP + 22;
/// Dosya dock'un ustunde geziyor (w = 0: gitti); l = ekrandaki yeri
const M_CARRY: u32 = WM_APP + 23;
/// Dosya dock'a birakildi
const M_LAND: u32 = WM_APP + 24;

/// Bir pencere "pelerinden" cikti: baska masaustunden geldi ya da acilisi bitti.
const M_SCAN: u32 = WM_APP + 25;
/// Bir program acilamadi
const M_FAIL: u32 = WM_APP + 26;

/// Arka plan isi bitti
const M_WALL: u32 = WM_APP + 27;
/// Yapay zeka cevap verdi
const M_ANSWER: u32 = WM_APP + 28;

/// Bizim sahiplendigimiz bir tusa basildi (`keys::ALL` sirasi)
const M_KEYS: u32 = WM_APP + 29;
/// Camin arkasindan yeni goruntu geldi
const M_LENS: u32 = WM_APP + 30;
/// Cop kutusu dolmus ya da bosalmis olabilir
const M_BIN: u32 = WM_APP + 31;
/// Bir pencere kuculdu
const M_MINI: u32 = WM_APP + 32;
/// Bir uygulama gorev cubuguna isaret ya da ilerleme bildirdi
const M_MARK: u32 = WM_APP + 34;
/// Simgesinden cikan pencere yerine oturdu, simdi gercekten acilsin
const M_BACK: u32 = WM_APP + 33;
/// Panodan okunan kayit geldi
const M_CLIP: u32 = WM_APP + 35;
/// Kullanim gecmisi hazir
const M_HIST: u32 = WM_APP + 36;
const M_UPDATE: u32 = WM_APP + 37;
const M_FILES: u32 = WM_APP + 38;

const T_CLOCK: usize = 1;
const T_MEDIA: usize = 2;
const T_SCAN: usize = 3;
const T_REBUILD: usize = 4;
const T_PEEK: usize = 5;
const T_CARD: usize = 6;
/// Yeni surum var mi?
const T_UPDATE: usize = 28;
const UPDATE_FIRST: u32 = 90_000;
const UPDATE_EVERY: u32 = 6 * 3_600_000;
const UPDATE_LATER: u32 = 30 * 60_000;
const T_RELOAD: usize = 7;
const T_ALARM: usize = 8;
const T_TOAST: usize = 9;
const T_LINE: usize = 10;
const T_SONG: usize = 11;
const T_GEAR: usize = 12;
const T_TUCK: usize = 13;
const T_WARM: usize = 14;
const T_LIFT: usize = 15;
const T_BLINK: usize = 16;
const T_HELLO: usize = 17;
const T_VITALS: usize = 18;
const T_WINK: usize = 19;
const T_VIDEO: usize = 20;
const T_CLIP: usize = 21;
const T_PASTE: usize = 22;
const T_FIT: usize = 23;
const T_LOUD: usize = 24;
const T_GENIE: usize = 25;
/// Yeni pencerenin acilisi bitince gecisi kapatilir
const T_CALM: usize = 27;
/// Isiklar ve penguen
const T_PLAY: usize = 26;
/// Ses tusuyla cikan ada bu kadar sonra geri cekilir.
const LOUD_MS: u32 = 1700;

/// Dock icin ayrilan yere bu araliklarla yeniden bakilir (ms). Oturum yeni acildiysa
/// Windows'un cubugu yerini saniyeler sonra birakabilir.
const FIT_MS: [u32; 3] = [1500, 5000, 20_000];

/// Goz hareketi saniyede yaklasik 25 kare cizilir; ekran hizinda cizmenin faydasi yok, bedeli var.
const WINK_MS: u32 = 40;

/// Selam adada bu kadar durur.
const HELLO_MS: u32 = 5200;
/// Sistem widget'i bu kadar arayla tazelenir; bilgisayara dokunulmuyorsa seyreklesir.
const VITALS_MS: u32 = 2000;
const VITALS_IDLE: u32 = 15_000;

/// Dosya dock'ta bir uygulamanin ustunde bu kadar durunca penceresi one gelir (ms).
const LIFT_MS: u32 = 500;

/// Buyutulmus uygulama var mi diye bu aralikla bakilir (ms); Windows bunu haber vermiyor.
const TUCK_MS: u32 = 50;
/// Fareye ve klavyeye dokunulmazken pencere de buyutulmez: daha seyrek bakilir.
const TUCK_IDLE: u32 = 600;

/// Ondeki pencere kimildamasa da bu kadar turda bir hepsine bakilir.
const TUCK_FULL: u32 = 36;

/// Hatirlatma ertelenince (dakika)
const SNOOZE: i64 = 10;

/// Bir haber adada bu kadar ms durur; arkasinda bekleyen varsa daha kisa.
const TOAST_MS: u32 = 6500;
const TOAST_SHORT: u32 = 3500;
/// Hatirlatma en az bu kadar durur; bilgisayar basinda kimse yoksa donene kadar bekler.
const TOAST_STAY: u32 = 15_000;

/// Sarki degisince hemen sorma: hizli hizli geciliyor olabilir.
const SONG_WAIT: u32 = 700;
/// Bellekte tutulan sarki sozu sayisi
const SONGS: usize = 30;
/// Bir sarkinin sozu en cok bu kadar kez sorulur.
const SONG_TRIES: u32 = 4;

/// Kulaklik baglaninca sarji hemen belli olmaz; bagliyken arada bir yeniden okunur.
const GEAR_WAIT: u32 = 3500;
const GEAR_RETRY: u32 = 8000;
const GEAR_EVERY: u32 = 5 * 60_000;
const GEAR_LOW: u8 = 20;
/// Ayni uygulama icin mikrofon haberi en sik
const PRIVACY_EVERY: Duration = Duration::from_secs(5 * 60);

const SKY_EVERY: Duration = Duration::from_secs(30 * 60);
const SKY_RETRY: Duration = Duration::from_secs(3 * 60);
/// Bundan eski hava durumu gosterilmez.
const SKY_OLD: Duration = Duration::from_secs(3 * 60 * 60);

const FONTS: [&str; 6] = ["segoeui.ttf", "seguisym.ttf", "YuGothM.ttc", "malgun.ttf", "msyh.ttc", "seguiemj.ttf"];

/// Duvar kagidi okunana kadar camin arkasi
fn plain(w: u32, h: u32) -> Backdrop {
    Backdrop::plain(w, h, Rgba(40, 36, 56, 1.0))
}

/// Tema degisirken eski renkten yeniye yumusak gecis.
struct Fade {
    from: Look,
    to: Look,
    t: Spring,
    /// Son adimdan beri gecen sure
    since: f32,
}

/// Renk degisince butun camlar bastan cizilir; saniyede 30 adim goze ayni gorunur, isi cok azaltir.
const FADE_STEP: f32 = 1.0 / 30.0;

struct App {
    ctx: Ctx,
    text: Text,
    wins: Vec<Win>,
    core: HWND,
    scrs: screens::Screens,
    /// Ust bar, ada ve kisayolla acilan panellerin ekrani
    home: usize,
    tracker: apps::Tracker,
    asked_icons: HashSet<String>,
    media: media::Link,
    audio: Option<status::Audio>,
    jobs: Sender<worker::Job>,
    done: Receiver<worker::Done>,
    sampler: Option<sampler::Sampler>,
    bright: Option<worker::Brightness>,
    /// Kibarca kapanmasi istenen programlar.
    asked: HashSet<String>,
    bars: Vec<taskbar::AppBar>,
    /// `FIT_MS` sirasinda gelinen yer
    fits: usize,
    config_file: PathBuf,
    /// Ayar dosyasi okunamadi: uzerine yazip kullanicinin ayarlarini silme.
    config_lost: bool,
    /// Baska programin elindeki kisayollar
    bad_keys: Vec<String>,
    tray_hook: HWINEVENTHOOK,
    /// Kurulu taramanin ve en gec istenenin zamani
    scan_due: Option<Instant>,
    scan_last: Option<Instant>,
    /// Son bakista ondeki pencerenin hali ve o gunden beri atlanan tur
    shape: (isize, [i32; 4], bool),
    skipped: u32,
    /// Ses cubuktan ya da adadan degistirildi: serit gosterilsin.
    loud: bool,
    /// Ertelenen hatirlatmalar: (not, dakika)
    snoozed: Vec<(String, i64)>,
    wallpaper_time: Option<SystemTime>,
    /// Butun ekranlarda tam ekran bir sey var; Buğu hic gorunmuyor.
    hidden: bool,
    /// En az bir ekranda oyun ya da tam ekran video var.
    busy: bool,
    /// Hicbir ekranin ustu bos degil: ust bar ve ada kalkti.
    tuck: bool,
    /// Asil gorev cubugu gecici olarak gosteriliyor.
    peek: bool,
    /// Asil gorev cubugu acikken kac kontroldur baska yerde calisiliyor.
    away: u32,
    last: Option<Instant>,
    fade: Option<Fade>,
    /// Onizleme karti: farenin ustunde durdugu uygulama, fare kartin icinde mi,
    /// ve tiklandigi icin yeniden acilmamasi gereken uygulama.
    card_want: Option<(String, f32)>,
    card_scr: usize,
    card_in: bool,
    card_off: Option<String>,
    /// Ustunde dosya bekletilen uygulama
    lift: Option<String>,
    thumbs: Vec<thumb::Thumb>,
    sky: (Sender<sky::Out>, Receiver<sky::Out>),
    sky_busy: bool,
    /// Son deneme ve son basarili cevap
    sky_try: Option<Instant>,
    sky_ok: Option<Instant>,
    find_seq: u32,
    /// Siradaki haberler, son verilen numara, oyun sirasinda gelip gosterilmeyen bildirimler
    toasts: VecDeque<Toast>,
    toast_id: u64,
    missed: u32,
    notes: (Sender<toast::Out>, Receiver<toast::Out>),
    note_link: Option<toast::Link>,
    /// Bildirimler menuden acildi: sonucu soyle.
    tell_access: bool,
    /// Oyun modu kendiliginden acildi; oyun kapaninca kapanir.
    game_auto: bool,
    mixer: Option<mixer::Mixer>,
    /// Uygulama sesi en son ne zaman bizden degisti
    mix_at: Option<Instant>,
    /// Hatirlatmalarin en son bakildigi dakika
    last_min: i64,
    /// Alt ile tasima ve mikrofon takibi; kapaliyken is parcaciklari da yoktur.
    grab: Option<grab::Grab>,
    keys: Option<keys::Keys>,
    menu_for: Option<MenuFor>,
    band: Option<band::Band>,
    /// Gorev cubugu cagrilarini bize yollamasi soylenen pencereler
    announced: Vec<isize>,
    /// Bildirim merkezinde bekleyenler ve bunlardan uygulamasi one gelince gorulmus sayilanlar
    waiting: Vec<toast::Pending>,
    seen_notes: HashSet<u32>,
    /// Merkezde Buğu'dan once birikenler sayilmaz; ilk liste gelince true olur.
    notes_known: bool,
    menu_windows: Vec<isize>,
    /// Menu acilmadan once ondeki pencere
    menu_was: HWND,
    lens: Option<lens::Lens>,
    /// Hangi ekranlarin duvar kagidi ekrandan okunacak? Windows'un bildigi resim hareketli duvar kagidi
    /// programlarinin altinda kalir; gorunen odur.
    wall_want: Vec<usize>,
    /// Genis ekranin parca parca gelen duvar kagidi: ekran, resim ve gelen dilimler
    wall_part: Vec<(usize, tiny_skia::Pixmap, u32)>,
    /// Okuyucu kac kez coktu?
    lens_fails: u8,
    /// Ses tusuna basildi: ada cekilmis olsa da seviyeyi gostersin
    level: bool,
    /// Panelin acildigi an; odak oturana kadar gelen eski haberler onu kapatmasin
    opened: Option<Instant>,
    privacy: Option<privacy::Watch>,
    /// Ilk tarama haber vermez; sonra her uygulama icin son haber zamani.
    privacy_seen: Option<HashMap<String, Instant>>,
    /// Kulaklik: ilk bakis sessiz, kac deneme kaldi, az sarj soylendi mi
    gear_quiet: bool,
    gear_tries: u8,
    gear_low: bool,
    words: (Sender<words::Found>, Receiver<words::Found>),
    /// Calan sarkinin anahtari, sorulmakta olan var mi, daha once bulunanlar
    song: String,
    song_busy: bool,
    songs: VecDeque<words::Found>,
    /// Sozler hangi sureyle soruldu; NaN = daha sorulmadi
    song_dur: f64,
    song_tries: u32,
    /// En son cizilen satir
    song_line: Option<usize>,
    read: (Sender<ocr::Out>, Receiver<ocr::Out>),
    shell_msg: u32,
    explorer_msg: u32,
    meter: vitals::Meter,
    /// Goz kirpma sayaci kurulu mu?
    blinking: bool,
    winks: u32,
    walls: (Sender<walls::Out>, Receiver<walls::Out>),
    video: Option<live::Video>,
    /// Ekran kilitli
    locked: bool,
    measuring: bool,
    answers: (Sender<(u32, Result<String, String>)>, Receiver<(u32, Result<String, String>)>),
    ask_seq: u32,
    /// Pano dinleniyor mu, ve yapistirilacak pencere
    clip_on: bool,
    /// Kullanim gecmisini yazan is parcacigi
    past: Option<Sender<()>>,
    hist: (Sender<crate::state::Hist>, Receiver<crate::state::Hist>),
    clip_in: (Sender<crate::state::Kept>, Receiver<crate::state::Kept>),
    clip_big: (Sender<(u64, tiny_skia::Pixmap)>, Receiver<(u64, tiny_skia::Pixmap)>),
    /// Yapistirmak icin pencerenin one gelmesi kac kez beklendi
    paste_tries: u32,
    /// Isiklar en son ne zaman ilerledi
    played: Instant,
    paste_to: HWND,
    /// Windows'a verilmis fare oku: stil, renk ve boy
    arrow: Option<(String, Rgba, u32)>,
    /// Hazir duzenden onceki widget'lar
    old_board: Vec<Widget>,
    update: (Sender<update::Out>, Receiver<update::Out>),
    /// Arama kutusu acikken dosya arayan
    files: Option<files::Finder>,
    /// Haberi verilmis yeni surum
    told: String,
    quit: bool,
}

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let exe = std::env::current_exe().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    if let Some(install) = setup::wanted(&exe, &args[1.min(args.len())..]) {
        return setup::main(install, &args[1..]);
    }
    match args.get(1).map(String::as_str) {
        Some("--bekci") => return taskbar::guard(args.get(2).and_then(|p| p.parse().ok()).unwrap_or(0)),
        Some("--video") => {
            let pid = args.get(3).and_then(|p| p.parse().ok()).unwrap_or(0);
            std::process::exit(live::main(args.get(2).map_or("", String::as_str), pid));
        }
        Some("--mercek") => {
            unsafe {
                let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            }
            return lens::main();
        }
        Some("--geri-al") => return taskbar::undo_all(),
        _ => {}
    }
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Yenilenirken onceki kopyanin kapanmasi beklenir.
        let fresh = args.get(1).is_some_and(|a| a == "--yeni");
        let mut tries = 0;
        let _m = loop {
            let m = CreateMutexW(None, false, w!("BuguTekKopya"));
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break m;
            }
            if let Ok(m) = m {
                let _ = CloseHandle(m);
            }
            tries += 1;
            if !fresh {
                return already_running();
            }
            if tries > 150 {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        if fresh {
            // Onceki kopyanin bekcisi de isini bitirsin; gorev cubugunu bizden sonra geri getirmesin.
            std::thread::sleep(Duration::from_millis(700));
        } else if update::renew() {
            return;
        }
        // Surukle birak icin OLE gerekir; ayni zamanda COM'u da kurar.
        let _ = OleInitialize(None);
    }
    // Gecen sefer yarim kalan bir oyun modu varsa guc ayarini duzelt.
    game::restore();
    pointer::restore();
    genie::restore();
    // Hata olursa sebebi dosyaya yaz ve gorev cubugunu her durumda geri getir.
    let log = data_dir().join("hata.txt");
    std::panic::set_hook(Box::new(move |i| {
        let _ = std::fs::write(&log, format!("Buğu {}\n{i}\n", env!("CARGO_PKG_VERSION")));
        taskbar::restore();
        game::restore();
        pointer::restore();
    }));
    let ok = std::panic::catch_unwind(run);
    genie::calm(&[]);
    genie::restore();
    band::restore();
    apps::drop_tops();
    taskbar::restore();
    game::restore();
    pointer::restore();
    if !matches!(ok, Ok(Ok(()))) {
        let m = format!("Buğu beklenmedik şekilde kapandı. Görev çubuğun geri getirildi.\n\nAyrıntı: {}", data_dir().join("hata.txt").display());
        unsafe { MessageBoxW(None, &HSTRING::from(&*crate::lang::tr(&m)), w!("Buğu"), MB_ICONERROR) };
    } else if RENEW.load(std::sync::atomic::Ordering::Relaxed) && !update::renew() {
        // Yerine konamadi; en azindan bu surum geri gelsin.
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg("--yeni").spawn();
        }
    }
}

/// Kapaninca yeni surum acilsin mi?
static RENEW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn already_running() {
    unsafe {
        crate::lang::set(util::chosen());
        let t = HSTRING::from(&*crate::lang::tr("Buğu zaten çalışıyor. Kapatılsın mı?"));
        if MessageBoxW(None, &t, w!("Buğu"), MB_YESNO | MB_ICONQUESTION) == IDYES {
            if let Ok(h) = FindWindowW(w!("BuguPencere"), w!("BuguMerkez")) {
                let _ = PostMessageW(Some(h), M_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }
}

fn liked_file() -> PathBuf {
    data_dir().join("favoriler.txt")
}

/// Arka planin en son hangi saat ya da gun icin degistigi
fn turn_file() -> PathBuf {
    data_dir().join("degisim.txt")
}

fn board_file() -> PathBuf {
    data_dir().join("widgetlar.txt")
}

fn notes_file() -> PathBuf {
    data_dir().join("notlar.txt")
}

/// Ayar dosyasinin yazisi. Dosya yoksa bos; var ama okunamiyor ya da bozuksa None.
fn read_config(file: &PathBuf) -> Option<String> {
    for n in 0..6 {
        if n > 0 {
            // Duzenleyici ya da yedekleme programi o an tutuyor olabilir.
            std::thread::sleep(Duration::from_millis(60));
        }
        match std::fs::read(file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(String::new()),
            Ok(b) if b.is_empty() || b.contains(&b'=') => return Some(String::from_utf8_lossy(&b).into_owned()),
            _ => {}
        }
    }
    None
}

/// Once yan dosyaya yazar, diske indigini bekler, sonra yerine koyar: elektrik gitse de yarim kalmaz.
fn save_file(file: &PathBuf, text: &str) -> bool {
    use std::io::Write;
    let tmp = file.with_extension("yeni");
    let ok = std::fs::File::create(&tmp).and_then(|mut f| f.write_all(text.replace('\n', "\r\n").as_bytes()).and_then(|_| f.sync_all())).is_ok();
    ok && std::fs::rename(&tmp, file).is_ok()
}

fn save_config(file: &PathBuf, c: &Config) {
    let old = read_config(file).unwrap_or_default();
    if save_file(file, &c.render_over(&old)) && old.contains('=') {
        let _ = std::fs::write(file.with_extension("yedek"), old);
    }
}

unsafe extern "system" fn tray_event(_: HWINEVENTHOOK, _: u32, h: HWND, obj: i32, _: i32, _: u32, _: u32) {
    if obj == 0 {
        window::push(Event { hwnd: h, msg: M_TRAY, w: 0, l: 0 });
    }
}

unsafe extern "system" fn cloak_event(_: HWINEVENTHOOK, _: u32, h: HWND, obj: i32, child: i32, _: u32, _: u32) {
    if obj == 0 && child == 0 && GetAncestor(h, GA_ROOT) == h {
        window::push(Event { hwnd: h, msg: M_SCAN, w: 0, l: 0 });
    }
}

unsafe extern "system" fn mini_event(_: HWINEVENTHOOK, _: u32, h: HWND, obj: i32, _: i32, _: u32, _: u32) {
    if obj == 0 {
        window::push(Event { hwnd: h, msg: M_MINI, w: 0, l: 0 });
    }
}

/// Baska bir pencere one geldi. Kabuk bildirimi gelmese de dock guncel kalir.
unsafe extern "system" fn front_event(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
    window::push(Event { hwnd: h, msg: M_FRONT, w: 0, l: 0 });
}

fn run() -> windows::core::Result<()> {
    window::register_class();
    let core = window::create(WS_EX_TOOLWINDOW, (0, 0))?;
    unsafe {
        let _ = SetWindowTextW(core, w!("BuguMerkez"));
    }
    let ui_ = Target::new(core);
    let config_file = data_dir().join("ayarlar.ini");
    let mut backup = false;
    let (src, config_lost) = match read_config(&config_file) {
        Some(s) => (s, false),
        // Dosya bozulmus: bir onceki hali duruyorsa ona don.
        None => match std::fs::read_to_string(config_file.with_extension("yedek")) {
            Ok(s) if s.contains('=') => {
                backup = true;
                (s, false)
            }
            _ => (String::new(), true),
        },
    };
    let mut cfg = Config::parse(&src);
    // Ilk acilista Windows'un dili Azericeyse Buğu da oyle baslar.
    if src.is_empty() {
        cfg.lang = util::language();
    }
    crate::lang::set(cfg.lang);
    if cfg.pins.is_none() {
        cfg.pins = Some(apps::import_pins());
        if !config_lost {
            save_config(&config_file, &cfg);
        }
    } else if apps::keep_pins(cfg.pins.as_mut().unwrap()) | Config::outdated(&src) | backup {
        // Eski surumun dosyasi: ayarlarin durur, yeni satirlar eklenir.
        save_config(&config_file, &cfg);
    }
    worker::tell(ui_, M_FAIL);
    let (jobs, done) = worker::start(ui_, M_WORKER);
    let mut scrs = screens::Screens::read(plain).ok_or_else(|| windows::core::Error::from(E_FAIL))?;
    let fonts = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
    let fonts: Vec<String> = FONTS.iter().map(|f| format!("{fonts}{f}")).collect();
    let fonts: Vec<&str> = fonts.iter().map(String::as_str).collect();
    let msgs = status::Msgs { volume: M_VOLUME, device: M_DEVICE, mic: M_MIC, mic_device: M_MIC_DEVICE, gear: M_GEAR };
    let audio = status::Audio::new(ui_, msgs);
    let state = State {
        battery: status::battery(),
        volume: audio.as_ref().and_then(|a| a.get()),
        mic_off: audio.as_ref().is_some_and(|a| a.mic_off()),
        mic: audio.as_ref().and_then(|a| a.mic_level()),
        net: status::net(),
        radios: status::radios(),
        auto_bar: taskbar::auto(),
        dark: status::dark(),
        user: status::user(),
        liked: std::fs::read_to_string(liked_file()).map(|s| crate::gallery::parse(&s)).unwrap_or_default(),
        board: std::fs::read_to_string(board_file()).map(|s| Board::parse(&s)).unwrap_or_default(),
        notes: std::fs::read(notes_file()).map(|b| Notes::parse(&String::from_utf8_lossy(&b))).unwrap_or_default(),
        ..Default::default()
    };
    let mut ctx = Ctx { cfg, state, back: plain(8, 8), screen: (1.0, 1.0), scale: 1.0, fit: 1.0, low: false, strip: false, at: 0, now: Instant::now() };
    scrs.load(&mut ctx);
    let mut app = App {
        ctx,
        text: Text::new(&fonts, map_file),
        wins: Vec::new(),
        core,
        scrs,
        home: 0,
        tracker: Default::default(),
        asked_icons: HashSet::new(),
        media: media::start(ui_, M_MEDIA),
        audio,
        jobs,
        done,
        sampler: None,
        bright: None,
        asked: HashSet::new(),
        bars: Vec::new(),
        fits: 0,
        config_file,
        config_lost,
        bad_keys: Vec::new(),
        tray_hook: HWINEVENTHOOK::default(),
        scan_due: None,
        scan_last: None,
        shape: Default::default(),
        skipped: 0,
        loud: false,
        snoozed: Vec::new(),
        wallpaper_time: None,
        hidden: false,
        busy: false,
        tuck: false,
        peek: false,
        away: 0,
        last: None,
        fade: None,
        card_want: None,
        card_scr: 0,
        card_in: false,
        card_off: None,
        lift: None,
        thumbs: Vec::new(),
        sky: std::sync::mpsc::channel(),
        sky_busy: false,
        sky_try: None,
        sky_ok: None,
        find_seq: 0,
        toasts: VecDeque::new(),
        toast_id: 0,
        missed: 0,
        notes: std::sync::mpsc::channel(),
        note_link: None,
        tell_access: false,
        game_auto: false,
        mixer: None,
        mix_at: None,
        last_min: 0,
        grab: None,
        keys: None,
        menu_for: None,
        band: None,
        announced: Vec::new(),
        waiting: Vec::new(),
        seen_notes: HashSet::new(),
        notes_known: false,
        menu_windows: Vec::new(),
        menu_was: HWND::default(),
        lens: None,
        wall_want: Vec::new(),
        wall_part: Vec::new(),
        lens_fails: 0,
        level: false,
        opened: None,
        privacy: None,
        privacy_seen: None,
        gear_quiet: true,
        gear_tries: 1,
        gear_low: false,
        words: std::sync::mpsc::channel(),
        song: String::new(),
        song_busy: false,
        songs: VecDeque::new(),
        song_dur: f64::NAN,
        song_tries: 0,
        song_line: None,
        read: std::sync::mpsc::channel(),
        shell_msg: unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) },
        explorer_msg: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
        meter: Default::default(),
        blinking: false,
        winks: 0,
        walls: std::sync::mpsc::channel(),
        video: None,
        locked: false,
        measuring: false,
        answers: std::sync::mpsc::channel(),
        ask_seq: 0,
        clip_on: false,
        past: None,
        hist: std::sync::mpsc::channel(),
        clip_in: std::sync::mpsc::channel(),
        clip_big: std::sync::mpsc::channel(),
        paste_tries: 0,
        played: Instant::now(),
        paste_to: HWND::default(),
        arrow: None,
        old_board: Vec::new(),
        update: std::sync::mpsc::channel(),
        files: None,
        told: String::new(),
        quit: false,
    };
    unsafe {
        let _ = RegisterShellHookWindow(core);
        // Kilit acilinca ada selam versin.
        let _ = WTSRegisterSessionNotification(core, NOTIFY_FOR_THIS_SESSION);
        for g in [&GUID_BATTERY_PERCENTAGE_REMAINING, &GUID_ACDC_POWER_SOURCE] {
            let _ = RegisterPowerSettingNotification(HANDLE(core.0), g, DEVICE_NOTIFY_WINDOW_HANDLE);
        }
    }
    status::watch_net(ui_, M_NET);
    app.hotkeys();
    app.last_min = app.reminded();
    app.tick_clock();
    app.scan();
    app.wallpaper();
    taskbar::spawn_guard();
    app.watch_tray();
    let (front, cloak, mini) = unsafe {
        let out = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        (
            SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(front_event), 0, 0, out),
            SetWinEventHook(EVENT_OBJECT_UNCLOAKED, EVENT_OBJECT_UNCLOAKED, None, Some(cloak_event), 0, 0, out),
            SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZESTART, None, Some(mini_event), 0, 0, out),
        )
    };
    app.listen_clips();
    app.past = app.ctx.cfg.past.then(past::start);
    app.play_tick();
    app.set_arrow();
    app.load_shelf();
    app.build();
    app.watch_toasts();
    app.helpers();
    app.later(T_GEAR, 1500);
    app.later(T_WARM, 6000);
    app.later(T_HELLO, 1800);
    app.later(T_VIDEO, 2500);
    app.later(T_UPDATE, UPDATE_FIRST);
    if update::tidy() {
        setup::note_version();
        app.say(Toast::new("Buğu", format!("Güncellendim: {}", update::NOW), "Neler değişti, görmek için tıkla", Icon::Sparkle).on_click(Action::Open(update::PAGE.into())));
    }
    if app.config_lost {
        app.say(Toast::new("Buğu", "Ayar dosyan okunamadı", "Varsayılanlarla açıldım, dosyana dokunmadım", Icon::Bell));
    }
    if backup {
        app.say(Toast::new("Buğu", "Ayar dosyan bozulmuştu", "Son sağlam haline döndüm", Icon::Bell));
    }
    let r = app.pump();
    app.flush_notes();
    unsafe {
        let _ = UnhookWinEvent(app.tray_hook);
        let _ = UnhookWinEvent(front);
        let _ = UnhookWinEvent(cloak);
        let _ = UnhookWinEvent(mini);
        let _ = DeregisterShellHookWindow(core);
    }
    if app.past.take().is_some() {
        past::save();
    }
    (app.grab, app.keys, app.privacy, app.video) = (None, None, None, None);
    app.lens = None;
    app.band = None;
    app.bars.clear();
    app.wins.clear();
    r
}

impl App {
    fn pump(&mut self) -> windows::core::Result<()> {
        let watch = unsafe {
            FindFirstChangeNotificationW(
                &HSTRING::from(data_dir().as_os_str()),
                false,
                FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME,
            )
            .ok()
        };
        let mut msg = MSG::default();
        loop {
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        return Ok(());
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            for e in window::events() {
                self.handle(e);
            }
            if self.quit {
                return Ok(());
            }
            if self.frame() {
                self.wait_frame();
                continue;
            }
            if window::pending() {
                continue;
            }
            // Hareket yok: bir olay gelene kadar uyu. Bu sirada islemci kullanimi sifirdir.
            self.last = None;
            let handles: Vec<HANDLE> = watch.into_iter().collect();
            let r = unsafe {
                MsgWaitForMultipleObjectsEx(Some(&handles), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE)
            };
            if !handles.is_empty() && r == WAIT_OBJECT_0 {
                unsafe {
                    let _ = FindNextChangeNotification(handles[0]);
                }
                // Duzenleyiciler dosyayi iki adimda yazar; yarim okumayalim.
                self.later(T_RELOAD, 60);
            }
        }
    }

    /// Hareket suruyorsa true.
    fn frame(&mut self) -> bool {
        let now = Instant::now();
        let dt = self.last.map_or(1.0 / 60.0, |l| (now - l).as_secs_f32()).min(0.05);
        self.last = Some(now);
        self.ctx.now = now;
        if self.hidden {
            return false;
        }
        let mut moving = false;
        if let Some(f) = &mut self.fade {
            f.since += dt;
            moving = true;
            if f.since >= FADE_STEP {
                moving = f.t.step(f.since * self.ctx.cfg.speed);
                f.since = 0.0;
                Look::mix(f.from, f.to, f.t.x).put(&mut self.ctx.cfg);
                if !moving {
                    f.to.put(&mut self.ctx.cfg);
                    self.fade = None;
                }
                self.wins.iter_mut().for_each(|w| w.dirty = true);
            }
        }
        let at = self.scrs.at;
        for n in 0..self.wins.len() {
            if self.wins[n].panel.is_some() || self.wins[n].card || self.wins[n].menu || self.wins[n].away {
                continue;
            }
            self.scrs.enter(&mut self.ctx, self.wins[n].scr);
            self.scrs.squeeze(&mut self.ctx, &*self.wins[n].surf);
            // Saklanan dock uygulamanin ustune cikar: tam cikarken arkasindaki okunur, cam onu kirar.
            let w = &self.wins[n];
            let behind = match (w.surf.risen(&self.ctx), &w.behind) {
                (Some(true), None) => self.behind(w.surf.bounds(&self.ctx)),
                (Some(false), Some(_)) => None,
                _ => continue,
            };
            (self.wins[n].behind, self.wins[n].dirty) = (behind, true);
        }
        self.hide_new(None);
        for w in &mut self.wins {
            self.scrs.enter(&mut self.ctx, w.scr);
            self.scrs.squeeze(&mut self.ctx, &*w.surf);
            // Panel kendi arkasini gosterir, digerleri duvar kagidini.
            if let Some(b) = &mut w.behind {
                std::mem::swap(&mut self.ctx.back, b);
            }
            moving |= w.frame(&self.ctx, self.scrs.origin(), &mut self.text, dt);
            if let Some(b) = &mut w.behind {
                std::mem::swap(&mut self.ctx.back, b);
            }
        }
        self.place_thumbs();
        self.scrs.enter(&mut self.ctx, at);
        self.look_behind();
        if self.menu_for.is_some() && !self.wins.iter().any(|w| w.menu && !w.closing()) {
            // Pencereler yeniden kuruldu ya da oyun acildi: menu yarim kalmasin.
            (self.menu_for, self.ctx.state.menu) = (None, None);
        }
        let before = self.wins.len();
        self.wins.retain(|w| !w.closed());
        if !self.thumbs.is_empty() && !self.wins.iter().any(|w| w.card) {
            self.thumbs.clear();
        }
        if self.wins.len() != before && !self.wins.iter().any(|w| w.panel.is_some()) {
            self.panel_gone();
        }
        moving
    }

    /// Pencerelerimizi, ekrana cikmadan once goruntu okuyucuya bildirir.
    fn hide_new(&mut self, extra: Option<HWND>) {
        if let Some(l) = &mut self.lens {
            l.hide(self.wins.iter().map(|w| w.hwnd).chain(extra).map(|h| h.0 as isize).collect());
        }
    }

    /// Gorunen camlarin yerini goruntu okuyucuya bildirir.
    fn look_behind(&mut self) {
        if !self.ctx.cfg.live || self.locked {
            self.wall_want.clear();
            if self.lens.take().is_some() {
                for w in self.wins.iter_mut().filter(|w| w.panel.is_none() && !w.card && !w.menu) {
                    (w.behind, w.dirty) = (None, true);
                }
            }
            return;
        }
        // Arkasi hep duvar kagidi olan camda canli goruntu kalmasin: bir daha yenilenmez, donup kalirdi.
        for w in self.wins.iter_mut().filter(|w| w.behind.is_some() && w.bare()) {
            if self.scrs.list.get(w.scr).is_some_and(|s| s.strip) {
                (w.behind, w.dirty) = (None, true);
            }
        }
        let (ctx, list) = (&self.ctx, &self.scrs.list);
        let mut want: Vec<lens::Want> = self
            .wins
            .iter()
            .filter(|w| w.surf.risen(ctx) != Some(false))
            .filter_map(|w| {
                let s = list.get(w.scr)?;
                // Widget'larin ve seridin arkasinda yalnizca duvar kagidi vardir. Windows'taki resme guvenilmez:
                // hareketli duvar kagidi programlari onun ustune kendi penceresini koyar.
                let slow = w.widget.is_some();
                if s.strip && w.bare() {
                    // Seridin arkasi hep duvar kagididir, o elimizde.
                    return None;
                }
                Some(lens::Want { id: w.hwnd.0 as isize, rect: w.glass()?, screen: s.rect, slow })
            })
            .collect();
        let cut = lens::slice();
        for n in &self.wall_want {
            let Some(s) = list.get(*n).map(|s| s.rect) else { continue };
            // Dilim no'su kimligin icindedir.
            for k in 0..(s.right - s.left + cut - 1) / cut {
                let left = s.left + k * cut;
                want.push(lens::Want { id: -1 - (*n as isize * 16 + k as isize), rect: RECT { left, right: (left + cut).min(s.right), ..s }, screen: s, slow: true });
            }
        }
        if let Some(crashed) = self.lens.as_mut().and_then(|l| l.ended()) {
            self.lens = None;
            self.lens_fails += crashed as u8;
        }
        if self.lens.is_none() && !want.is_empty() && self.lens_fails < lens::TRIES {
            self.lens = lens::start(Target::new(self.core), M_LENS);
        }
        if let Some(l) = &mut self.lens {
            l.watch(want, self.wins.iter().map(|w| w.hwnd.0 as isize).collect());
        }
    }

    /// Okunan goruntuler camlarin arkasina konur.
    fn lens_came(&mut self) {
        let Some(l) = &self.lens else { return };
        let mut again = false;
        let hue = self.ctx.back.hue;
        let all = l.take();
        for (id, (map, cell, at)) in all {
            if id < 0 {
                let (n, k) = ((-1 - id) as usize / 16, (-1 - id) as usize % 16);
                if cell == Backdrop::CELL && self.wall_want.contains(&n) {
                    self.wall_slice(n, k, map, at);
                }
                continue;
            }
            let Some(n) = self.wins.iter().position(|w| w.hwnd.0 as isize == id) else { continue };
            self.scrs.enter(&mut self.ctx, self.wins[n].scr);
            let w = &mut self.wins[n];
            // Pencere buyutulmeden once okunan kare gec gelebilir. Bir daha yenilenmedigi icin camda kalirdi.
            let late = w.bare() && self.scrs.list.get(w.scr).is_some_and(|s| s.strip);
            if late || w.surf.risen(&self.ctx) == Some(false) {
                continue;
            }
            let s = self.scrs.origin();
            if w.mirrored(&map, cell, (s.0 + at.0 as i32, s.1 + at.1 as i32)) {
                again = true;
                continue;
            }
            let mut b = Backdrop::part(map, cell, at, hue);
            b.live = true;
            (w.behind, w.relit) = (Some(b), true);
        }
        if let Some(l) = self.lens.as_mut().filter(|_| again) {
            l.again();
        }
        self.scrs.fit(&mut self.ctx);
    }

    /// Duvar kagidinin `k`. dilimi geldi; hepsi tamamlaninca kullanilir.
    fn wall_slice(&mut self, n: usize, k: usize, map: tiny_skia::Pixmap, at: (f32, f32)) {
        let Some(s) = self.scrs.list.get(n).map(|s| s.rect) else { return };
        let c = Backdrop::CELL as i32;
        let (w, h) = (((s.right - s.left) / c) as u32, ((s.bottom - s.top) / c) as u32);
        self.wall_part.retain(|p| p.0 != n || (p.1.width(), p.1.height()) == (w, h));
        if !self.wall_part.iter().any(|p| p.0 == n) {
            let Some(m) = tiny_skia::Pixmap::new(w, h) else { return };
            self.wall_part.push((n, m, 0));
        }
        let Some(i) = self.wall_part.iter().position(|p| p.0 == n) else { return };
        let p = &mut self.wall_part[i];
        let (x, y) = (at.0 as usize / c as usize, at.1 as usize / c as usize);
        let row = map.width() as usize * 4;
        for (j, r) in map.data().chunks_exact(row).enumerate().take((h as usize).saturating_sub(y)) {
            let from = ((y + j) * w as usize + x) * 4;
            let len = row.min((w as usize).saturating_sub(x) * 4);
            p.1.data_mut()[from..from + len].copy_from_slice(&r[..len]);
        }
        p.2 |= 1 << k;
        let all = (s.right - s.left + lens::slice() - 1) / lens::slice();
        if p.2 == (1 << all) - 1 {
            let (_, m, _) = self.wall_part.remove(i);
            self.wall_want.retain(|w| *w != n);
            self.wall_came(n, Backdrop::new(m));
        }
    }

    /// `n`. ekranin duvar kagidi geldi.
    fn wall_came(&mut self, n: usize, b: Backdrop) {
        self.scrs.set_back(&mut self.ctx, n, b);
        self.wins.iter_mut().filter(|w| w.scr == n).for_each(|w| w.dirty = true);
        let mut c = self.ctx.cfg.clone();
        self.wallpaper_look(&mut c);
        if c != self.ctx.cfg {
            self.change(|_| {});
        }
    }

    fn wait_frame(&self) {
        let start = self.last.unwrap_or_else(Instant::now);
        let t = Instant::now();
        let ok = unsafe { DwmFlush().is_ok() };
        // Ekran kapaliyken DwmFlush beklemeden donebilir; islemciyi bosuna dondurmeyelim.
        let min = if self.ctx.cfg.max_fps > 0 {
            Duration::from_secs_f32(1.0 / self.ctx.cfg.max_fps as f32)
        } else if !ok || t.elapsed() < Duration::from_micros(300) {
            Duration::from_micros(6900)
        } else {
            Duration::ZERO
        };
        if let Some(left) = min.checked_sub(start.elapsed()) {
            std::thread::sleep(left);
        }
    }

    // ---- kurulum ----

    fn build(&mut self) {
        self.flush_notes();
        self.bars.clear();
        // Ayar panelinden dock'u kapatinca panelin kendisi de kapanmasin.
        let keep: Vec<Win> = std::mem::take(&mut self.wins).into_iter().filter(|w| w.panel == Some(Panel::Settings) && !w.closing()).collect();
        self.drop_card();
        self.panel_gone();
        for s in &mut self.scrs.list {
            (s.full, s.tuck, s.strip) = (false, false, false);
        }
        self.scrs.fit(&mut self.ctx);
        // Dock, durum cubugu ve istenirse ada her ekranda durur; digerleri tektir, yerlerini `place` secer.
        for n in (0..self.scrs.list.len()).rev() {
            self.scrs.enter(&mut self.ctx, n);
            let parts = if n == 0 { ui::all(&self.ctx) } else { ui::beside(&self.ctx) };
            // Not kutusunun ekrani bellidir, sonra eklenir.
            for s in parts.into_iter().filter(|s| s.floating(&self.ctx).is_none()) {
                if let Ok(mut w) = Win::new(s, None, &self.ctx, self.scrs.origin()) {
                    (w.scr, w.base) = (n, n);
                    self.wins.push(w);
                }
            }
        }
        if self.ctx.state.notes.open {
            self.put_notes(self.ctx.state.notes.screen);
        }
        for w in self.ctx.state.board.items.clone() {
            self.put_widget(w);
        }
        self.wins.extend(keep.into_iter().map(|mut w| {
            w.dirty = true;
            w
        }));
        self.scrs.enter(&mut self.ctx, 0);
        (self.home, self.tuck, self.busy) = (0, false, false);
        if self.ctx.cfg.hide_taskbar && self.ctx.cfg.dock {
            taskbar::hide();
        } else {
            taskbar::restore();
        }
        if !self.ctx.cfg.dock {
            self.band = None;
        } else if self.band.is_none() {
            self.band = band::start(Target::new(self.core), M_MARK);
            self.announced.clear();
            self.scan_in(400);
        }
        self.reserve();
        // Yeni pencerelerin hepsi gorunur baslar.
        (self.hidden, self.peek) = (false, false);
        // Ada bastan kuruldu; surukleme yarim kaldiysa unut.
        self.ctx.state.dropping = None;
        self.check_fullscreen();
        // Ilk cizimden once: buyuk pencerenin ustunde bir an gorunup kaybolmasinlar.
        self.tuck_tick();
    }

    fn reserve(&mut self) {
        self.bars.clear();
        let (top, bottom) = (ui::reserved_top(&self.ctx), ui::reserved_bottom(&self.ctx));
        // Tam ekran uygulama haberini de bu kayit sayesinde aliyoruz.
        let mut want: Vec<(HWND, usize, bool, f32)> = Vec::new();
        let part = |w: &&Win| !w.floating && !w.card && !w.menu && w.panel.is_none() && w.widget.is_none();
        for n in 0..self.scrs.list.len() {
            // Bar buyuk pencereden kacmiyorsa ustte de yer ayrilir; kaciyorsa ana ekrandaki kayit yeter.
            let need = top > 0.0 && (n == 0 || !self.ctx.cfg.tuck);
            if let Some(w) = self.wins.iter().filter(part).rev().find(|w| !w.low && w.scr == n).filter(|_| need) {
                want.push((w.hwnd, n, true, top));
            }
        }
        want.extend(self.wins.iter().filter(part).filter(|w| w.low && w.surf.reserves()).map(|w| (w.hwnd, w.scr, false, bottom)));
        for (h, n, is_top, size) in want {
            let mut b = taskbar::AppBar::new(h, M_APPBAR);
            // Uste yer ayrilirsa Windows buyuk pencereyi oraya cikarmaz, masaustu simgelerini de
            // ikinci ekrana tasiyabilir. Bar zaten kalkacaksa yalnizca dock'a yer ayrilir.
            if self.ctx.cfg.reserve && size > 0.0 && !(is_top && self.ctx.cfg.tuck) {
                let s = &self.scrs.list[n];
                b.reserve(s.rect, is_top, (size * s.scale).ceil() as i32);
            }
            self.bars.push(b);
        }
        if self.ctx.cfg.reserve {
            self.fits = 0;
            self.fit_later();
        }
    }

    fn fit_later(&mut self) {
        if let Some(ms) = FIT_MS.get(self.fits) {
            self.fits += 1;
            self.later(T_FIT, *ms);
        }
    }

    fn rebuild(&mut self) {
        let Some(mut new) = screens::Screens::read(plain) else { return };
        new.remember(&self.scrs);
        self.flush_notes();
        // Eski ekranlara gore kurulmus pencereler yeni listeyle karsilasmasin.
        self.bars.clear();
        self.wins.clear();
        self.scrs = new;
        self.scrs.load(&mut self.ctx);
        self.card_scr = 0;
        self.wins.clear();
        self.tracker.forget_icons();
        self.asked_icons.clear();
        self.scan();
        self.wallpaper();
        self.build();
    }

    fn reload(&mut self) {
        // Okunamiyorsa eldeki ayarlar gecerli kalir.
        let Some(src) = read_config(&self.config_file) else { return };
        self.config_lost = false;
        let mut c = Config::parse(&src);
        if c.pins.is_none() {
            c.pins = self.ctx.cfg.pins.clone();
        }
        self.wallpaper_look(&mut c);
        let mut now = self.ctx.cfg.clone();
        if let Some(f) = &self.fade {
            f.to.put(&mut now);
        }
        if c == now {
            return;
        }
        let shown = self.settle();
        self.apply(c, shown);
    }

    /// Renk gecisini bitirir; o an ekranda gorunen renkleri doner.
    fn settle(&mut self) -> Look {
        let shown = Look::of(&self.ctx.cfg);
        if let Some(f) = self.fade.take() {
            f.to.put(&mut self.ctx.cfg);
        }
        shown
    }

    fn wallpaper_look(&self, c: &mut Config) {
        if c.wallpaper_colors {
            Look::from_wallpaper(self.scrs.main_back(&self.ctx).hue, Look::of(c)).put(c);
        }
    }

    fn apply(&mut self, c: Config, shown: Look) {
        let old = self.ctx.cfg.clone();
        self.ctx.cfg = c;
        crate::lang::set(self.ctx.cfg.lang);
        let to = Look::of(&self.ctx.cfg);
        if to != shown {
            let mut t = Spring::new(0.0, 0.45, 0.0);
            t.to(1.0);
            self.fade = Some(Fade { from: shown, to, t, since: FADE_STEP });
            shown.put(&mut self.ctx.cfg);
        }
        if self.ctx.cfg.city != old.city {
            self.ctx.state.weather = None;
            self.ctx.state.sky = Sky::Idle;
            self.sky_try = None;
            self.sky_tick();
        }
        if (self.ctx.cfg.toasts, self.ctx.cfg.island, self.ctx.cfg.dock) != (old.toasts, old.island, old.dock) {
            self.watch_toasts();
        }
        let c = &self.ctx.cfg;
        if c.win_keys != old.win_keys {
            self.keys = None;
            self.helpers();
        }
        let c = &self.ctx.cfg;
        if (c.privacy, c.alt_move, &c.alt_skip) != (old.privacy, old.alt_move, &old.alt_skip) {
            // Listesi degismis olabilir: ikisi de yeni ayarla yeniden kurulur.
            self.grab = None;
            self.helpers();
        }
        if self.ctx.cfg.lyrics != old.lyrics {
            // Ada boyu degisir; pencere yerinde kalir.
            self.song.clear();
            self.song_changed();
        }
        self.set_arrow();
        if self.ctx.cfg.plates != old.plates {
            self.tracker.forget_icons();
            self.asked_icons.clear();
            self.ask_bin();
        }
        if self.ctx.cfg.past != old.past {
            self.past = self.ctx.cfg.past.then(past::start);
        }
        if self.ctx.cfg.clips != old.clips {
            self.listen_clips();
        }
        if self.ctx.cfg.update != old.update {
            self.later(T_UPDATE, 2000);
        }
        if self.ctx.cfg.live != old.live {
            self.lens_fails = 0;
        }
        if self.ctx.cfg.video != old.video {
            self.video = None;
            self.later(T_VIDEO, 50);
        }
        let keys = |c: &Config| [&c.top_key, &c.read_key, &c.clip_key, &c.ask_key, &c.color_key].map(String::clone);
        if keys(&self.ctx.cfg) != keys(&old) {
            self.hotkeys();
        }
        self.scan();
        if self.ctx.cfg.layout() != old.layout() {
            self.hotkeys();
            self.build();
        } else {
            // Yalnizca gorunum degisti: pencereler yerinde kalir, yeniden cizilir.
            self.wins.iter_mut().for_each(|w| w.dirty = true);
        }
    }

    /// Program icinden yapilan ayar degisikligi: dosyaya da yaz.
    fn change(&mut self, f: impl FnOnce(&mut Config)) {
        let shown = self.settle();
        let mut c = self.ctx.cfg.clone();
        f(&mut c);
        self.wallpaper_look(&mut c);
        if !self.config_lost {
            save_config(&self.config_file, &c);
        }
        self.apply(c, shown);
    }

    fn hotkeys(&mut self) {
        let c = &self.ctx.cfg;
        let mut bad = Vec::new();
        unsafe {
            for (id, key) in [(1, &c.search_key), (2, &c.system_key), (3, &c.top_key), (4, &c.read_key), (5, &c.clip_key), (6, &c.ask_key), (7, &c.color_key)] {
                let _ = UnregisterHotKey(Some(self.core), id);
                let ok = parse_key(key).is_some_and(|(m, vk)| RegisterHotKey(Some(self.core), id, m | MOD_NOREPEAT, vk).is_ok());
                if !ok && !key.trim().is_empty() {
                    bad.push(key.clone());
                }
            }
            // Acil cikis: gorev cubugunu geri getirip kapanir.
            let _ = RegisterHotKey(Some(self.core), 9, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'Q' as u32);
        }
        let new: Vec<&str> = bad.iter().filter(|k| !self.bad_keys.contains(k)).map(String::as_str).collect();
        if !new.is_empty() {
            let title = format!("{} kullanılamıyor", new.join(", "));
            let file = Action::Open(self.config_file.to_string_lossy().into());
            self.say(Toast::new("Kısayol", title, "Başka programda ya da yanlış yazılmış, değiştirmek için tıkla", Icon::Gauge).on_click(file));
        }
        self.bad_keys = bad;
    }

    /// Explorer yeniden baslayinca gorev cubugu baska bir pencere olur; dinleyici de yenilenir.
    fn watch_tray(&mut self) {
        let old = std::mem::take(&mut self.tray_hook);
        if !old.is_invalid() {
            unsafe {
                let _ = UnhookWinEvent(old);
            }
        }
        self.tray_hook = Self::tray_listener();
    }

    fn tray_listener() -> HWINEVENTHOOK {
        unsafe {
            let (mut pid, mut tid) = (0, 0);
            if let Some(h) = taskbar::tray() {
                tid = GetWindowThreadProcessId(h, Some(&mut pid));
            }
            if tid == 0 {
                return HWINEVENTHOOK::default();
            }
            // Yalnizca gorev cubugunun kendi is parcacigi dinlenir, yuku yok denecek kadar az.
            SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(tray_event), pid, tid, WINEVENT_OUTOFCONTEXT)
        }
    }

    // ---- veri ----

    fn changed(&mut self) {
        self.ctx.now = Instant::now();
        self.each(|w, ctx| w.dirty |= w.surf.changed(ctx));
    }

    /// Her pencereyi kendi ekraninin olculeriyle dolasir.
    fn each(&mut self, mut f: impl FnMut(&mut Win, &Ctx)) {
        let at = self.scrs.at;
        for w in &mut self.wins {
            self.scrs.enter(&mut self.ctx, w.scr);
            self.scrs.squeeze(&mut self.ctx, &*w.surf);
            f(w, &self.ctx);
        }
        self.scrs.enter(&mut self.ctx, at);
    }

    /// Simgelerin asli bu boyda okunur; dock hangi boyda olursa olsun ondan kucultulur.
    fn icon_px(&self) -> u32 {
        256
    }

    /// Uygulamalarin bildirim sayisi ve ilerlemesi. Degistiyse true.
    fn read_marks(&mut self) -> bool {
        let all = band::marks();
        let mut out = HashMap::new();
        // Ada panelimiz ondeyken `active` eski kalir; onemli degil, uygulama zaten bakilmis demektir.
        for a in &self.ctx.state.apps {
            let mut m = Mark::default();
            let mine = self.waiting.iter().filter(|n| band::owns(&n.from, &n.app, &a.key, &a.name, &a.target));
            let mut unread = 0;
            for n in mine {
                if a.active {
                    self.seen_notes.insert(n.id);
                } else if !self.seen_notes.contains(&n.id) {
                    unread += 1;
                }
            }
            // Tarayicida sekme basligi da "(3)" ile baslar ama uygulamanin kendi sayisi degildir.
            let count: u32 = if apps::browser(&a.key) { 0 } else { a.windows.iter().filter_map(|h| band::count(&apps::title(*h))).sum() };
            // Tepsiye inmis uygulamanin penceresi listede yoktur; o zaman programina bakilir.
            let hidden = |h: isize| a.windows.is_empty() && process_path(apps::pid(HWND(h as *mut _))).is_some_and(|p| file_name(&p) == a.key);
            for k in all.iter().filter(|(h, _)| a.windows.contains(h) || hidden(**h)).map(|k| k.1) {
                if let Some(p) = &k.icon {
                    m.badge = Some(Badge::Picture(p.clone()));
                }
                if let Some(d) = k.done {
                    // Birkac pencerede is varsa en geride olan gosterilir.
                    m.done = Some(m.done.map_or(d, |o: f32| o.min(d)));
                    (m.busy, m.stuck) = (k.busy, m.stuck | k.stuck);
                }
            }
            // Uygulamanin kendi yazdigi sayi en dogrusudur; sonra gorev cubuguna koydugu isaret,
            // ikisi de yoksa merkezde bekleyenler gelir.
            if count > 0 || unread > 0 && m.badge.is_none() {
                m.badge = Some(Badge::Count(if count > 0 { count } else { unread }));
            }
            if m != Mark::default() {
                out.insert(a.key.clone(), m);
            }
        }
        std::mem::replace(&mut self.ctx.state.marks, out) != self.ctx.state.marks
    }

    /// Pencerenin uygulamasinin dock'taki yeri: once pencerenin kendi ekraninda, orada dock yoksa yok.
    fn slot(&mut self, h: isize) -> Option<RECT> {
        if !self.ctx.cfg.genie || self.busy || self.ctx.state.game {
            return None;
        }
        let key = self.ctx.state.apps.iter().find(|a| a.windows.contains(&h))?.key.clone();
        let at = genie::screen_of(h)?;
        let n = self.scrs.list.iter().position(|s| (s.rect.left, s.rect.top) == at)?;
        let w = self.wins.iter().position(|w| w.scr == n && !w.away && w.low && w.surf.takes_files() == Some(ui::Drops::Apps))?;
        self.scrs.enter(&mut self.ctx, n);
        self.scrs.squeeze(&mut self.ctx, &*self.wins[w].surf);
        let (r, k) = (self.wins[w].surf.slot(&self.ctx, &key), self.ctx.scale);
        self.scrs.fit(&mut self.ctx);
        let r = r?;
        let px = |v: f32| (v * k).round() as i32;
        // Dock gizliyse efekt boyunca cikip bekler.
        self.ctx.state.genie = Some(n);
        self.changed();
        self.later(T_GENIE, 700);
        Some(RECT { left: at.0 + px(r.x), top: at.1 + px(r.y), right: at.0 + px(r.x + r.w), bottom: at.1 + px(r.y + r.h) })
    }

    /// Bir pencere kuculdu, nereden kuculturulduyse: baslik dugmesi, dock, kisayol.
    fn minimized(&mut self, h: isize) {
        if let Some(r) = self.slot(h) {
            genie::away(h, r, self.ctx.cfg.speed);
        }
    }

    /// Pencereyi one getirir; kuculmusse once simgesinden cikar. Olmadiysa false.
    fn bring(&mut self, h: isize) -> bool {
        if unsafe { IsIconic(HWND(h as *mut _)) }.as_bool() {
            if let Some(r) = self.slot(h) {
                if genie::back(h, r, self.ctx.cfg.speed, Target::new(self.core), M_BACK) {
                    return true;
                }
            }
        }
        apps::front(h)
    }

    /// Cop kutusunun simgesi doluyken ve bosken ayridir; hangisi oldugu sorulur.
    fn ask_bin(&mut self) {
        if self.ctx.cfg.bin && self.ctx.cfg.dock {
            let _ = self.jobs.send(worker::Job::Bin);
        }
    }

    fn scan(&mut self) {
        self.cover_tick();
        let pins: Vec<Pin> = self.ctx.cfg.pins.clone().unwrap_or_default();
        self.ctx.state.apps = self.tracker.scan(&pins);
        let moved = std::mem::take(&mut self.tracker.moved);
        if !moved.is_empty() && !self.config_lost {
            // Yalnizca hedef degisti: dock'u yeniden kurmaya gerek yok.
            for p in self.ctx.cfg.pins.iter_mut().flatten() {
                if let Some(m) = moved.iter().find(|m| m.0 == p.key) {
                    p.target = m.1.clone();
                }
            }
            save_config(&self.config_file, &self.ctx.cfg);
        }
        let all: Vec<isize> = self.ctx.state.apps.iter().flat_map(|a| a.windows.iter().copied()).collect();
        genie::forget(&all);
        band::forget();
        if self.band.is_some() {
            // Ilk kez gorulen her pencere bir kez bize baglanir.
            let new: Vec<isize> = all.iter().filter(|h| !self.announced.contains(h)).copied().collect();
            band::announce(new);
            self.announced = all.clone();
        }
        self.read_marks();
        if let Some(ms) = genie::calm(if self.ctx.cfg.genie && self.ctx.cfg.dock { &all } else { &[] }) {
            self.later(T_CALM, ms);
        }
        let px = self.icon_px();
        for (k, i) in std::mem::take(&mut self.tracker.fresh) {
            let _ = self.jobs.send(worker::Job::WindowIcon(k, i, self.ctx.cfg.plates));
        }
        for a in &self.ctx.state.apps {
            if a.icon.is_none() && !self.tracker.shot(&a.key) && self.asked_icons.insert(a.key.clone()) {
                let _ = self.jobs.send(worker::Job::Icon(a.key.clone(), a.target.clone(), px, self.ctx.cfg.plates));
            }
        }
        let front = unsafe { GetForegroundWindow() };
        // Kendi panelimiz ondeyken soldaki ad degismesin.
        if apps::pid(front) != std::process::id() {
            let a = self.ctx.state.apps.iter().find(|a| a.active);
            self.ctx.state.active_name = a.map(|a| a.name.clone()).unwrap_or_default();
            self.ctx.state.active_icon = a.and_then(|a| a.icon.clone());
        }
        let d = desk::shown();
        self.ctx.state.desk_icons = d;
        self.changed();
        // Onizlenen uygulamanin pencereleri degismis olabilir.
        if let Some(p) = &self.ctx.state.peek {
            let (k, x) = (p.key.clone(), p.x);
            self.open_card(k, x);
        }
    }

    // ---- pencere onizleme ----

    /// Fare dock'ta baska bir simgeye gecti ya da ayrildi.
    fn aim(&mut self, want: Option<(String, f32)>) {
        if want.is_some() && self.card_scr != self.scrs.at {
            // Fare diger ekranin dock'una gecti: kart da orada acilsin.
            self.card_scr = self.scrs.at;
            self.drop_card();
        }
        if want.as_ref().map(|w| &w.0) != self.card_off.as_ref() {
            self.card_off = None;
        }
        let want = want.filter(|w| self.ctx.cfg.peek && self.card_off.as_ref() != Some(&w.0));
        if want.as_ref().map(|w| &w.0) != self.card_want.as_ref().map(|w| &w.0) {
            self.card_want = want;
            self.card_timer();
        }
    }

    fn card_timer(&mut self) {
        let open = self.ctx.state.peek.as_ref().map(|p| &p.key);
        let ms = match (&self.card_want, open) {
            (Some(w), Some(o)) if w.0 == *o => 0,
            (Some(_), Some(_)) => 110,
            // Dock'un ustunden gecip gidene kart acilmasin.
            (Some(_), None) => 380,
            // Karta dogru giderken aradaki bosluktan gecmeye yetecek sure.
            (None, Some(_)) if !self.card_in => 260,
            _ => 0,
        };
        if ms > 0 { self.later(T_CARD, ms) } else { self.stop_timer(T_CARD) }
    }

    fn open_card(&mut self, key: String, x: f32) {
        self.scrs.enter(&mut self.ctx, self.card_scr);
        let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == key && !a.windows.is_empty()) else {
            return self.close_card();
        };
        if self.scrs.cur().full || self.wins.iter().any(|w| w.panel.is_some() && !w.closing()) {
            return self.close_card();
        }
        let icon = a.icon.clone();
        // One gelen pencere kartta yer degistirmesin: siralama sabit.
        let mut ids = a.windows.clone();
        ids.sort_unstable();
        ids.truncate(10);
        let at = self.scrs.origin();
        self.thumbs.retain(|t| ids.contains(&t.id));
        let mut list = Vec::new();
        for id in ids {
            if !self.thumbs.iter().any(|t| t.id == id) {
                self.thumbs.extend(thumb::Thumb::new(id, at));
            }
            let t = self.thumbs.iter().find(|t| t.id == id);
            list.push(PeekWin { id, title: apps::title(id), ratio: t.map_or(1.5, |t| t.ratio), live: t.is_some() });
        }
        let fresh = self.ctx.state.peek.is_none();
        let p = Peek { key, icon, x, wins: list };
        self.ctx.state.peek = Some(p.clone());
        if fresh {
            self.wins.retain(|w| !w.card);
            let card = ui::peek::Card::new(&self.ctx, p);
            // Kart dock boyunca kayar; arkasi ekranin butun eninde okunur.
            let b = ui::Surface::bounds(&card, &self.ctx);
            let behind = self.behind(crate::gfx::Rect::new(0.0, b.y, self.ctx.screen.0, b.h));
            if let Ok(mut w) = Win::card(Box::new(card), &self.ctx, self.scrs.origin()) {
                w.scr = self.card_scr;
                w.behind = behind;
                self.wins.push(w);
            }
        }
        self.changed();
    }

    fn close_card(&mut self) {
        self.card_in = false;
        self.stop_timer(T_CARD);
        if self.ctx.state.peek.take().is_some() {
            self.wins.iter_mut().filter(|w| w.card).for_each(|w| w.close());
            self.changed();
        }
    }

    /// Karti animasyonsuz kaldirir (oyun acildi, ekran yeniden kuruluyor).
    fn drop_card(&mut self) {
        self.close_card();
        self.wins.retain(|w| !w.card);
        self.thumbs.clear();
        self.card_want = None;
    }

    /// Canli goruntuleri kartin o anki yerine koyar.
    fn place_thumbs(&mut self) {
        if self.thumbs.is_empty() {
            return;
        }
        let Some(w) = self.wins.iter().find(|w| w.card) else { return };
        self.scrs.enter(&mut self.ctx, w.scr);
        let (alpha, dy) = w.pose(&self.ctx);
        let (k, (left, top)) = (self.ctx.scale, self.scrs.origin());
        for (id, r, a) in w.surf.holes() {
            if let Some(t) = self.thumbs.iter_mut().find(|t| t.id == *id) {
                let (x, y) = (left + (r.x * k).round() as i32, top + (r.y * k).round() as i32 + dy);
                let r = RECT { left: x, top: y, right: x + (r.w * k).round() as i32, bottom: y + (r.h * k).round() as i32 };
                t.place(r, (alpha * a * 255.0).round() as u8);
            }
        }
    }

    // ---- hava durumu ----

    /// Dakikada bir (saatle birlikte) ve internet gelince bakilir; vakti geldiyse istek atilir.
    fn sky_tick(&mut self) {
        if self.sky_ok.is_some_and(|t| t.elapsed() > SKY_OLD) && self.ctx.state.weather.take().is_some() {
            self.changed();
        }
        let Some(city) = self.ctx.cfg.city.clone() else { return };
        let wait = if self.ctx.state.sky == Sky::Failed { SKY_RETRY } else { SKY_EVERY };
        // Oyun sirasinda internete de dokunma.
        if self.hidden || self.sky_busy || self.sky_try.is_some_and(|t| t.elapsed() < wait) {
            return;
        }
        self.sky_try = Some(Instant::now());
        self.sky_busy = true;
        self.ctx.state.sky = Sky::Loading;
        sky::forecast(Target::new(self.core), M_SKY, self.sky.0.clone(), city);
    }

    fn sky_done(&mut self) {
        while let Ok(o) = self.sky.1.try_recv() {
            match o {
                sky::Out::Places(n, v) if n == self.find_seq => {
                    self.ctx.state.places = v.map_or(Places::Failed, Places::Found);
                }
                sky::Out::Places(..) => {}
                sky::Out::Weather(asked, got) => {
                    self.sky_busy = false;
                    if self.ctx.cfg.city.as_ref() != Some(&asked) {
                        // Beklerken sehir degisti.
                        self.sky_try = None;
                        self.sky_tick();
                        continue;
                    }
                    match got {
                        Some((city, w)) => {
                            if city != asked {
                                // Konum yeni bulundu, hava zaten elimizde; ikinci kez sorma.
                                self.sky_busy = true;
                                self.change(|c| c.city = Some(city));
                                self.sky_busy = false;
                                self.sky_try = Some(Instant::now());
                            }
                            self.ctx.state.weather = Some(w);
                            self.ctx.state.sky = Sky::Idle;
                            self.sky_ok = Some(Instant::now());
                        }
                        None => self.ctx.state.sky = Sky::Failed,
                    }
                }
            }
        }
        self.changed();
    }

    /// Pencereleri `ms` sonra yeniden tarar. Daha erken kurulmus bir tarama ertelenmez; yoksa
    /// basligini surekli degistiren bir program dock'u dondururdu.
    fn scan_in(&mut self, ms: u32) {
        let at = Instant::now() + Duration::from_millis(ms as u64);
        self.scan_last = self.scan_last.max(Some(at));
        if self.scan_due.is_none_or(|d| d > at) {
            self.scan_due = Some(at);
            self.later(T_SCAN, ms);
        }
    }

    fn later(&self, id: usize, ms: u32) {
        unsafe { SetTimer(Some(self.core), id, ms, None) };
    }

    fn stop_timer(&self, id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.core), id);
        }
    }

    fn tick_clock(&mut self) {
        // Acilista ve panellerde bir kez dokunulan sayfalar RAM'de beklemesin.
        if !self.wins.iter().any(|w| w.panel.is_some()) && idle() > 3000 {
            slim();
        }
        self.ask_bin();
        // Gorunen cam yoksa okuyucu bellekte beklemesin; gerekince yeniden acilir.
        if self.lens.as_ref().is_some_and(|l| l.idle()) {
            self.lens = None;
        }
        let (c, next) = status::clock();
        self.later(T_CLOCK, next);
        if c != self.ctx.state.clock {
            let turn = self.ctx.state.clock.hello() != c.hello() && self.ctx.state.clock.year != 0;
            self.ctx.state.clock = c;
            if self.ctx.state.board.new_day(&c) {
                self.save_board();
            }
            self.changed();
            if turn && idle() < 60_000 {
                self.greet();
            }
        }
        self.blink_timer();
        self.turn_wall();
        self.remind();
        self.scan_in(200);
        // Slayt gosterisi haber vermeden degisebiliyor; dakikada bir dosya tarihine bak.
        if self.wallpaper_stamp() != self.wallpaper_time {
            self.wallpaper();
        }
        self.sky_tick();
        if !self.bad_keys.is_empty() {
            // Kisayolu tutan program kapanmis olabilir.
            self.hotkeys();
        }
    }

    // ---- canli ada ----

    fn lively(&self) -> bool {
        self.ctx.cfg.face && self.ctx.cfg.island && !self.quiet() && !self.tuck
    }

    /// Selam: bilgisayar acilinca, kilit acilinca ve gunun vakti degisince.
    fn greet(&mut self) {
        if !self.lively() {
            return;
        }
        let s = &mut self.ctx.state;
        let sky = s.weather.as_ref().map(|w| format!("  ·  {} {}", weather::degrees(w.temp), crate::lang::tr(weather::describe(w.code)).to_lowercase()));
        s.hello = Some(format!("{}{}", s.clock.hello(), sky.unwrap_or_default()));
        self.later(T_HELLO, HELLO_MS);
        self.changed();
    }

    /// Kimse yokken goz de kirpilmaz: o sirada program hic uyanmaz.
    fn blink_timer(&mut self) {
        let on = self.lively() && idle() < 120_000 && self.ctx.state.media.is_none();
        if on && !self.blinking {
            // 12-38 saniye arasi, her seferinde baska
            let t = std::time::SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.subsec_millis());
            self.later(T_BLINK, 12_000 + t * 26);
        } else if !on {
            self.stop_timer(T_BLINK);
        }
        self.blinking = on;
    }

    fn wink_step(&mut self) {
        self.ctx.now = Instant::now();
        let over = self.ctx.state.wink.is_none_or(|(k, t)| t.elapsed().as_secs_f32() > ui::island::wink_time(k));
        if over {
            self.stop_timer(T_WINK);
            self.ctx.state.wink = None;
            self.blink_timer();
        }
        // Yalnizca adalar ilgilenir; digerlerini dolasmaya gerek yok.
        self.wins.iter_mut().filter(|w| w.surf.shows_news()).for_each(|w| w.dirty = true);
    }

    // ---- arka plan ----

    /// Hareketli arka plani acar, gorunmeyen ekranda durdurur, kapandiysa nedenini soyler.
    fn video_tick(&mut self) {
        self.stop_timer(T_VIDEO);
        if self.ctx.cfg.video.is_empty() {
            self.video = None;
            return;
        }
        match self.video.as_mut().map(|v| v.ended()) {
            None => self.video = live::Video::start(&self.ctx.cfg.video),
            Some(Some(3)) => {
                self.video = None;
                self.change(|c| c.video.clear());
                return self.reply(Toast::new("Arka plan", "Bu video açılamadı", "Windows bu türü okuyamıyor, mp4 dene", Icon::Play));
            }
            // Ekranlar degisti: yeniden kurulsun.
            Some(Some(_)) => {
                self.video = None;
                return self.later(T_VIDEO, 1500);
            }
            Some(None) => {}
        }
        self.video_play();
        // Pencere acilana kadar sik, sonra yalnizca olmus mu diye seyrek bakilir.
        self.later(T_VIDEO, if self.video.as_ref().is_some_and(|v| v.settled()) { 20_000 } else { 400 });
    }

    fn video_play(&mut self) {
        let Some(v) = &mut self.video else { return };
        let s = &self.ctx.state;
        // Pilde, kilitliyken ve oyun modunda hic oynamaz.
        let stop = self.locked || s.game || s.battery.is_some_and(|b| !b.charging);
        let mut on = 0;
        for (n, r) in live::order().iter().enumerate() {
            let open = self.scrs.list.iter().find(|x| x.rect == *r).is_none_or(|x| !x.full && !x.tuck);
            on |= ((open && !stop) as usize) << n;
        }
        v.play(on);
    }

    fn walls_came(&mut self) {
        while let Ok(o) = self.walls.1.try_recv() {
            self.ctx.state.wall_busy = false;
            match o {
                walls::Out::Previews(v) => {
                    if self.wins.iter().any(|w| w.panel == Some(Panel::Walls)) {
                        self.ctx.state.walls = v.into_iter().map(Into::into).collect();
                    }
                }
                walls::Out::Online(q, view, got) => {
                    let o = &mut self.ctx.state.online;
                    // Beklerken baska bir sey arandiysa eski cevap atilir.
                    if (&o.query, o.view) == (&q, view) {
                        (o.busy, o.fail) = (false, got.is_none());
                        let (shots, more) = got.unwrap_or_default();
                        (o.shots, o.more) = (shots.into_iter().map(|(s, p)| (s, p.into())).collect(), more);
                    }
                }
                walls::Out::Set(name, video) => {
                    self.ctx.state.old_wall = walls::has_old();
                    self.change(|c| {
                        c.scene = name;
                        if !video {
                            c.video.clear();
                        }
                    });
                    self.wallpaper();
                }
                walls::Out::Video(p) => {
                    self.change(|c| c.video = p.clone());
                    walls::frame_of(Target::new(self.core), M_WALL, self.walls.0.clone(), p);
                }
                walls::Out::Fail(t) => self.reply(Toast::new("Arka plan", t, "Başka bir dosya dene", Icon::Palette)),
            }
        }
        self.changed();
    }

    /// Fare okunu ayardaki stile getirir; degisen bir sey yoksa dokunmaz.
    fn set_arrow(&mut self) {
        let c = &self.ctx.cfg;
        // Renk gecisi surerken degil, bitmis rengiyle cizilsin.
        let accent = self.fade.as_ref().map_or(c.accent, |f| f.to.accent);
        let size = (32.0 * self.scrs.max_scale() * c.arrow_size as f32 / 100.0).round() as u32;
        let new = crate::pointer::paint(&c.arrow, accent).map(|k| (k, (c.arrow.clone(), accent, size)));
        match new {
            Some((_, w)) if self.arrow.as_ref() == Some(&w) => {}
            Some((k, w)) => {
                pointer::apply(&k, size);
                self.arrow = Some(w);
            }
            None if self.arrow.take().is_some() => pointer::restore(),
            None => {}
        }
    }

    /// Arka planin kendiliginden degisme vakti geldiyse sonrakine gecer.
    fn turn_wall(&mut self) {
        let t = &self.ctx.state.clock;
        if self.ctx.cfg.turn == 0 || !self.ctx.cfg.video.is_empty() || t.year == 0 || self.quiet() {
            return;
        }
        let day = matches!(t.hour, 7..=18);
        let key = match self.ctx.cfg.turn {
            1 => format!("{}-{}-{} {}", t.year, t.month, t.day, t.hour),
            2 => format!("{}-{}-{}", t.year, t.month, t.day),
            _ => if day { "gunduz" } else { "gece" }.to_string(),
        };
        let old = std::fs::read_to_string(turn_file()).unwrap_or_default();
        if old == key {
            return;
        }
        let _ = std::fs::write(turn_file(), &key);
        let pick = crate::ui::mark(&key) as usize;
        let liked = &self.ctx.state.liked;
        if !liked.is_empty() {
            // Gunduz-gece: ilk favori gunduzun, ikincisi gecenin.
            let n = if self.ctx.cfg.turn == 3 { !day as usize % liked.len() } else { pick % liked.len() };
            let s = liked[n].clone();
            return walls::download(Target::new(self.core), M_WALL, self.walls.0.clone(), s, None);
        }
        let all = crate::scene::Scene::ALL;
        let n = match self.ctx.cfg.turn {
            // Kizil Gunes ve Kumullar aydinliktir, digerleri geceye yakisir.
            3 if day => [0, 6][t.day as usize % 2],
            3 => [1, 2, 3, 5][t.day as usize % 4],
            _ => pick % all.len(),
        };
        let n = if all[n].1 == self.ctx.cfg.scene { (n + 1) % all.len() } else { n };
        walls::scene(Target::new(self.core), M_WALL, self.walls.0.clone(), n, self.tone(), None);
    }

    /// Arka plan hangi ekrana konacak?
    fn only(&self) -> walls::Only {
        (self.ctx.state.wall_one && self.scrs.list.len() > 1).then(|| self.scrs.cur().rect)
    }

    /// Widget'lari topluca degistirir.
    fn set_board(&mut self, items: Vec<Widget>) {
        self.wins.retain(|w| w.widget.is_none());
        self.ctx.state.board.items = items.clone();
        items.into_iter().for_each(|w| self.put_widget(w));
        self.save_board();
        self.changed();
        self.media_timer();
    }

    // ---- pano ----

    fn listen_clips(&mut self) {
        use windows::Win32::System::DataExchange::*;
        let on = self.ctx.cfg.clips;
        if on != self.clip_on {
            self.clip_on = on;
            unsafe {
                let _ = if on { AddClipboardFormatListener(self.core) } else { RemoveClipboardFormatListener(self.core) };
            }
            if on {
                clip::recall(Target::new(self.core), M_CLIP, self.clip_in.0.clone());
            }
        }
        if !on {
            self.ctx.state.clips = Vec::new();
        }
    }

    // ---- yapay zeka ----

    fn ask_send(&mut self, text: String) {
        let c = &self.ctx.cfg;
        let s = crate::ask::service(&c.ai);
        let pick = |own: &String, ready: &str| if own.is_empty() { ready.to_string() } else { own.clone() };
        let (url, model) = (if s.url.is_empty() { c.ai_url.clone() } else { s.url.into() }, pick(&c.ai_model, if s.model.is_empty() { "llama3.2-vision" } else { s.model }));
        let t = &mut self.ctx.state.talk;
        t.turns.push(crate::ask::Turn { me: true, text });
        (t.busy, t.fail) = (true, None);
        self.ask_seq += 1;
        let q = ask::Question { service: s.key.into(), url, model, turns: t.turns.clone(), shot: t.shot.take(), seq: self.ask_seq };
        ask::send(Target::new(self.core), M_ANSWER, self.answers.0.clone(), q);
        self.changed();
    }

    fn answer_came(&mut self) {
        while let Ok((seq, r)) = self.answers.1.try_recv() {
            if seq != self.ask_seq || !self.ctx.state.talk.busy {
                continue;
            }
            let t = &mut self.ctx.state.talk;
            t.busy = false;
            let head = match r {
                Ok(s) => {
                    let one = s.split_whitespace().take(24).collect::<Vec<_>>().join(" ");
                    t.turns.push(crate::ask::Turn { me: false, text: s });
                    ("Cevabın hazır", one)
                }
                Err(e) => {
                    t.fail = Some(e.clone());
                    ("Cevap alınamadı", e)
                }
            };
            if !self.wins.iter().any(|w| w.panel == Some(Panel::Ask) && !w.closing()) {
                self.reply(Toast::new("Yapay zeka", head.0, head.1, Icon::Sparkle).on_click(Action::Panel(Panel::Ask)));
            }
        }
        self.changed();
    }

    fn tone(&self) -> crate::scene::Tone {
        crate::scene::Tone { dark: self.ctx.cfg.tint, accent: self.ctx.cfg.accent }
    }

    // ---- widget'lar ----

    fn save_board(&self) {
        save_file(&board_file(), &self.ctx.state.board.render());
    }

    fn put_widget(&mut self, w: Widget) {
        let n = if w.screen < self.scrs.list.len() { w.screen } else { 0 };
        let at = self.scrs.at;
        self.scrs.enter(&mut self.ctx, n);
        let mut s = Box::new(ui::widgets::Card::new(&w));
        s.fit(&self.ctx);
        self.scrs.squeeze(&mut self.ctx, &*s);
        if let Ok(mut w) = Win::new(s, None, &self.ctx, self.scrs.origin()) {
            (w.scr, w.base) = (n, n);
            w.away = self.scrs.list[n].full || self.scrs.list[n].tuck;
            self.wins.push(w);
        }
        self.scrs.enter(&mut self.ctx, at);
        self.vitals_timer();
    }

    fn wants_vitals(&self) -> bool {
        self.wins.iter().any(|w| w.surf.vitals() && !w.away && !w.closing())
    }

    fn vitals_timer(&self) {
        if self.wants_vitals() {
            self.later(T_VITALS, if idle() > 60_000 { VITALS_IDLE } else { VITALS_MS });
        } else {
            self.stop_timer(T_VITALS);
        }
    }

    /// Win+D masaustunu butun pencerelerin onune alir; o sirada widget'lar da one gelir.
    fn raise_widgets(&mut self) {
        if !self.wins.iter().any(|w| w.widget.is_some()) {
            return;
        }
        let front = unsafe { GetForegroundWindow() };
        if front.is_invalid() || tray_window(front) || apps::pid(front) == std::process::id() {
            return;
        }
        let desk = desk::is(front);
        let over: Vec<HWND> = self.wins.iter().filter(|w| w.widget.is_none()).map(|w| w.hwnd).collect();
        let after = if desk { window::lowest(&over) } else { None };
        for w in self.wins.iter_mut().filter(|w| w.widget.is_some()) {
            if !desk {
                w.raise(false, None);
            } else if !w.raised && desk::above(w.hwnd) {
                w.raise(true, after);
            }
        }
    }

    fn widget_menu(&mut self, k: ui::widgets::Kind) {
        let Some(size) = self.ctx.state.board.items.iter().find(|w| w.kind == k).map(|w| w.size) else { return };
        let mut m = Menu::new();
        for (n, t) in ["Küçük", "Normal", "Büyük"].into_iter().enumerate() {
            m.item(n + 1, t, size as usize == n);
        }
        m.line();
        m.item(4, "Widget ekle ya da kaldır", false);
        m.item(5, "Yerlerini kilitle", self.ctx.state.board.locked);
        m.item(6, &format!("{} widget'ını kaldır", k.name()), false);
        self.show_menu(m, MenuFor::Widget(k));
    }

    fn widget_pick(&mut self, k: ui::widgets::Kind, n: usize) {
        match n {
            n @ 1..=3 => {
                let Some(w) = self.ctx.state.board.items.iter_mut().find(|w| w.kind == k) else { return };
                w.size = n as u8 - 1;
                let w = *w;
                self.save_board();
                self.wins.retain(|x| x.widget != Some(k));
                self.put_widget(w);
                self.changed();
            }
            4 => self.act(Action::Panel(Panel::Widgets)),
            5 => self.act(Action::LockWidgets),
            6 => self.act(Action::ToggleWidget(k)),
            _ => {}
        }
    }

    /// Her ekranin ayri duvar kagidi varsa ayri dosyalari olur; en yenisine bakilir.
    fn wallpaper_stamp(&self) -> Option<SystemTime> {
        let p = PathBuf::from(std::env::var_os("APPDATA")?).join("Microsoft\\Windows\\Themes");
        let all = std::fs::read_dir(p).ok()?.flatten().filter(|f| f.file_name().to_string_lossy().starts_with("Transcoded"));
        all.filter_map(|f| f.metadata().ok()?.modified().ok()).max()
    }

    fn wallpaper(&mut self) {
        self.wallpaper_time = self.wallpaper_stamp();
        for s in &self.scrs.list {
            let _ = self.jobs.send(worker::Job::Wallpaper(s.rect));
        }
    }

    /// Sarki ya da sayac ilerlerken saniyede bir cizim. Sayac varsa tam rakam degisirken uyanilir.
    fn media_timer(&self) {
        let s = &self.ctx.state;
        let count = s.timer.filter(|t| t.running()).map(|t| t.next_change(Instant::now()) + 8);
        let song = s.media.as_ref().filter(|m| m.playing && m.dur > 0.5).map(|_| 1000);
        match count.or(song) {
            Some(ms) if !self.hidden && self.wins.iter().any(|w| !w.away && !w.buried && w.surf.each_second()) => self.later(T_MEDIA, ms),
            _ => self.stop_timer(T_MEDIA),
        }
    }

    // ---- sayac ----

    fn timer_changed(&mut self, t: Option<Timer>) {
        self.ctx.state.timer = t;
        self.arm();
        self.media_timer();
        self.changed();
    }

    /// Bitis icin tek bir alarm kurar; oyun sirasinda da calar.
    fn arm(&self) {
        match self.ctx.state.timer.filter(|t| t.running()) {
            Some(t) => self.later(T_ALARM, t.left(Instant::now()).as_millis() as u32 + 5),
            None => self.stop_timer(T_ALARM),
        }
    }

    fn alarm(&mut self) {
        let now = Instant::now();
        let Some(t) = self.ctx.state.timer.filter(|t| t.running()) else { return self.stop_timer(T_ALARM) };
        if !t.done(now) {
            // Bilgisayar uyumus ya da sure uzatilmis olabilir.
            return self.arm();
        }
        let next = t.next(self.ctx.cfg.focus, self.ctx.cfg.rest, now);
        let (app, title, body, glyph) = match &next {
            Some(n) if n.kind == Kind::Rest => ("Odak", format!("Mola vakti, {} dakika", n.minutes()), format!("{}. tur bitti, biraz dinlen", t.round), Icon::Coffee),
            Some(n) => ("Odak", "Mola bitti".into(), format!("{}. tur başladı", n.round), Icon::Target),
            None => ("Sayaç", "Süre doldu".into(), format!("{} dakika bitti", t.minutes()), Icon::Timer),
        };
        self.timer_changed(next);
        chime(!matches!(next, Some(n) if n.kind == Kind::Rest));
        self.say(Toast { stay: true, ..Toast::new(app, title, body, glyph) });
    }

    // ---- haberler ----

    fn watch_toasts(&mut self) {
        self.note_link = None;
        if self.ctx.cfg.toasts && (self.ctx.cfg.island || self.ctx.cfg.dock) {
            self.note_link = Some(toast::start(self.notes.0.clone(), Target::new(self.core), M_TOAST));
        }
    }

    /// Yeni surume bakar; oyunda ve tam ekranda internete dokunmaz.
    fn update_tick(&mut self) {
        if !self.ctx.cfg.update {
            return self.stop_timer(T_UPDATE);
        }
        if self.quiet() || self.busy {
            return self.later(T_UPDATE, UPDATE_LATER);
        }
        self.later(T_UPDATE, UPDATE_EVERY);
        update::start(Target::new(self.core), M_UPDATE, self.update.0.clone());
    }

    fn files_came(&mut self) {
        let Some((_, v)) = self.files.as_ref().and_then(|f| f.rx.try_iter().last()) else { return };
        self.ctx.state.files = v;
        self.changed();
        self.want_icons();
    }

    /// Yeni gorunen satirlarin simgeleri
    fn want_icons(&mut self) {
        let need: Vec<Action> = self.wins.iter_mut().filter_map(|w| w.surf.needs(&self.ctx)).collect();
        need.into_iter().for_each(|a| self.act(a));
    }

    fn update_came(&mut self) {
        while let Ok(o) = self.update.1.try_recv() {
            let (v, t) = match o {
                update::Out::Ready(v) => (v.clone(), Toast::new("Buğu", format!("Yeni sürüm hazır: {v}"), "Tıkla, yenileneyim. Yoksa sonraki açılışta", Icon::Down).on_click(Action::Renew)),
                update::Out::Manual(v) => (v.clone(), Toast::new("Buğu", format!("Yeni sürüm var: {v}"), "Klasöre yazamadım, indirmek için tıkla", Icon::Down).on_click(Action::Open(update::PAGE.into()))),
                update::Out::None => continue,
                update::Out::Failed => {
                    self.later(T_UPDATE, UPDATE_LATER);
                    continue;
                }
            };
            if v != self.told {
                self.told = v;
                self.queue(t);
            }
        }
    }

    fn quiet(&self) -> bool {
        self.hidden || self.ctx.state.game
    }

    /// Buğu'nun kendi haberi: ada cekilmis olsa da cikip gosterir.
    fn say(&mut self, t: Toast) {
        self.queue(Toast { now: true, ..t });
    }

    fn queue(&mut self, mut t: Toast) {
        self.toast_id += 1;
        t.id = self.toast_id;
        self.toasts.push_back(t);
        if self.toasts.len() > 20 {
            self.toasts.pop_front();
        }
        self.next_toast();
    }

    /// Kullanicinin az once yaptigi isin cevabi: sira beklemez, duran haberin yerine gecer.
    fn reply(&mut self, t: Toast) {
        if self.ctx.state.toast.as_ref().is_some_and(|t| !t.stay && t.act.is_none()) {
            self.stop_timer(T_TOAST);
            self.ctx.state.toast = None;
        }
        let rest = std::mem::take(&mut self.toasts);
        self.say(t);
        self.toasts.extend(rest);
        self.ctx.state.toasts_more = self.toasts.len();
        self.changed();
    }

    /// Ada bossa siradaki haberi gosterir.
    fn next_toast(&mut self) {
        if self.hidden || !self.ctx.cfg.island {
            return;
        }
        if self.ctx.state.toast.is_none() {
            self.ctx.state.toast = self.toasts.pop_front();
            if self.ctx.state.toast.is_some() {
                let ms = match &self.ctx.state.toast {
                    Some(t) if t.stay => TOAST_STAY,
                    _ if self.toasts.is_empty() => TOAST_MS,
                    _ => TOAST_SHORT,
                };
                self.later(T_TOAST, ms);
            }
        }
        self.ctx.state.toasts_more = self.toasts.len();
        self.changed();
        if self.tuck {
            self.place();
        }
    }

    /// Pencere yonetici olarak acilmis: Windows baska programlarin ona dokunmasina izin vermez.
    fn denied(&mut self) {
        self.reply(Toast::new("Buğu", "Bu pencereye dokunamadım", "Yönetici olarak açılmış, kendi üstünden yönet", Icon::Lock));
    }

    fn toast_done(&mut self) {
        self.stop_timer(T_TOAST);
        self.ctx.state.toast = None;
        self.next_toast();
    }

    /// Oyundan ya da tam ekrandan donuldu.
    fn back(&mut self) {
        if self.quiet() {
            return self.next_toast();
        }
        match std::mem::take(&mut self.missed) {
            0 => self.next_toast(),
            n => {
                let t = if n == 1 { "Bu arada 1 bildirim geldi".into() } else { format!("Bu arada {n} bildirim geldi") };
                self.say(Toast::new("Buğu", t, "Görmek için tıkla", Icon::Bell).on_click(Action::Notifications));
            }
        }
    }

    fn notes_came(&mut self) {
        while let Ok(o) = self.notes.1.try_recv() {
            match o {
                toast::Out::Waiting(v) => {
                    self.seen_notes.retain(|i| v.iter().any(|p| p.id == *i));
                    if !std::mem::replace(&mut self.notes_known, true) {
                        self.seen_notes.extend(v.iter().map(|p| p.id));
                    }
                    self.waiting = v;
                    if self.read_marks() {
                        self.changed();
                    }
                }
                // Ada kapaliyken bildirimler yalnizca dock'taki sayi icin dinlenir.
                toast::Out::Note(_) if !self.ctx.cfg.island => {}
                toast::Out::Note(_) if self.quiet() || self.tuck => self.missed += 1,
                toast::Out::Note(n) => {
                    let _ = self.jobs.send(worker::Job::Note(n, (40.0 * self.scrs.max_scale()).ceil() as u32));
                }
                toast::Out::Access(ok) => {
                    if !self.tell_access {
                        continue;
                    }
                    // Izin sonradan verilirse o da soylensin.
                    self.tell_access = !ok;
                    let (title, body) = if ok {
                        ("Bildirimler artık adada", "Çift görünmesin diye Rahatsız Etme'yi aç")
                    } else {
                        ("Windows bildirimlere izin vermedi", "İzin ayarını açmak için tıkla")
                    };
                    let page = if ok { "ms-settings:notifications" } else { "ms-settings:privacy-notifications" };
                    self.say(Toast::new("Buğu", title, body, Icon::Bell).on_click(Action::Open(page.into())));
                }
            }
        }
    }

    // ---- hatirlatmalar ----

    /// Program kapaliyken gecen hatirlatmalar da soylensin: not dosyasinin son yazildigi andan basla.
    fn reminded(&self) -> i64 {
        let now = remind::minutes(&status::clock().0);
        let age = std::fs::metadata(notes_file()).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        now - age.map_or(0, |a| (a.as_secs() / 60).min(24 * 60) as i64)
    }

    fn remind(&mut self) {
        let c = &self.ctx.state.clock;
        let now = remind::minutes(c);
        let last = std::mem::replace(&mut self.last_min, now);
        if now <= last {
            return;
        }
        let year = c.year as i32;
        let late: Vec<String> = self.snoozed.iter().filter(|s| s.1 <= now).map(|s| s.0.clone()).collect();
        self.snoozed.retain(|s| s.1 > now);
        let mut v: Vec<(String, remind::When)> = Vec::new();
        for i in &mut self.ctx.state.notes.items {
            let Some(w) = remind::find(&i.text) else { continue };
            // "Her pazartesi" isaretlenmis olsa da haftaya yeniden baslar.
            let due = remind::due(w, last, now, year) && (!i.done || w.week != 0);
            if due || !i.done && late.contains(&i.text) {
                i.done = false;
                v.push((i.text.clone(), w));
            }
        }
        if v.is_empty() {
            return;
        }
        // Dosyanin tarihi ilerlesin ki yeniden acilista ayni hatirlatma bir daha gelmesin.
        self.save_notes();
        chime(true);
        for (text, w) in v {
            let t = Toast::new(&format!("Hatırlatma · {}", remind::label(w)), remind::title(&text), "Bitti saymak için tıkla", Icon::Alarm);
            let extra = Some((format!("{SNOOZE} dk ertele"), Box::new(Action::Snooze(text.clone()))));
            self.say(Toast { stay: true, extra, ..t.on_click(Action::FinishNote(text)) });
        }
        self.changed();
    }

    // ---- yardimcilar: Alt ile tasima, mikrofon ve kamera ----

    /// Ayara ve oyuna gore is parcaciklarini acar ya da kapatir.
    fn helpers(&mut self) {
        let c = &self.ctx.cfg;
        if !c.alt_move || self.busy || self.ctx.state.game {
            self.grab = None;
        } else if self.grab.is_none() {
            self.grab = grab::start(c.alt_skip.clone());
        }
        keys::OURS_ON.store(c.win_keys, std::sync::atomic::Ordering::Relaxed);
        if !c.win_keys && self.grab.is_none() {
            self.keys = None;
        } else if self.keys.is_none() {
            self.keys = keys::start(Target::new(self.core), M_KEYS);
        }
        if !c.privacy {
            self.privacy = None;
            self.privacy_seen = None;
            self.ctx.state.uses.clear();
            self.changed();
        } else if self.privacy.is_none() {
            self.privacy = privacy::start(Target::new(self.core), M_PRIVACY);
        }
    }

    fn privacy_changed(&mut self) {
        let Some(p) = &self.privacy else { return };
        let new = p.out.lock().unwrap().clone();
        let old = std::mem::replace(&mut self.ctx.state.uses, new.clone());
        self.changed();
        let Some(seen) = &mut self.privacy_seen else {
            self.privacy_seen = Some(HashMap::new());
            return;
        };
        let mut say = Vec::new();
        for u in &new {
            let was = old.iter().find(|o| o.key == u.key);
            let (mic, cam) = (u.mic && !was.is_some_and(|w| w.mic), u.cam && !was.is_some_and(|w| w.cam));
            if !mic && !cam || seen.get(&u.key).is_some_and(|t| t.elapsed() < PRIVACY_EVERY) {
                continue;
            }
            seen.insert(u.key.clone(), Instant::now());
            say.push((u.name.clone(), mic, cam));
        }
        if self.quiet() {
            return;
        }
        for (name, mic, cam) in say {
            let what = match (mic, cam) {
                (true, true) => "mikrofonunu ve kameranı",
                (true, _) => "mikrofonunu",
                _ => "kameranı",
            };
            let title = format!("{name} {what} açtı");
            self.say(match (mic, self.ctx.state.mic_off) {
                (true, false) => Toast::new("Mikrofon", title, "Susturmak için tıkla", Icon::Mic).on_click(Action::ToggleMic),
                (true, true) => Toast::new("Mikrofon", title, "Mikrofonun kapalı, seni duymuyor", Icon::MicOff),
                _ => Toast::new("Kamera", title, "Kullanırken adada yeşil simge durur", Icon::Camera),
            });
        }
    }

    /// Mikrofon takildi ya da cikti. Mikrofon kapaliyken yeni takilan da kapali kalir.
    fn mic_device(&mut self) {
        if let Some(a) = &mut self.audio {
            a.rebind_mic();
            if self.ctx.state.mic_off {
                a.set_mic(true);
            }
        }
        self.mic_changed();
    }

    fn mic_changed(&mut self) {
        let off = self.audio.as_ref().is_some_and(|a| a.mic_off());
        let level = self.audio.as_ref().and_then(|a| a.mic_level());
        if (off, level) != (self.ctx.state.mic_off, self.ctx.state.mic) {
            (self.ctx.state.mic_off, self.ctx.state.mic) = (off, level);
            self.changed();
        }
    }

    // ---- kulaklik ----

    fn gear_came(&mut self, new: Option<Headset>) {
        let quiet = std::mem::take(&mut self.gear_quiet) || self.quiet();
        let old = std::mem::replace(&mut self.ctx.state.headset, new.clone());
        let Some(h) = new else {
            self.gear_low = false;
            // Yeni baglanan kulaklik sarjini biraz gec bildirir; bir kez daha bak.
            if self.gear_tries > 0 {
                self.gear_tries -= 1;
                self.later(T_GEAR, GEAR_RETRY);
            }
            if old.is_some() {
                self.changed();
            }
            return;
        };
        self.later(T_GEAR, GEAR_EVERY);
        self.changed();
        let joined = old.is_none_or(|o| o.name != h.name);
        let low = h.percent <= GEAR_LOW && !std::mem::replace(&mut self.gear_low, h.percent <= GEAR_LOW);
        if quiet || !joined && !low {
            return;
        }
        let head = if joined { "Kulaklık bağlandı" } else { "Kulaklığın şarjı azaldı" };
        self.say(Toast::new(head, h.name, format!("Şarjı %{}", h.percent), Icon::Headphones));
    }

    // ---- sarki sozleri ----

    /// Calan sarki degistiyse sozunu bellekten koyar ya da birazdan sormak uzere sayac kurar.
    fn song_changed(&mut self) {
        let on = self.ctx.cfg.lyrics && !self.hidden;
        let (key, dur) = match &self.ctx.state.media {
            Some(m) if on => (format!("{}\n{}", m.title, m.artist), m.dur),
            _ => (String::new(), 0.0),
        };
        if key != self.song {
            self.stop_timer(T_SONG);
            (self.song, self.song_dur, self.song_tries) = (key, f64::NAN, 0);
            self.ctx.state.words = match self.songs.iter().rev().find(|s| s.0 == self.song) {
                _ if self.song.is_empty() => Words::None,
                Some((_, d, w)) => {
                    self.song_dur = *d;
                    w.clone()
                }
                None => {
                    self.later(T_SONG, SONG_WAIT);
                    Words::Loading
                }
            };
            self.changed();
        }
        // Uygulamalar yeni sarkinin adini suresinden once bildirebilir: eski sureyle sorulduysa bir daha sorulur.
        if !self.song.is_empty() && !self.song_busy && dur > 1.0 && (dur - self.song_dur).abs() > 2.0 && self.song_tries < SONG_TRIES {
            if !matches!(self.ctx.state.words, Words::Lines(_)) {
                self.ctx.state.words = Words::Loading;
                self.changed();
            }
            self.later(T_SONG, 300);
        }
        self.line_timer();
    }

    fn song_ask(&mut self) {
        self.stop_timer(T_SONG);
        let Some(m) = self.ctx.state.media.as_ref().filter(|_| !self.song.is_empty() && !self.song_busy) else { return };
        self.song_dur = m.dur;
        if lyrics::clip(m.dur) {
            // Kisa video: adi hicbir yere sorulmaz. Sure sonradan duzelirse `song_changed` yine sorar.
            self.ctx.state.words = Words::Missing;
            return self.changed();
        }
        self.song_busy = true;
        self.song_tries += 1;
        let all = lyrics::guesses(&m.title, &m.artist, m.dur);
        words::ask(Target::new(self.core), M_WORDS, self.words.0.clone(), self.song.clone(), m.dur, all);
    }

    fn song_came(&mut self) {
        while let Ok((key, dur, w)) = self.words.1.try_recv() {
            self.song_busy = false;
            let failed = matches!(w, Words::Failed);
            if !failed {
                self.songs.retain(|s| s.0 != key);
                self.songs.push_back((key.clone(), dur, w.clone()));
                if self.songs.len() > SONGS {
                    self.songs.pop_front();
                }
            }
            if key == self.song {
                self.ctx.state.words = w;
                if failed && self.song_tries < SONG_TRIES {
                    // Internet bir an gitmis olabilir.
                    self.later(T_SONG, 4000 * self.song_tries);
                }
            } else if matches!(self.ctx.state.words, Words::Loading) {
                // Beklerken sarki degisti: simdi sonuncuyu sor.
                self.song_ask();
            }
        }
        self.changed();
        self.song_changed();
    }

    /// Kelimeler oynarken sik sik, onun disinda yalnizca bir sonraki kelimenin ya da satirin vaktinde uyanir.
    fn line_timer(&self) {
        let s = &self.ctx.state;
        let wait = match (&s.media, &s.words) {
            (Some(m), Words::Lines(l)) if m.playing && !self.hidden => {
                let pos = m.elapsed(Instant::now());
                if !self.wins.iter().any(|w| !w.away && !w.buried && w.surf.sings()) {
                    lyrics::next_in(l, pos)
                } else if lyrics::lively(l, pos) {
                    Some(lyrics::next_in(l, pos).unwrap_or(1.0).min(0.028))
                } else {
                    lyrics::wake_in(l, pos)
                }
            }
            _ => None,
        };
        match wait {
            Some(t) => self.later(T_LINE, (t * 1000.0).ceil().clamp(15.0, 3.6e6) as u32 + 4),
            None => self.stop_timer(T_LINE),
        }
    }

    /// Isiklari ve pengueni ilerletir. Ortada oynayan yoksa ya da bilgisayara dokunulmuyorsa yalnizca arada bir bakar.
    fn play_tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(std::mem::replace(&mut self.played, now)).as_secs_f32();
        let mut next: Option<u32> = None;
        if !self.hidden && !self.locked && idle() < 20_000 {
            self.ctx.now = now;
            self.each(|w, ctx| {
                if let Some(ms) = w.surf.plays(ctx).filter(|_| !w.away && !w.buried) {
                    w.surf.play(ctx, dt);
                    w.dirty = true;
                    next = Some(next.map_or(ms, |n| n.min(ms)));
                }
            });
        }
        self.later(T_PLAY, next.unwrap_or(500));
    }

    fn line_tick(&mut self) {
        self.ctx.now = Instant::now();
        let line = self.ctx.state.verse(self.ctx.now).map(|v| v.0);
        if std::mem::replace(&mut self.song_line, line) != line {
            self.changed();
        } else {
            self.wins.iter_mut().filter(|w| !w.away && !w.buried && w.surf.sings()).for_each(|w| w.dirty = true);
        }
        self.line_timer();
    }

    // ---- hep ustte ve yazi okuma ----

    fn toggle_top(&mut self, windows: &[isize]) {
        let Some(on) = apps::toggle_top(windows, self.ctx.cfg.accent) else {
            return self.reply(Toast::new("Hep üstte", "Bu pencere değiştirilemedi", "Yönetici olarak açılmış olabilir", Icon::Pin));
        };
        let name = windows.first().map(|h| apps::title(*h)).unwrap_or_default();
        let head = if on { "Artık hep üstte" } else { "Artık hep üstte değil" };
        self.reply(Toast::new("Hep üstte", head, name, Icon::Pin));
    }

    fn read_screen(&mut self, want: ocr::Want) {
        let open = self.wins.iter().any(|w| w.panel.is_some());
        self.close_panel();
        let k = self.ctx.scale;
        let (t, icon) = match want {
            ocr::Want::Text => ("Yazının üstünü çiz   ·   Esc vazgeçer", Icon::Scan),
            ocr::Want::Shot => ("Sormak istediğin yeri çiz   ·   Esc vazgeçer", Icon::Sparkle),
            ocr::Want::Color => ("Rengin üstüne tıkla   ·   Esc vazgeçer", Icon::Picker),
        };
        let (h, pad) = (38.0, 18.0);
        let l = self.text.line(t, 14.0 * k, crate::text::Weight::SemiBold);
        let w = l.width / k + 2.0 * pad + 26.0;
        let Some(mut m) = tiny_skia::Pixmap::new((w * k).ceil() as u32, (h * k).ceil() as u32) else { return };
        let mut cache = crate::gfx::GlassCache::default();
        let (pw, ph) = (m.width(), m.height());
        if let Some(mut c) = crate::gfx::Canvas::new(m.data_mut(), pw, ph, k, (0.0, 0.0), &mut self.text, &mut cache) {
            c.fill(crate::gfx::Rect::new(0.0, 0.0, w, h), h / 2.0, Rgba(18, 16, 26, 0.94));
            c.icon(icon, (pad + 7.0, h / 2.0), 17.0, self.ctx.cfg.accent);
            c.draw(&l, pad + 26.0, h / 2.0, crate::gfx::WHITE);
        }
        let (left, top) = self.scrs.origin();
        let at = (left + ((self.ctx.screen.0 - w) / 2.0 * k) as i32, top + (64.0 * k) as i32);
        // Acik panel kapanma hareketini bitirsin ki resme girmesin.
        let wait = Duration::from_millis(if open { 380 } else { 0 });
        ocr::start(want, Target::new(self.core), M_READ, self.read.0.clone(), m, at, self.ctx.cfg.accent, k, wait);
    }

    fn read_came(&mut self) {
        while let Ok(o) = self.read.1.try_recv() {
            let t = match o {
                ocr::Out::Shot(p) => {
                    self.ctx.state.talk.shot = Some(p.into());
                    if !self.wins.iter().any(|w| w.panel == Some(Panel::Ask) && !w.closing()) {
                        self.act(Action::Panel(Panel::Ask));
                    }
                    self.changed();
                    continue;
                }
                ocr::Out::Color(r, g, b) => {
                    let s = format!("#{r:02X}{g:02X}{b:02X}");
                    let ok = put_clipboard(self.core, &s);
                    Toast::new("Renk", format!("{s} {}", if ok { "kopyalandı" } else { "kopyalanamadı" }), format!("rgb({r}, {g}, {b})"), Icon::Picker)
                }
                ocr::Out::Text(s) => {
                    let ok = put_clipboard(self.core, &s);
                    if self.hidden && ok {
                        // Tam ekranda ada gorunmez; sesle haber ver.
                        chime(true);
                        continue;
                    }
                    let one = s.split_whitespace().collect::<Vec<_>>().join(" ");
                    Toast::new("Ekrandaki yazı", if ok { "Kopyalandı" } else { "Kopyalanamadı, bir daha dene" }, one, Icon::Scan)
                }
                ocr::Out::Empty => Toast::new("Ekrandaki yazı", "Burada yazı bulamadım", "Biraz daha geniş seçmeyi dene", Icon::Scan),
                ocr::Out::NoEngine => Toast::new("Ekrandaki yazı", "Windows'un yazı okuyucusu yok", "Dil ayarından eklemek için tıkla", Icon::Scan)
                    .on_click(Action::Open("ms-settings:regionlanguage".into())),
            };
            if !self.hidden {
                self.reply(t);
            }
        }
    }

    // ---- dosya rafi ----

    fn load_shelf(&mut self) {
        let s = std::fs::read(shelf::file()).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let v: Vec<String> = s.lines().map(String::from).collect();
        put_on_shelf(&mut self.ctx.state.shelf, &v);
        self.shelf_icons();
    }

    fn shelf_icons(&self) {
        let px = (48.0 * self.scrs.max_scale()).ceil() as u32;
        for i in self.ctx.state.shelf.iter().filter(|i| i.icon.is_none()) {
            let _ = self.jobs.send(worker::Job::Thumb(i.path.clone(), px));
        }
    }

    fn shelf_changed(&mut self) {
        let s: String = self.ctx.state.shelf.iter().map(|i| format!("{}\r\n", i.path)).collect();
        let f = shelf::file();
        let _ = if s.is_empty() { std::fs::remove_file(f) } else { std::fs::write(f, s) };
        self.changed();
    }

    fn drag_out(&mut self, n: Option<usize>) {
        let v: Vec<String> = match n {
            Some(n) => self.ctx.state.shelf.get(n).map(|i| i.path.clone()).into_iter().collect(),
            None => self.ctx.state.shelf.iter().map(|i| i.path.clone()).collect(),
        };
        let v: Vec<String> = v.into_iter().filter(|p| !shelf::gone(p)).collect();
        // Fare artik Windows'un suruklemesine ait; bizdeki basili durumu birak.
        for w in &mut self.wins {
            (w.pressed, w.tracking) = (false, false);
        }
        unsafe {
            let _ = ReleaseCapture();
        }
        let done = !v.is_empty() && shelf::drag_out(self.core, &v);
        self.ctx.state.shelf.retain(|i| !(done && v.contains(&i.path)) && !shelf::gone(&i.path));
        self.each(|w, ctx| w.dirty |= w.surf.hover(ctx, None));
        self.shelf_changed();
    }

    // ---- oyun modu ----

    fn set_game(&mut self, on: bool) {
        self.game_auto = false;
        if on == self.ctx.state.game {
            return;
        }
        self.ctx.state.game = on;
        if on { game::start() } else { game::restore() }
        game::awake(on || self.ctx.state.awake);
        game::step_back(on && self.busy);
        self.helpers();
        self.changed();
        if !on {
            self.back();
        }
    }

    fn check_fullscreen(&mut self) {
        let mut any = false;
        for s in &mut self.scrs.list {
            let full = apps::fullscreen(s.rect, s.mon, &mut s.big);
            any |= std::mem::replace(&mut s.full, full) != full;
        }
        let peek = taskbar::peeking() && self.ctx.cfg.hide_taskbar;
        if !any && peek == self.peek {
            return;
        }
        self.peek = peek;
        let was = (self.busy, self.hidden);
        (self.busy, self.hidden) = (self.scrs.any_full(), self.scrs.all_full());
        keys::OFF.store(self.front_full(), std::sync::atomic::Ordering::Relaxed);
        self.drop_card();
        // Tam ekran acilmasi ya da kapanmasi; asil cubuga bakmak da buraya duser.
        self.tuck_tick();
        self.media_timer();
        self.cover_tick();
        if was != (self.busy, self.hidden) {
            self.full_changed(was.0);
        }
    }

    /// Hangi parca hangi ekranda, gorunur mu?
    fn place(&mut self) {
        let s = &self.scrs;
        let free = s.free();
        let open = s.open();
        self.home = free.or(open).unwrap_or(0);
        self.tuck = free.is_none();
        // Hicbir ekranin ustu bos degilken Windows bildirimleri adayi cikarmaz, Buğu'nun kendi haberleri cikarir.
        let news = self.level || self.ctx.state.toast.as_ref().is_some_and(|t| t.stay || t.now);
        let mut any = false;
        for w in &mut self.wins {
            let (full, tuck) = (s.list[w.scr].full, s.list[w.scr].tuck);
            let on = if w.panel.is_some() || w.card || w.menu {
                !full
            } else if w.widget.is_some() {
                // Buyutulmus uygulama masaustunu zaten orter; bosuna cizilmesin.
                !full && !tuck
            } else if w.surf.strip() {
                !full && s.list[w.scr].strip
            } else if w.surf.each_screen() {
                // Asil cubuga bakarken ana ekranin altindakiler cekilir, ustteki bar kalir.
                let low = w.low || tuck;
                !full && !(low && self.peek && w.scr == 0) && !(tuck && !self.ctx.cfg.dock)
            } else if self.ctx.cfg.islands && w.surf.shows_news() {
                // Her ekranin kendi adasi vardir ve yerinden kalkmaz. Hicbir ekranin ustu bos degilken
                // Buğu'nun haberini yalnizca biri soyler.
                let held = !w.away && w.surf.held();
                !full && (!tuck || held || news && free.is_none() && open == Some(w.scr))
            } else {
                let held = !w.away && !full && w.surf.held();
                let to = if w.floating {
                    if s.list.get(w.base).is_some_and(|b| !b.full) { Some(w.base) } else { open }
                } else if held && (free.is_some() || w.surf.shows_news()) {
                    // Kullanici su an adayla ilgileniyor: elinin altindan kacmasin.
                    Some(w.scr)
                } else if w.surf.shows_news() && news {
                    free.or(open)
                } else {
                    free
                };
                if let Some(n) = to {
                    w.go(n);
                }
                to.is_some()
            };
            any |= w.set_visible(on);
        }
        self.video_play();
        // Kapanirken gizlenen panel hareketini bitiremez; oyundan donunce yeniden acilirdi.
        let before = self.wins.len();
        self.wins.retain(|w| w.panel.is_none() || !w.away);
        if self.wins.len() != before && !self.wins.iter().any(|w| w.panel.is_some()) {
            self.panel_gone();
        }
        if any {
            self.media_timer();
            self.vitals_timer();
        }
    }

    /// Hep ustte tutulan bir uygulama dock'un ve kosenin onune gecebilir; o zaman ekranin altina
    /// gelen fareyi hicbir parca goremez. Parcalar kendi siralariyla yeniden one alinir.
    fn stay_on_top(&self) {
        let front = unsafe { GetForegroundWindow() };
        if front.is_invalid() || !apps::on_top(front.0 as isize) || apps::pid(front) == std::process::id() || tray_window(front) || !apps::is_app_window(front) {
            return;
        }
        let ours = |w: &&Win| !w.away && w.widget.is_none() && apps::on_top(w.hwnd.0 as isize);
        for w in self.wins.iter().filter(ours) {
            unsafe {
                let _ = SetWindowPos(w.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    fn tuck_later(&self) {
        // Bir ekranda oyun varken ve bilgisayara dokunulmazken daha seyrek bakilir.
        self.later(T_TUCK, if self.busy || idle() > 5000 { TUCK_IDLE } else { TUCK_MS });
    }

    /// Buyutulmus uygulama var mi diye bakar.
    /// Hangi widget'in ustu acik? Yalnizca onlarin arkasi okunur, digerleri son goruntusuyle kalir.
    fn cover_tick(&mut self) {
        if !self.wins.iter().any(|w| w.widget.is_some()) {
            return;
        }
        let tops: Vec<RECT> = apps::windows()
            .into_iter()
            .filter(|h| !unsafe { IsIconic(*h) }.as_bool())
            .filter_map(|h| {
                let mut r = RECT::default();
                unsafe { GetWindowRect(h, &mut r) }.ok().map(|_| r)
            })
            .collect();
        for w in self.wins.iter_mut().filter(|w| w.widget.is_some()) {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(w.hwnd, &mut r) };
            w.covered = !w.raised() && tops.iter().any(|t| t.left < r.right && t.right > r.left && t.top < r.bottom && t.bottom > r.top);
            w.buried = !w.raised() && tops.iter().any(|t| t.left <= r.left && t.right >= r.right && t.top <= r.top && t.bottom >= r.bottom);
        }
    }

    fn tuck_tick(&mut self) {
        self.cover_tick();
        let was = self.tuck;
        let old: Vec<bool> = self.scrs.list.iter().map(|s| s.tuck).collect();
        let old_strip: Vec<bool> = self.scrs.list.iter().map(|s| s.strip).collect();
        let tuck = self.ctx.cfg.tuck;
        // Bar yerinde kaliyorsa buyuk pencere onun altindan baslar; ayrilan yer yoksa serit de olmaz.
        let room = if tuck || !self.ctx.cfg.reserve { 0.0 } else { ui::reserved_top(&self.ctx) };
        if !tuck && room == 0.0 || self.hidden {
            self.stop_timer(T_TUCK);
            if !self.hidden {
                self.scrs.list.iter_mut().for_each(|s| (s.tuck, s.strip) = (false, false));
            }
        } else {
            let top = |s: &screens::Screen| RECT { top: s.rect.top + (room * s.scale).ceil() as i32, ..s.rect };
            let list: Vec<_> = self.scrs.list.iter().map(|s| (top(s), s.mon)).collect();
            for (s, t) in self.scrs.list.iter_mut().zip(apps::maximized(&list)) {
                (s.tuck, s.strip) = (t && tuck, t && !tuck);
            }
            self.tuck_later();
        }
        if self.scrs.list.iter().zip(&old_strip).any(|(s, o)| s.strip != *o) {
            self.scrs.fit(&mut self.ctx);
            // Bar ve ada camdan siyaha ya da siyahtan cama doner.
            for w in self.wins.iter_mut().filter(|w| self.scrs.list[w.scr].strip != old_strip[w.scr]) {
                w.dirty = true;
                if w.bare() {
                    w.behind = None;
                }
            }
        }
        if self.scrs.list.iter().zip(&old).any(|(s, o)| s.tuck != *o) {
            self.scrs.fit(&mut self.ctx);
            for w in &mut self.wins {
                let tuck = self.scrs.list[w.scr].tuck;
                if old[w.scr] == tuck {
                } else if w.surf.each_screen() && !w.low {
                    w.resettle(tuck && self.ctx.cfg.dock);
                } else {
                    // Acik panel de cubugun yeni yerine gecer.
                    w.dirty |= w.panel.is_some();
                }
            }
        }
        self.place();
        if was && !self.tuck {
            // Bu arada gelen bildirimleri soyle.
            self.back();
        }
    }

    /// `was`: onceden bir ekranda tam ekran bir sey var miydi?
    fn full_changed(&mut self, was: bool) {
        let full = self.busy;
        self.helpers();
        self.song_changed();
        if let Some(l) = &self.note_link {
            let _ = l.tx.send(toast::Cmd::Slow(self.hidden));
        }
        if full && !was && self.ctx.cfg.auto_game && !self.ctx.state.game && apps::front_exe().is_none_or(|e| game::is_game(&e)) {
            self.set_game(true);
            self.game_auto = true;
        } else if !full && self.game_auto {
            return self.set_game(false);
        }
        if self.ctx.state.game {
            game::step_back(full);
        }
        if !self.hidden {
            self.back();
        }
    }

    // ---- olaylar ----

    fn handle(&mut self, e: Event) {
        if e.msg == M_TRAY {
            taskbar::shown_again(e.hwnd);
            return;
        }
        if e.msg == M_FRONT {
            return self.front_changed(e.hwnd);
        }
        if e.msg == M_MINI {
            return self.minimized(e.hwnd.0 as isize);
        }
        if e.msg == M_SCAN {
            return self.scan_in(60);
        }
        if e.msg == M_DRAG {
            self.ctx.state.dropping = (e.w > 0).then_some(e.w);
            if let Some(w) = self.wins.iter().find(|w| w.hwnd == e.hwnd) {
                self.ctx.state.drop_at = w.scr;
            }
            return self.changed();
        }
        if e.msg == M_DROP {
            self.ctx.state.dropping = None;
            put_on_shelf(&mut self.ctx.state.shelf, &shelf::dropped());
            self.shelf_icons();
            return self.shelf_changed();
        }
        if e.msg == M_CARRY || e.msg == M_LAND {
            return self.carry(e);
        }
        if e.hwnd == self.core {
            return self.handle_core(e);
        }
        let Some(n) = self.wins.iter().position(|w| w.hwnd == e.hwnd) else { return };
        let w = &mut self.wins[n];
        if e.msg == WM_MOUSEMOVE && w.pressed && (w.floating || w.widget.is_some()) && w.surf.moved() {
            // Not kutusu ya da widget obur ekrana suruklendi.
            let p = (w.pos.0 + (e.l as i16) as i32, w.pos.1 + ((e.l >> 16) as i16) as i32);
            if let Some(n) = self.scrs.under(p).filter(|n| !self.scrs.list[*n].full) {
                (w.scr, w.base) = (n, n);
            }
        }
        if matches!(e.msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) && !w.menu && self.menu_for.is_some() {
            // Dock odak almaz; ona tiklaninca menu kendiliginden kapanmazdi.
            self.close_menu(true);
        }
        let w = &mut self.wins[n];
        self.scrs.enter(&mut self.ctx, w.scr);
        self.scrs.squeeze(&mut self.ctx, &*w.surf);
        let k = self.ctx.scale;
        let mut at = ((e.l as i16) as f32 / k, ((e.l >> 16) as i16) as f32 / k);
        let from = self.scrs.origin();
        let w = &mut self.wins[n];
        if w.pressed {
            // Suruklerken pencerenin kendisi de yer ve boy degistirir (dock, not kutusu); Windows'un
            // verdigi yer ise son cizilen haline goredir.
            let b = w.surf.bounds(&self.ctx);
            at.0 += (w.pos.0 - from.0) as f32 / k - b.x;
            at.1 += (w.pos.1 - from.1) as f32 / k - b.y;
        }
        let mut act = None;
        match e.msg {
            M_APPBAR => {
                match e.w as u32 {
                    ABN_FULLSCREENAPP => self.check_fullscreen(),
                    // Gorev cubugu ya da baska bir serit yer degistirdi; ust uste gelenler tek is olur.
                    ABN_POSCHANGED if self.ctx.cfg.reserve => self.later(T_FIT, 300),
                    _ => {}
                }
                return;
            }
            WM_MOUSEMOVE => {
                if !w.tracking {
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: w.hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe {
                        w.tracking = TrackMouseEvent(&mut t).is_ok();
                    }
                }
                if w.pressed && e.w & MK_LBUTTON.0 as usize == 0 {
                    // Tus baska yerde birakilmis, haberi gelmemis.
                    w.pressed = false;
                    w.surf.cancel(&self.ctx);
                    w.dirty = true;
                }
                // Klavyeyle gezerken Windows'un uydurdugu fare hareketi yeri kaydirmasin.
                let mouse = (w.pos.0 + (e.l as i16) as i32, w.pos.1 + ((e.l >> 16) as i16) as i32);
                let real = std::mem::replace(&mut w.mouse, mouse) != mouse;
                if w.focus.is_none() || real {
                    w.dirty |= w.focus.take().is_some() | w.surf.hover(&self.ctx, Some(at));
                }
                window::size_cursor(w.surf.resizes(&self.ctx));
                if w.pressed {
                    act = w.surf.drag(&self.ctx, at);
                    w.dirty |= w.surf.moved();
                }
                let (over, card) = (w.surf.over_app(&self.ctx), w.card);
                if let Some(o) = over {
                    self.aim(o.map(|(k, x)| (k, x * self.ctx.fit)));
                } else if card && !self.card_in {
                    self.card_in = true;
                    self.card_timer();
                }
            }
            windows::Win32::UI::Controls::WM_MOUSELEAVE => {
                w.tracking = false;
                window::size_cursor(false);
                w.dirty |= w.surf.hover(&self.ctx, None);
                let (over, card) = (w.surf.over_app(&self.ctx), w.card);
                if let Some(o) = over {
                    self.aim(o.map(|(k, x)| (k, x * self.ctx.fit)));
                } else if card {
                    self.card_in = false;
                    self.card_timer();
                }
            }
            WM_LBUTTONDOWN => {
                w.pressed = true;
                unsafe { SetCapture(w.hwnd) };
                (w.held, w.focus) = (w.surf.under(&self.ctx, at), None);
                act = w.surf.press(&self.ctx, at);
                w.dirty = true;
            }
            WM_LBUTTONUP if w.pressed => {
                w.pressed = false;
                unsafe {
                    let _ = ReleaseCapture();
                }
                // Basilan dugmenin disinda birakmak vazgecmektir.
                if w.surf.moved() || w.surf.under(&self.ctx, at) == w.held {
                    act = w.surf.click(&self.ctx, at, Button::Left);
                } else {
                    w.surf.cancel(&self.ctx);
                }
                w.dirty = true;
            }
            // Fare elimizden alindi (Alt+Tab, izin penceresi): basili kalmis gibi davranma.
            WM_CAPTURECHANGED if w.pressed && unsafe { GetCapture() } != w.hwnd => {
                w.pressed = false;
                w.surf.cancel(&self.ctx);
                w.dirty = true;
            }
            WM_RBUTTONUP | WM_MBUTTONUP if !w.pressed => {
                let b = if e.msg == WM_RBUTTONUP { Button::Right } else { Button::Middle };
                act = w.surf.click(&self.ctx, at, b);
                w.dirty = true;
            }
            WM_MOUSEWHEEL => {
                let turn = ((e.w >> 16) as i16) as i32;
                // Yon degisince birikeni unut.
                w.wheel = if w.wheel.signum() * turn < 0 { turn } else { w.wheel + turn };
                let steps = w.wheel / 120;
                w.wheel %= 120;
                let p = (
                    ((e.l as i16) as i32 - w.pos.0) as f32 / k,
                    (((e.l >> 16) as i16) as i32 - w.pos.1) as f32 / k,
                );
                if steps != 0 {
                    act = w.surf.wheel(&self.ctx, p, steps);
                    w.dirty |= w.floating || w.panel.is_some() || w.surf.shows_news();
                }
            }
            // Ctrl+V: pano yazisini tek tek yazilmis gibi aktar.
            WM_CHAR if e.w == 0x16 => {
                for c in clipboard().chars().take(300) {
                    let c = if c.is_control() { ' ' } else { c };
                    act = w.surf.key(&self.ctx, Key::Char(c)).or(act);
                }
                w.dirty = true;
            }
            WM_SETFOCUS | WM_KILLFOCUS => {
                act = w.surf.focus(&self.ctx, e.msg == WM_SETFOCUS);
                w.dirty |= w.floating;
            }
            // Ctrl+harf buraya boyle gelir; AltGr ile yazilan harfler kisayol sanilmaz.
            WM_CHAR if matches!(e.w, 0x01 | 0x03 | 0x18 | 0x1a) => {
                let k = match e.w {
                    0x01 => Edit::All,
                    0x03 => Edit::Copy,
                    0x18 => Edit::Cut,
                    _ => Edit::Undo,
                };
                act = w.surf.key(&self.ctx, Key::Edit(k));
                w.dirty = true;
            }
            WM_CHAR => {
                let mut c = e.w as u32;
                if (0xd800..0xdc00).contains(&c) {
                    w.high = c;
                } else {
                    if (0xdc00..0xe000).contains(&c) && w.high != 0 {
                        c = 0x10000 + ((w.high - 0xd800) << 10) + (c - 0xdc00);
                    }
                    w.high = 0;
                    if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
                        act = type_key(w, &self.ctx, Key::Char(c));
                        w.dirty = true;
                    }
                }
            }
            WM_KEYDOWN => {
                let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
                let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
                let go = |g| Some(Key::Edit(Edit::Go(g, shift)));
                let key = match VIRTUAL_KEY(e.w as u16) {
                    VK_ESCAPE => Some(Key::Esc),
                    VK_RETURN => Some(Key::Enter),
                    VK_BACK if ctrl => Some(Key::Edit(Edit::WordBack)),
                    VK_BACK => Some(Key::Back),
                    VK_DELETE if ctrl => Some(Key::Edit(Edit::WordDelete)),
                    VK_DELETE => Some(Key::Edit(Edit::Delete)),
                    VK_TAB => Some(Key::Tab(shift)),
                    VK_UP => Some(Key::Up),
                    VK_DOWN => Some(Key::Down),
                    VK_LEFT if ctrl => go(Go::WordLeft),
                    VK_RIGHT if ctrl => go(Go::WordRight),
                    VK_LEFT if shift => go(Go::Left),
                    VK_RIGHT if shift => go(Go::Right),
                    VK_LEFT => Some(Key::Left),
                    VK_RIGHT => Some(Key::Right),
                    VK_HOME => go(Go::Home),
                    VK_END => go(Go::End),
                    _ => None,
                };
                if let Some(key) = key {
                    act = type_key(w, &self.ctx, key);
                    w.dirty = true;
                }
            }
            // Menunun disina tiklandi.
            WM_ACTIVATE if e.w & 0xffff == 0 && w.menu && !w.closing() => {
                // Paneldeki bir seyin menusuydu ve panele donulmediyse panel de kapanir.
                let to = e.l;
                self.close_menu(false);
                if self.wins.iter().any(|w| w.panel.is_some() && !w.closing() && w.hwnd.0 as isize != to) {
                    self.close_panel();
                }
                return;
            }
            // Panelin disina tiklandi; kendi menusu acildiysa panel durur.
            WM_ACTIVATE if e.w & 0xffff == 0 && w.panel.is_some() && (self.menu_for.is_none() || e.l == 0) => act = Some(Action::ClosePanel),
            WM_CLOSE if w.panel.is_some() => act = Some(Action::ClosePanel),
            // Ada bir ekrandan obur ekrana gecince de gelir; yalnizca ayar gercekten degistiyse kur.
            WM_DPICHANGED if self.scrs.stale() => self.later(T_REBUILD, 250),
            _ => {}
        }
        self.scrs.fit(&mut self.ctx);
        // Adanin ozet sayfasi yeni acildiysa olcum hemen baslasin.
        if e.msg == WM_LBUTTONUP && !self.measuring && self.wants_vitals() {
            self.later(T_VITALS, 30);
        }
        if e.msg == WM_LBUTTONUP {
            self.measuring = self.wants_vitals();
        }
        if let Some(a) = act {
            self.act(a);
        }
        self.clip_view();
    }

    /// Panoda secilen resmin buyugu daha hazir degilse istenir.
    fn clip_view(&mut self) {
        let Some(w) = self.wins.iter_mut().find(|w| w.panel == Some(Panel::Clips) && !w.closing()) else { return };
        if let Some(a) = w.surf.needs(&self.ctx) {
            self.act(a);
        }
    }

    /// Disaridan bir dosya dock'un ustunde suruklenip birakiliyor.
    fn carry(&mut self, e: Event) {
        let Some(n) = self.wins.iter().position(|w| w.hwnd == e.hwnd) else { return };
        self.scrs.enter(&mut self.ctx, self.wins[n].scr);
        self.scrs.squeeze(&mut self.ctx, &*self.wins[n].surf);
        let (k, (left, top)) = (self.ctx.scale, self.scrs.origin());
        let w = &mut self.wins[n];
        let b = w.surf.bounds(&self.ctx);
        let at = (
            ((e.l as i16) as i32 - left) as f32 / k - b.x,
            (((e.l >> 16) as i16) as i32 - top) as f32 / k - b.y,
        );
        let over = e.w > 0 && e.msg == M_CARRY;
        self.ctx.state.carry = if over { shelf::carried() } else { Vec::new() };
        w.dirty = true;
        w.surf.hover(&self.ctx, over.then_some(at));
        shelf::want(over && w.surf.wants_files(&self.ctx));
        let app = w.surf.over_app(&self.ctx).flatten().map(|a| a.0).filter(|_| over);
        if app != self.lift {
            self.lift = app;
            if self.lift.is_some() { self.later(T_LIFT, LIFT_MS) } else { self.stop_timer(T_LIFT) }
        }
        if e.msg == M_LAND {
            let files = shelf::dropped();
            let act = if files.is_empty() { None } else { self.wins[n].surf.drop_files(&self.ctx, at, files) };
            self.scrs.fit(&mut self.ctx);
            if let Some(a) = act {
                self.act(a);
            }
        }
    }

    fn handle_core(&mut self, e: Event) {
        self.scrs.enter(&mut self.ctx, self.home);
        match e.msg {
            WM_TIMER => match e.w {
                T_CLOCK => self.tick_clock(),
                T_MEDIA => {
                    for w in &mut self.wins {
                        w.dirty |= w.surf.each_second();
                    }
                    if self.ctx.state.timer.is_some() {
                        self.media_timer();
                    }
                }
                T_TUCK => {
                    let shape = apps::front_shape();
                    if shape == std::mem::replace(&mut self.shape, shape) && !self.busy && self.skipped < TUCK_FULL {
                        self.skipped += 1;
                        return self.tuck_later();
                    }
                    self.skipped = 0;
                    self.stay_on_top();
                    // Odakta olmayan oyun kapandiysa bunu kimse haber vermez.
                    if self.busy {
                        self.check_fullscreen();
                    }
                    self.tuck_tick();
                }
                T_SCAN => {
                    self.stop_timer(T_SCAN);
                    self.scan_due = None;
                    let left = self.scan_last.take().map(|t| t.saturating_duration_since(Instant::now()));
                    if let Some(t) = left.filter(|t| t.as_millis() > 5) {
                        self.scan_in(t.as_millis() as u32);
                    }
                    self.scan();
                    self.stay_on_top();
                    self.check_fullscreen();
                    self.tuck_tick();
                    self.raise_widgets();
                }
                T_BLINK => {
                    self.stop_timer(T_BLINK);
                    if std::mem::take(&mut self.blinking) && self.lively() && self.ctx.state.timer.is_none() && self.ctx.state.toast.is_none() {
                        self.winks += 1;
                        self.ctx.state.wink = Some((self.winks, Instant::now()));
                        self.later(T_WINK, WINK_MS);
                    } else {
                        self.blink_timer();
                    }
                }
                T_WINK => self.wink_step(),
                T_VIDEO => self.video_tick(),
                T_CLIP => {
                    self.stop_timer(T_CLIP);
                    if self.clip_on {
                        clip::ask(Target::new(self.core), M_CLIP, self.clip_in.0.clone());
                    }
                }
                T_PASTE => {
                    self.stop_timer(T_PASTE);
                    // Yalnizca panel acilmadan once calisilan pencereye yapistir.
                    if !self.paste_to.is_invalid() && unsafe { GetForegroundWindow() } == self.paste_to {
                        tap(&[VK_CONTROL, VK_V]);
                    } else if !self.paste_to.is_invalid() && self.paste_tries < 5 {
                        // Pencere one gelmekte gecikti.
                        self.paste_tries += 1;
                        self.later(T_PASTE, 60);
                    }
                }
                T_HELLO => {
                    self.stop_timer(T_HELLO);
                    if self.ctx.state.hello.take().is_some() {
                        self.changed();
                    } else {
                        self.greet();
                    }
                }
                T_VITALS => {
                    self.ctx.state.vitals = self.meter.read();
                    self.each(|w, ctx| w.dirty |= w.surf.vitals() && w.surf.changed(ctx));
                    self.vitals_timer();
                }
                T_PEEK => {
                    self.away = if taskbar::in_use() || tray_open() { 0 } else { self.away + 1 };
                    if self.away >= 3 {
                        taskbar::peek(false);
                        self.check_fullscreen();
                    }
                    if !taskbar::peeking() {
                        self.stop_timer(T_PEEK);
                    }
                }
                T_CARD => {
                    self.stop_timer(T_CARD);
                    match self.card_want.clone() {
                        Some((k, x)) => self.open_card(k, x),
                        None if !self.card_in => self.close_card(),
                        None => {}
                    }
                }
                T_LIFT => {
                    self.stop_timer(T_LIFT);
                    let a = self.ctx.state.apps.iter().find(|a| Some(&a.key) == self.lift.as_ref());
                    if let Some(h) = a.and_then(|a| a.windows.first()) {
                        apps::show(*h);
                    }
                }
                T_ALARM => self.alarm(),
                T_TOAST => {
                    // Fare uzerindeyken ya da ada acikken haber kaybolmaz.
                    if self.wins.iter().any(|w| w.surf.held()) {
                        self.later(T_TOAST, 1500);
                    } else if self.ctx.state.toast.as_ref().is_some_and(|t| t.stay) && idle() > TOAST_STAY {
                        self.later(T_TOAST, TOAST_STAY);
                    } else {
                        self.toast_done();
                    }
                }
                T_RELOAD => {
                    self.stop_timer(T_RELOAD);
                    self.reload();
                }
                T_REBUILD => {
                    self.stop_timer(T_REBUILD);
                    self.rebuild();
                }
                T_LINE => self.line_tick(),
                T_PLAY => self.play_tick(),
                T_SONG => self.song_ask(),
                T_UPDATE => self.update_tick(),
                T_CALM => {
                    self.stop_timer(T_CALM);
                    self.scan_in(0);
                }
                T_GENIE => {
                    self.stop_timer(T_GENIE);
                    self.ctx.state.genie = None;
                    self.changed();
                }
                T_LOUD => {
                    self.stop_timer(T_LOUD);
                    self.level = false;
                    self.place();
                }
                T_FIT => {
                    self.stop_timer(T_FIT);
                    self.bars.iter_mut().for_each(|b| b.fit());
                    self.fit_later();
                }
                // Baslat menusu ilk basista dolu acilsin diye liste ve ilk simgeler onceden okunur.
                T_WARM => {
                    self.stop_timer(T_WARM);
                    let _ = self.jobs.send(worker::Job::Index);
                }
                T_GEAR => {
                    self.stop_timer(T_GEAR);
                    let _ = self.jobs.send(worker::Job::Gear);
                }
                _ => {}
            },
            // Oyunun icindeyken basilan Ctrl+Bosluk panel acip odagi oyundan almasin.
            WM_HOTKEY if matches!(e.w, 1 | 2 | 5..=7) && self.front_full() => {}
            WM_HOTKEY => match e.w {
                1 => self.act(Action::Panel(Panel::Launcher)),
                2 => self.act(Action::Panel(Panel::System)),
                3 => {
                    let h = unsafe { GetForegroundWindow() };
                    if apps::topable(h) {
                        self.toggle_top(&[h.0 as isize]);
                    }
                }
                4 => self.act(Action::ReadScreen),
                5..=7 => {
                    // Kisayoldaki Alt birakilinca alttaki programin menusu acilmasin: arada bos bir tus gecer.
                    tap(&[VIRTUAL_KEY(0xE8)]);
                    self.act(match e.w {
                        5 => Action::Panel(Panel::Clips),
                        6 => Action::AskShot,
                        _ => Action::PickColor,
                    });
                }
                9 => self.quit = true,
                _ => {}
            },
            WM_POWERBROADCAST => {
                // Uykudan uyaninca sayacin kalan suresi yeniden hesaplansin.
                self.arm();
                let b = status::battery();
                if b != self.ctx.state.battery {
                    self.ctx.state.battery = b;
                    self.changed();
                    self.video_play();
                }
            }
            WM_SETTINGCHANGE => {
                if e.w as u32 == SPI_SETCURSORS.0 {
                    // Baska bir program Windows'un oklarini geri yukledi: bizimkini yeniden ver.
                    self.arrow = None;
                    self.set_arrow();
                }
                if e.w as u32 == SPI_SETDESKWALLPAPER.0 {
                    self.wallpaper();
                }
                let d = status::dark();
                if d != self.ctx.state.dark {
                    self.ctx.state.dark = d;
                    self.changed();
                }
            }
            WM_WTSSESSION_CHANGE if e.w as u32 == WTS_SESSION_LOCK => {
                self.locked = true;
                self.video_play();
            }
            WM_WTSSESSION_CHANGE if e.w as u32 == WTS_SESSION_UNLOCK && std::mem::take(&mut self.locked) => {
                self.video_play();
                if self.ctx.state.hello.is_none() {
                    self.later(T_HELLO, 900);
                }
            }
            WM_WTSSESSION_CHANGE if e.w as u32 == WTS_SESSION_UNLOCK && self.ctx.state.hello.is_none() => self.later(T_HELLO, 900),
            WM_DISPLAYCHANGE => self.later(T_REBUILD, 400),
            // Kopyalayan program panoyu birakana kadar biraz bekle.
            WM_CLIPBOARDUPDATE => self.later(T_CLIP, 60),
            WM_CLOSE | M_QUIT => self.quit = true,
            M_MEDIA => {
                self.ctx.state.media = self.media.now.lock().unwrap().clone();
                self.changed();
                self.media_timer();
                self.song_changed();
            }
            M_VOLUME => {
                let v = self.audio.as_ref().and_then(|a| a.get());
                if v != self.ctx.state.volume {
                    self.ctx.state.volume = v;
                    if std::mem::take(&mut self.loud) {
                        self.ctx.state.loud += 1;
                    }
                    self.changed();
                }
            }
            M_BIN => self.ask_bin(),
            M_HIST => {
                while let Ok(h) = self.hist.1.try_recv() {
                    self.ctx.state.hist = Some(std::sync::Arc::new(h));
                }
                self.changed();
            }
            M_CLIP => {
                let mut new = false;
                while let Ok((mark, p)) = self.clip_big.1.try_recv() {
                    self.ctx.state.clip_big = Some((mark, std::sync::Arc::new(p)));
                    new = true;
                }
                while let Ok(c) = self.clip_in.1.try_recv() {
                    new |= self.clip_on && ui::clips::remember(&mut self.ctx.state.clips, c);
                }
                if new {
                    self.changed();
                    self.clip_view();
                }
            }
            M_MARK => {
                if self.read_marks() {
                    self.changed();
                }
            }
            M_BACK => {
                apps::front(e.w as isize);
                self.scan_in(60);
            }
            M_LENS => self.lens_came(),
            M_KEYS => self.pressed(keys::ALL[e.w.min(6)]),
            M_MIC => self.mic_changed(),
            M_MIC_DEVICE => self.mic_device(),
            M_GEAR => {
                self.mic_device();
                self.gear_tries = 1;
                self.later(T_GEAR, GEAR_WAIT);
            }
            M_PRIVACY => self.privacy_changed(),
            M_FILES => self.files_came(),
            M_UPDATE => self.update_came(),
            M_WORDS => self.song_came(),
            M_READ => self.read_came(),
            M_FAIL => {
                for t in worker::failed() {
                    let name = t.rsplit(['\\', '/']).next().unwrap_or(&t).to_string();
                    self.reply(Toast::new("Buğu", format!("{name} açılamadı"), "Silinmiş ya da taşınmış olabilir", Icon::App));
                }
            }
            M_DEVICE => {
                if let Some(a) = &mut self.audio {
                    a.rebind();
                    self.ctx.state.volume = a.get();
                    self.changed();
                }
                self.gear_tries = 1;
                self.later(T_GEAR, GEAR_WAIT);
            }
            M_NET => {
                let n = status::net();
                self.ctx.state.radios = status::radios();
                if n != self.ctx.state.net {
                    self.ctx.state.net = n;
                    self.changed();
                }
                if n != Net::Off && self.ctx.state.sky == Sky::Failed {
                    self.sky_try = None;
                    self.sky_tick();
                }
                if n != Net::Off && matches!(self.ctx.state.words, Words::Failed) {
                    self.song.clear();
                    self.song_changed();
                }
            }
            M_WORKER => {
                while let Ok(d) = self.done.try_recv() {
                    match d {
                        worker::Done::Icon(k, p) => {
                            self.tracker.icons.insert(k, p);
                            self.scan_in(20);
                        }
                        worker::Done::Bin(full) => {
                            let new = crate::art::get(if full { crate::art::Art::BinFull } else { crate::art::Art::Bin });
                            if !self.ctx.state.bin.as_ref().is_some_and(|b| std::sync::Arc::ptr_eq(b, &new)) {
                                self.ctx.state.bin = Some(new);
                                self.changed();
                                // Dock simgesini degisen veriyle birlikte alir.
                                self.wins.iter_mut().for_each(|w| w.dirty |= w.surf.each_screen());
                            }
                        }
                        worker::Done::EntryIcon(t, p) => {
                            match p {
                                Some(p) => drop(self.ctx.state.entry_icons.insert(t, p)),
                                None => drop(self.ctx.state.no_icon.insert(t)),
                            }
                            self.mark(Panel::Launcher);
                            self.mark(Panel::Start);
                        }
                        worker::Done::Wallpaper(r, b) => {
                            let Some(n) = self.scrs.list.iter().position(|s| s.rect == r) else { continue };
                            self.wall_came(n, b);
                            if self.ctx.cfg.live && !self.wall_want.contains(&n) {
                                self.wall_want.push(n);
                            }
                        }
                        worker::Done::Thumb(p, i) => {
                            for f in self.ctx.state.shelf.iter_mut().filter(|f| f.path == p) {
                                f.icon = Some(i.clone());
                            }
                            self.changed();
                        }
                        worker::Done::Gone(p) => {
                            self.ctx.state.shelf.retain(|f| f.path != p);
                            self.shelf_changed();
                        }
                        worker::Done::Note(..) if self.quiet() || self.tuck => self.missed += 1,
                        worker::Done::Note(n, icon) => self.queue(Toast {
                            id: 0,
                            act: Some(Box::new(Action::OpenNote(n.from, n.app.clone(), n.id))),
                            app: n.app,
                            title: n.title,
                            body: n.body,
                            icon,
                            glyph: Icon::Bell,
                            stay: false,
                            now: false,
                            extra: None,
                        }),
                        worker::Done::Gear(h) => self.gear_came(h),
                        worker::Done::Index(v) => {
                            self.ctx.state.entries = v.into();
                            self.changed();
                            let mut need: Vec<Action> = self.wins.iter_mut().filter_map(|w| w.surf.needs(&self.ctx)).collect();
                            if need.is_empty() && self.ctx.state.entry_icons.is_empty() {
                                need.extend(ui::panel(Panel::Start, &self.ctx).needs(&self.ctx));
                            }
                            need.into_iter().for_each(|a| self.act(a));
                        }
                    }
                }
            }
            M_SAMPLE => {
                if let Some(s) = &self.sampler {
                    let mut sys = s.out.lock().unwrap().clone();
                    self.asked.retain(|k| sys.rows.iter().any(|r| &r.key == k));
                    for r in &mut sys.rows {
                        r.asked = self.asked.contains(&r.key);
                    }
                    self.ctx.state.sys = sys;
                    if let Some(w) = self.wins.iter_mut().find(|w| w.panel == Some(Panel::System)) {
                        w.dirty |= w.surf.changed(&self.ctx);
                    }
                }
            }
            M_SKY => self.sky_done(),
            M_WALL => self.walls_came(),
            M_ANSWER => self.answer_came(),
            M_TOAST => self.notes_came(),
            M_MIX => {
                // Kaydirici cekilirken eski deger geri gelip titretmesin; bir saniye sonra zaten yenisi gelir.
                if self.mix_at.is_some_and(|t| t.elapsed() < Duration::from_millis(300)) {
                    return;
                }
                if let Some(m) = &self.mixer {
                    self.ctx.state.voices = m.out.lock().unwrap().clone();
                    self.ctx.state.voices_ready = true;
                    self.mark(Panel::Mixer);
                }
            }
            M_BRIGHT => {
                if let Some(b) = &self.bright {
                    self.ctx.state.brightness = *b.level.lock().unwrap();
                    self.mark(Panel::Quick);
                }
            }
            m if m == self.shell_msg => {
                match (e.w as u32) & 0x7fff {
                    HSHELL_WINDOWCREATED | HSHELL_WINDOWDESTROYED => self.scan_in(60),
                    HSHELL_WINDOWACTIVATED => self.front_changed(HWND(e.l as *mut _)),
                    HSHELL_REDRAW if e.w as u32 & HSHELL_HIGHBIT != 0 => {
                        self.tracker.flash(e.l);
                        self.scan_in(60);
                    }
                    HSHELL_REDRAW => {
                        // Baslik degisti: sayi da degismis olabilir.
                        if self.read_marks() {
                            self.changed();
                        }
                        if self.tracker.live(e.l) {
                            self.scan_in(700);
                        }
                    }
                    _ => {}
                }
            }
            // Explorer yeniden basladi: her seyi yeniden kaydet.
            m if m == self.explorer_msg => {
                unsafe {
                    let _ = RegisterShellHookWindow(self.core);
                }
                self.watch_tray();
                // Yeni cubugun ozelligi bos: yeniden sahiplen.
                self.band = None;
                self.later(T_REBUILD, 2500);
            }
            _ => {}
        }
    }

    fn pressed(&mut self, p: keys::Press) {
        use keys::Press::*;
        // Tus hangi ekranda calisiliyorsa panel orada acilsin.
        let front = unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) };
        if let Some(n) = self.scrs.list.iter().position(|s| s.mon == front).filter(|_| matches!(p, Start | Quick | Search | Clips)) {
            self.scrs.enter(&mut self.ctx, n);
        }
        match p {
            Start => self.act(Action::Panel(Panel::Start)),
            Quick => self.act(Action::Panel(Panel::Quick)),
            Search => self.act(Action::Panel(Panel::Launcher)),
            Clips => self.act(Action::Panel(Panel::Clips)),
            Louder | Softer | Mute => {
                self.act(match p {
                    Louder => Action::VolumeStep(1),
                    Softer => Action::VolumeStep(-1),
                    _ => Action::VolumeMute,
                });
                // En yuksekteyken de seviye gorunsun: o zaman Windows ses degisti demez.
                self.ctx.state.loud += 1;
                self.changed();
                self.level = true;
                self.place();
                self.later(T_LOUD, LOUD_MS);
            }
        }
    }

    /// Baska bir pencere one gecti: acik panel, odagi hic alamamis olsa da kapanir.
    fn step_aside(&mut self, h: HWND) {
        let new = self.opened.is_some_and(|t| t.elapsed() < Duration::from_millis(150));
        let open = self.wins.iter().any(|w| (w.panel.is_some() || w.menu) && !w.closing());
        if open && !new && !h.is_invalid() && apps::pid(h) != std::process::id() && unsafe { GetForegroundWindow() } == h {
            self.close_menu(false);
            self.close_panel();
        }
    }

    fn front_changed(&mut self, h: HWND) {
        self.step_aside(h);
        if unsafe { GetForegroundWindow() } == h && apps::pid(h) != std::process::id() {
            apps::uncover(h);
        }
        if taskbar::peeking() && !tray_window(h) && !h.is_invalid() {
            taskbar::peek(false);
            self.check_fullscreen();
        }
        self.scan_in(30);
    }

    fn mark(&mut self, p: Panel) {
        for w in &mut self.wins {
            w.dirty |= w.panel == Some(p);
        }
    }

    // ---- paneller ----

    fn close_panel(&mut self) {
        for w in &mut self.wins {
            if w.panel.is_some() {
                w.close();
            }
        }
        if self.ctx.state.panel.take().is_some() {
            self.changed();
        }
    }

    /// Kullanici su an oyunun ya da tam ekran videonun icinde mi?
    fn front_full(&self) -> bool {
        let all: Vec<RECT> = self.scrs.list.iter().map(|s| s.rect).collect();
        self.busy && apps::front_full(&all)
    }

    /// Panel tamamen kapandi: ona ait her seyi bellekten at.
    fn panel_gone(&mut self) {
        self.files = None;
        self.ctx.state.files = Vec::new();
        self.sampler = None;
        self.ctx.state.hist = None;
        self.ctx.state.clip_big = None;
        self.bright = None;
        self.mixer = None;
        self.ctx.state.voices = Vec::new();
        self.ctx.state.voices_ready = false;
        self.ctx.state.sys = Sys::default();
        self.ctx.state.brightness = None;
        self.ctx.state.places = Places::None;
        self.ctx.state.walls = Vec::new();
        self.ctx.state.online = Online::default();
    }

    /// Ekranin `b` altinda kalan kismi, su anki haliyle.
    fn behind(&self, b: crate::gfx::Rect) -> Option<Backdrop> {
        let (k, s) = (self.ctx.scale, self.scrs.cur().rect);
        // Bulaniklik kenardan da renk alir; pay birakilir.
        let more = 48;
        let x0 = ((b.x * k) as i32 - more).max(0);
        let y0 = ((b.y * k) as i32 - more).max(0);
        let r = RECT {
            left: s.left + x0,
            top: s.top + y0,
            right: (s.left + ((b.x + b.w) * k) as i32 + more).min(s.right),
            bottom: (s.top + ((b.y + b.h) * k) as i32 + more).min(s.bottom),
        };
        image::screen(r, (x0 as f32, y0 as f32), self.ctx.back.hue)
    }

    fn open_panel(&mut self, p: Panel) {
        let at = self.scrs.at;
        let same = self.wins.iter().any(|w| w.panel == Some(p) && w.scr == at && !w.closing());
        if same {
            return self.close_panel();
        }
        self.close_card();
        let swap = self.wins.iter().any(|w| w.panel.is_some());
        // Ayarlar'dan gecilen sayfada geri oku cikar.
        self.ctx.state.back = p != Panel::Settings && self.wins.iter().any(|w| w.panel == Some(Panel::Settings) && !w.closing());
        self.wins.retain(|w| w.panel.is_none());
        self.panel_gone();
        self.ctx.state.panel = None;
        if self.scrs.cur().full {
            return;
        }
        let ui_ = Target::new(self.core);
        match p {
            Panel::System => self.sampler = Some(sampler::start(ui_, M_SAMPLE)),
            Panel::Quick => self.bright = Some(worker::brightness(ui_, M_BRIGHT, self.scrs.cur().mon.0 as isize)),
            Panel::Launcher | Panel::Start => drop(self.jobs.send(worker::Job::Index)),
            Panel::Calendar | Panel::Weather => self.sky_tick(),
            Panel::Themes | Panel::Widgets | Panel::Style => {}
            Panel::Settings => self.ctx.state.boot = status::autostart(),
            Panel::Clips => {
                let h = unsafe { GetForegroundWindow() };
                self.paste_to = if apps::pid(h) == std::process::id() || desk::is(h) || tray_window(h) { HWND::default() } else { h };
            }
            Panel::Ask => self.ctx.state.talk.has_key = ask::has(crate::ask::service(&self.ctx.cfg.ai).key),
            Panel::Walls => {
                self.ctx.state.screens = self.scrs.list.len();
                self.ctx.state.old_wall = walls::has_old();
                let k = self.scrs.cur().scale;
                let px = |v: f32| (v * k).round() as u32;
                walls::previews(ui_, M_WALL, self.walls.0.clone(), (px(ui::walls::SHOT.0), px(ui::walls::SHOT.1)), self.tone());
            }
            Panel::Mixer => self.mixer = Some(mixer::start(ui_, M_MIX)),
        }
        let s = ui::panel(p, &self.ctx);
        self.scrs.squeeze(&mut self.ctx, &*s);
        if swap {
            // Eski panel ekrandan silinmeden yenisinin arkasi okunmasin.
            let _ = unsafe { DwmFlush() };
        }
        let behind = self.behind(s.bounds(&self.ctx));
        if let Ok(mut w) = Win::new(s, Some(p), &self.ctx, self.scrs.origin()) {
            w.scr = at;
            w.behind = behind;
            self.first_frame(&mut w);
            take_focus(w.hwnd);
            self.opened = Some(Instant::now());
            self.ctx.state.panel = Some((p, at));
            self.wins.push(w);
        }
        self.scrs.fit(&mut self.ctx);
        self.changed();
        self.clip_view();
    }

    // ---- isler ----

    fn act(&mut self, a: Action) {
        match a {
            Action::Panel(p) => self.open_panel(p),
            Action::ClosePanel => self.close_panel(),
            Action::Back if self.ctx.state.back => self.open_panel(Panel::Settings),
            Action::Back => self.close_panel(),
            Action::Start => {
                self.close_panel();
                tap(&[VK_LWIN]);
            }
            Action::MenuPick(n) => self.menu_pick(n),
            Action::MenuClose => self.close_menu(true),
            Action::DockSize(v, false) => {
                self.ctx.cfg.icon = v;
                self.changed();
            }
            Action::DockSize(_, true) => {
                // Boy ekranda zaten oyle; dosyaya yaz, ayrilan yeri duzelt.
                self.change(|_| {});
                self.reserve();
            }
            Action::DockHide => {
                let on = self.ctx.hides();
                self.change(|c| c.dock_hide = if on { 2 } else { 1 });
            }
            Action::DockMenu => {
                self.drop_card();
                let mut m = Menu::new();
                m.item(1, if self.ctx.hides() { "Gizlenmeyi kapat" } else { "Gizlenmeyi aç" }, false);
                m.item(2, if self.ctx.cfg.zoom > 1.01 { "Büyütmeyi kapat" } else { "Büyütmeyi aç" }, false);
                m.line();
                m.item(3, "Dock stili", false);
                m.item(4, "Ayarlar", false);
                self.show_menu(m, MenuFor::Dock);
            }
            Action::OpenBin => {
                self.close_panel();
                worker::open("shell:RecycleBinFolder".into(), String::new());
            }
            Action::BinMenu => {
                self.drop_card();
                let mut m = Menu::new();
                m.item(1, "Aç", false);
                m.line();
                m.item(2, "Çöp kutusunu boşalt", false);
                self.show_menu(m, MenuFor::Bin);
            }
            Action::Recycle(files) => {
                let ui_ = Target::new(self.core);
                std::thread::spawn(move || {
                    apps::recycle(&files);
                    ui_.post(M_BIN);
                });
            }
            Action::ShowDesktop => {
                self.close_panel();
                tap(&[VK_LWIN, VK_D]);
            }
            Action::TrySetting(tab, row, v) => {
                self.settle();
                ui::settings::apply(&mut self.ctx.cfg, tab, row, v as f32);
                self.wins.iter_mut().for_each(|w| w.dirty = true);
            }
            Action::Notifications => {
                self.close_panel();
                tap(&[VK_LWIN, VK_N]);
            }
            Action::Screenshot => {
                self.close_panel();
                tap(&[VK_LWIN, VK_SHIFT, VK_S]);
            }
            Action::Tray => {
                if self.ctx.cfg.hide_taskbar {
                    taskbar::peek(!taskbar::peeking());
                    self.away = 0;
                    if taskbar::peeking() {
                        self.later(T_PEEK, 500);
                    }
                    self.check_fullscreen();
                } else {
                    tap(&[VK_LWIN, VK_B]);
                }
            }
            Action::App(k) => {
                self.close_panel();
                // Tikladiktan sonra fare simgenin ustunde durdu diye kart acilmasin.
                self.card_off = Some(k.clone());
                self.card_want = None;
                self.close_card();
                let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == k) else { return };
                if a.windows.is_empty() {
                    launch(&a.target);
                    self.scan_in(1500);
                } else {
                    let all = a.windows.clone();
                    // En ustteki penceresi kuculmusse simgesinden cikarak gelir.
                    let ok = if unsafe { IsIconic(HWND(all[0] as *mut _)) }.as_bool() { self.bring(all[0]) } else { apps::activate(&all) };
                    if !ok {
                        self.denied();
                    }
                }
            }
            Action::AppNew(k) => {
                if let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == k && !a.target.is_empty()) {
                    launch(&a.target);
                    self.scan_in(1500);
                }
            }
            Action::Launch(t) => {
                self.close_panel();
                launch(&t);
                self.scan_in(1500);
                worker::count_use(&t);
            }
            Action::SeekFiles(q) => {
                let (ui_, msg) = (Target::new(self.core), M_FILES);
                self.files.get_or_insert_with(|| files::start(ui_, msg)).ask(&q);
                self.want_icons();
            }
            Action::FindFiles(q) => {
                self.close_panel();
                worker::open(format!("search-ms:query={}", escape(&q)), String::new());
            }
            Action::NeedIcons(v) => {
                let px = (36.0 * self.scrs.max_scale()).ceil() as u32;
                for t in v {
                    let _ = self.jobs.send(worker::Job::EntryIcon(t, px));
                }
            }
            Action::History(s) => past::ask(s, self.hist.0.clone(), Target::new(self.core), M_HIST),
            Action::Reveal(p) => {
                self.close_panel();
                reveal(&p);
            }
            Action::EndApp(k) => {
                self.end_app(&k);
                self.scan_in(800);
            }
            Action::MediaPrev => drop(self.media.tx.send(media::Cmd::Prev)),
            Action::MediaToggle => drop(self.media.tx.send(media::Cmd::Toggle)),
            Action::MediaNext => drop(self.media.tx.send(media::Cmd::Next)),
            Action::MediaSeek(f) => {
                let _ = self.media.tx.send(media::Cmd::Seek(f));
                // Calar yeni yeri birazdan bildirir; o ana kadar serit eski yerine ziplamasin.
                if let Some(m) = &mut self.ctx.state.media {
                    (m.pos, m.at) = (m.dur * f as f64, Instant::now());
                }
                self.changed();
            }
            Action::VolumeStep(n) => {
                if let (Some(a), Some(v)) = (&self.audio, self.ctx.state.volume) {
                    a.set(v.level + n as f32 * 0.02);
                    self.loud = true;
                }
            }
            Action::VolumeMute => {
                if let Some(a) = &self.audio {
                    a.toggle_mute();
                    self.loud = true;
                }
            }
            Action::SetVolume(x) => {
                self.loud = false;
                if let Some(a) = &self.audio {
                    a.set(x);
                }
            }
            Action::SetBrightness(x) => {
                self.ctx.state.brightness = Some(x);
                if let Some(b) = &self.bright {
                    let _ = b.tx.send(x);
                }
                self.mark(Panel::Quick);
            }
            Action::ToggleDark => {
                let on = !self.ctx.state.dark;
                self.ctx.state.dark = on;
                status::set_dark(on);
                self.changed();
            }
            Action::ToggleNotes => {
                // Yarim kalan duzenleme de kaydedilsin.
                self.flush_notes();
                self.ctx.state.notes.open = !self.ctx.state.notes.open;
                self.save_notes();
                self.show_notes();
            }
            Action::SaveNotes(mut n) => {
                n.screen = self.wins.iter().find(|w| w.floating).map_or(n.screen, |w| w.base);
                self.ctx.state.notes = n;
                self.save_notes();
                self.changed();
            }
            Action::NoteFrom(t) => {
                self.close_panel();
                self.flush_notes();
                let n = &mut self.ctx.state.notes;
                if n.draft.trim().is_empty() {
                    n.draft = t;
                }
                if !std::mem::replace(&mut n.open, true) {
                    self.save_notes();
                    self.show_notes();
                } else if let Some(w) = self.wins.iter().find(|w| w.floating) {
                    unsafe {
                        let _ = SetForegroundWindow(w.hwnd);
                    }
                    self.changed();
                }
            }
            Action::ToggleWidget(k) => {
                let b = &mut self.ctx.state.board;
                if b.items.iter().any(|w| w.kind == k) {
                    b.items.retain(|w| w.kind != k);
                    self.wins.iter_mut().filter(|w| w.widget == Some(k)).for_each(|w| w.close());
                } else {
                    let screen = self.scrs.at;
                    let pos = ui::widgets::free_spot(b, k, screen, self.ctx.screen);
                    let w = Widget { kind: k, pos, screen, size: 1 };
                    b.items.push(w);
                    self.wins.retain(|w| w.widget != Some(k));
                    self.put_widget(w);
                }
                self.save_board();
                self.vitals_timer();
                self.changed();
                self.media_timer();
            }
            Action::PlaceWidget(k, pos) => {
                let screen = self.wins.iter().find(|w| w.widget == Some(k)).map(|w| w.base);
                if let Some(w) = self.ctx.state.board.items.iter_mut().find(|w| w.kind == k) {
                    (w.pos, w.screen) = (pos, screen.unwrap_or(w.screen));
                }
                self.save_board();
            }
            Action::WidgetMenu(k) => self.widget_menu(k),
            Action::LockWidgets => {
                self.ctx.state.board.locked = !self.ctx.state.board.locked;
                self.save_board();
                self.changed();
            }
            Action::SetWater(n) => {
                self.ctx.state.board.new_day(&self.ctx.state.clock);
                self.ctx.state.board.water = n;
                self.save_board();
                self.changed();
            }
            Action::SetScene(n) => {
                self.ctx.state.wall_busy = true;
                walls::scene(Target::new(self.core), M_WALL, self.walls.0.clone(), n, self.tone(), self.only());
                self.changed();
            }
            Action::Browse(q, view) => {
                let k = self.scrs.cur().scale;
                let px = |v: f32| (v * k).round() as u32;
                let r = self.scrs.cur().rect;
                let o = &mut self.ctx.state.online;
                (o.query, o.view, o.busy, o.fail) = (q.clone(), view, true, false);
                let screen = ((r.right - r.left) as u32, (r.bottom - r.top) as u32);
                walls::browse(Target::new(self.core), M_WALL, self.walls.0.clone(), q, self.ctx.state.liked.clone(), view, (px(ui::walls::SHOT.0), px(ui::walls::SHOT.1)), screen);
                self.changed();
            }
            Action::UseShot(n) => {
                if let Some((s, _)) = self.ctx.state.online.shots.get(n) {
                    self.ctx.state.wall_busy = true;
                    walls::download(Target::new(self.core), M_WALL, self.walls.0.clone(), s.clone(), self.only());
                    self.changed();
                }
            }
            Action::Setting(tab, row, v) => {
                let was = self.ctx.cfg.turn;
                self.change(|c| ui::settings::apply(c, tab, row, v as f32));
                if self.ctx.cfg.turn != was {
                    // Yeni sirayla hemen bir kez degissin; calistigi gorulsun.
                    let _ = std::fs::remove_file(turn_file());
                    self.turn_wall();
                }
            }
            Action::SettingsFile => {
                self.close_panel();
                worker::open("notepad.exe".into(), format!("\"{}\"", self.config_file.display()));
            }
            Action::ToggleBoot => {
                status::set_autostart(!status::autostart());
                self.ctx.state.boot = status::autostart();
                self.changed();
            }
            Action::Renew => {
                RENEW.store(true, std::sync::atomic::Ordering::Relaxed);
                self.quit = true;
            }
            Action::EmptyBin => {
                self.close_panel();
                let core = self.core.0 as isize;
                // Windows'un onay penceresi acikken Buğu calismaya devam etsin.
                std::thread::spawn(move || unsafe {
                    let _ = SHEmptyRecycleBinW(Some(HWND(core as *mut _)), PCWSTR::null(), 0);
                    Target::new(HWND(core as *mut _)).post(M_BIN);
                });
            }
            Action::BigClip(n, w, h) => {
                if let Some(crate::state::Clip::Image(s)) = self.ctx.state.clips.get(n).map(|k| &k.what) {
                    clip::big(s.clone(), w, h, Target::new(self.core), M_CLIP, self.clip_big.0.clone());
                }
            }
            Action::PasteClip(n) => {
                let Some(t) = self.ctx.state.clips.get(n).cloned() else { return };
                self.close_panel();
                if !clip::put(self.core, &t.what) {
                    self.reply(Toast::new("Pano", "Kopyalanamadı", "Pano başka bir programda açık, birazdan yine dene", Icon::Clipboard));
                } else if !self.paste_to.is_invalid() {
                    unsafe {
                        let _ = SetForegroundWindow(self.paste_to);
                    }
                    self.paste_tries = 0;
                    self.later(T_PASTE, 90);
                } else {
                    self.reply(Toast::new("Pano", "Kopyalandı", "İstediğin yere yapıştır", Icon::Clipboard));
                }
            }
            Action::DropClip(n) => {
                match n {
                    Some(n) if n < self.ctx.state.clips.len() => clip::forget(Some(self.ctx.state.clips.remove(n).what)),
                    Some(_) => {}
                    None => {
                        self.ctx.state.clips.clear();
                        clip::forget(None);
                    }
                }
                self.changed();
            }
            Action::PickColor => self.read_screen(ocr::Want::Color),
            Action::AskShot => self.read_screen(ocr::Want::Shot),
            Action::AskSend(t) => self.ask_send(t),
            Action::AskWith(k) => {
                self.change(|c| (c.ai, c.ai_model) = (k.into(), String::new()));
                let t = &mut self.ctx.state.talk;
                (t.has_key, t.fail) = (ask::has(k), None);
                self.changed();
            }
            Action::AskKey(k) => {
                let s = crate::ask::service(&self.ctx.cfg.ai).key;
                let ok = ask::save(s, &k);
                let t = &mut self.ctx.state.talk;
                (t.has_key, t.fail) = (ask::has(s), (!ok).then(|| "Anahtar saklanamadı".into()));
                self.changed();
            }
            Action::AskNoShot => {
                self.ctx.state.talk.shot = None;
                self.changed();
            }
            Action::AskClear => {
                self.ask_seq += 1;
                self.ctx.state.talk = crate::ask::Talk { has_key: self.ctx.state.talk.has_key, ..Default::default() };
                self.changed();
            }
            Action::PickWall(video) => {
                self.close_panel();
                walls::pick(Target::new(self.core), M_WALL, self.walls.0.clone(), video, self.only());
            }
            Action::Like(n) => {
                let Some((s, _)) = self.ctx.state.online.shots.get(n).cloned() else { return };
                let v = &mut self.ctx.state.liked;
                if v.iter().any(|l| l.id == s.id) {
                    v.retain(|l| l.id != s.id);
                } else {
                    v.push(s);
                }
                save_file(&liked_file(), &crate::gallery::render(v));
                self.changed();
            }
            Action::WallOne(on) => {
                self.ctx.state.wall_one = on;
                self.changed();
            }
            Action::Layout(n) => {
                let (at, area) = (self.scrs.at, self.ctx.screen);
                // Panel sag ustteki widget'lari kapatiyor; kurulan duzen hemen gorunsun.
                self.close_panel();
                let old = self.ctx.state.board.items.clone();
                // Diger ekrandaki widget'lar yerinde kalir; ayni tur iki yerde duramaz.
                let new = ui::widgets::layout(n, at, area);
                let mut all: Vec<Widget> = old.iter().filter(|w| w.screen != at && !new.iter().any(|k| k.kind == w.kind)).copied().collect();
                all.extend(new);
                self.set_board(all);
                self.old_board = old;
                let mut t = Toast::new("Widget'lar", format!("{} düzeni kuruldu", ui::widgets::LAYOUTS[n].0), "Tutup yerlerini değiştirebilirsin", Icon::Widgets);
                t.extra = Some(("Geri al".into(), Box::new(Action::LayoutBack)));
                self.reply(t);
            }
            Action::LayoutBack => {
                let old = std::mem::take(&mut self.old_board);
                self.set_board(old);
            }
            Action::SetDock(s) => {
                self.change(|c| c.dock_shape = s);
                self.changed();
            }
            Action::SetArrow(k) => {
                self.change(|c| c.arrow = k.into());
                self.changed();
            }
            Action::SetArrowSize(v) => {
                self.change(|c| c.arrow_size = v);
                self.changed();
            }
            Action::OldWall => walls::restore(Target::new(self.core), M_WALL, self.walls.0.clone()),
            Action::StopVideo => self.change(|c| c.video.clear()),
            Action::SetDecor(s) => self.change(|c| c.decor = s),
            Action::Clip(t) => drop(put_clipboard(self.core, &t)),
            Action::Snooze(t) => {
                self.snoozed.retain(|s| s.0 != t);
                self.snoozed.push((t, remind::minutes(&self.ctx.state.clock) + SNOOZE));
            }
            Action::FindCity(q) => {
                self.find_seq += 1;
                self.ctx.state.places = if q.is_empty() { Places::None } else { Places::Searching };
                if !q.is_empty() {
                    sky::search(Target::new(self.core), M_SKY, self.sky.0.clone(), self.find_seq, q);
                }
                self.changed();
            }
            Action::SetCity(city) => {
                self.change(|c| c.city = city);
                self.ctx.state.places = Places::None;
                self.changed();
            }
            Action::SetLook(l) => self.change(|c| {
                c.wallpaper_colors = false;
                // Renkli tema secen, rengi camda da gormek ister; ilk tema (macOS) renksizdir.
                c.color = if l == crate::theme::ALL[0].look { 0.0 } else { 0.5 };
                l.put(c);
            }),
            Action::WallpaperColors => self.change(|c| (c.wallpaper_colors, c.color) = (true, 0.5)),
            Action::SetClear(v, true) => self.change(|c| c.clear = (v * 100.0).round() / 100.0),
            Action::SetClear(v, false) => {
                self.settle();
                self.ctx.cfg.clear = v;
                self.wins.iter_mut().for_each(|w| w.dirty = true);
            }
            Action::ToggleIsland => {
                self.change(|c| c.mac_island = !c.mac_island);
                self.changed();
            }
            Action::ToggleDesk => {
                if desk::toggle() {
                    self.ctx.state.desk_icons = !self.ctx.state.desk_icons;
                    self.scan_in(900);
                    self.changed();
                }
            }
            Action::Focus(h) => {
                self.card_want = None;
                self.close_card();
                if !self.bring(h) {
                    self.denied();
                }
            }
            Action::CloseWindow(h) => {
                if !apps::close(&[h]) {
                    self.denied();
                }
                self.scan_in(250);
            }
            Action::Power(p) => self.power(p),
            Action::StartTimer(k, min) => self.timer_changed(Some(Timer::new(k, min, Instant::now()))),
            Action::TimerToggle | Action::TimerAdd(_) => {
                let mut t = self.ctx.state.timer;
                if let Some(t) = &mut t {
                    match a {
                        Action::TimerAdd(m) => t.add(m, Instant::now()),
                        _ => t.toggle(Instant::now()),
                    }
                }
                self.timer_changed(t);
            }
            Action::TimerSkip => {
                let t = self.ctx.state.timer.and_then(|t| t.next(self.ctx.cfg.focus, self.ctx.cfg.rest, Instant::now()));
                self.timer_changed(t);
            }
            Action::TimerStop => self.timer_changed(None),
            Action::DragOut(n) => self.drag_out(n),
            Action::ShelfOpen(n) => {
                if let Some(i) = self.ctx.state.shelf.get(n) {
                    worker::open(i.path.clone(), String::new());
                }
            }
            Action::ShelfRemove(n) => {
                match n {
                    Some(n) if n < self.ctx.state.shelf.len() => drop(self.ctx.state.shelf.remove(n)),
                    Some(_) => {}
                    None => self.ctx.state.shelf.clear(),
                }
                self.shelf_changed();
            }
            Action::ToastClose => self.toast_done(),
            Action::ToastOpen => {
                let act = self.ctx.state.toast.as_ref().and_then(|t| t.act.clone());
                self.toast_done();
                if let Some(a) = act {
                    self.act(*a);
                }
            }
            Action::ToastExtra => {
                let act = self.ctx.state.toast.as_ref().and_then(|t| t.extra.clone());
                self.toast_done();
                if let Some((_, a)) = act {
                    self.act(*a);
                }
            }
            Action::OpenNote(id, name, n) => {
                if let Some(l) = &self.note_link {
                    let _ = l.tx.send(toast::Cmd::Remove(n));
                }
                let target = apps::store_target(&id);
                let open = self.ctx.state.apps.iter().find(|a| !a.windows.is_empty() && (a.target == target || a.name == name));
                match open {
                    Some(a) => drop(apps::front(a.windows[0])),
                    None if !id.is_empty() => launch(&target),
                    None => {}
                }
            }
            Action::Open(t) => {
                self.close_panel();
                worker::open(t, String::new());
            }
            Action::ToggleGame => {
                let on = !self.ctx.state.game;
                self.set_game(on);
                let title = if on { "Açık, iyi oyunlar" } else { "Kapandı" };
                let body = if on { "Tam güç, ekran kararmaz, bildirimler susar" } else { "Güç ayarın eski haline döndü" };
                self.reply(Toast::new("Oyun modu", title, body, Icon::Gamepad));
            }
            Action::ToggleAwake => {
                let on = !self.ctx.state.awake;
                self.ctx.state.awake = on;
                game::awake(on || self.ctx.state.game);
                let (title, body) = if on { ("Ekran artık kapanmaz", "Sen kapatana kadar bilgisayar uyumaz") } else { ("Eski haline döndü", "Ekran süresi dolunca kapanır") };
                self.reply(Toast::new("Uyanık kal", title, body, Icon::Coffee));
            }
            Action::ToggleMic => {
                let off = !self.ctx.state.mic_off;
                if !self.audio.as_mut().is_some_and(|a| a.set_mic(off)) {
                    self.reply(Toast::new("Mikrofon", "Mikrofon bulunamadı", "Takılı olduğundan emin ol", Icon::MicOff));
                }
                self.mic_changed();
            }
            Action::SetMic(x) => {
                if let Some(a) = &self.audio {
                    a.set_mic_level(x);
                }
            }
            Action::ToggleLyrics => self.change(|c| c.lyrics = !c.lyrics),
            Action::ReadScreen => self.read_screen(ocr::Want::Text),
            Action::Copy(t) => {
                self.close_panel();
                if put_clipboard(self.core, &t) {
                    self.reply(Toast::new("Hesap makinesi", format!("{t} kopyalandı"), "İstediğin yere yapıştır", Icon::Calculator));
                }
            }
            Action::FinishNote(t) => {
                if let Some(i) = self.ctx.state.notes.items.iter_mut().find(|i| !i.done && i.text == t) {
                    i.done = true;
                    self.save_notes();
                    self.changed();
                }
            }
            Action::SetAppVolume(..) | Action::ToggleAppMute(_) => {
                let (k, x) = match a {
                    Action::SetAppVolume(k, x) => (k, Some(x)),
                    Action::ToggleAppMute(k) => (k, None),
                    _ => return,
                };
                let (Some(m), Some(v)) = (&self.mixer, self.ctx.state.voices.iter_mut().find(|v| v.key == k)) else { return };
                let cmd = match x {
                    Some(x) => {
                        // Mikrofonu kisip acmak susturmayi kaldirmaz.
                        (v.level, v.muted) = (x, v.muted && (v.mic || x <= 0.0));
                        mixer::Cmd::Level(k, x)
                    }
                    None => {
                        v.muted = !v.muted;
                        mixer::Cmd::Mute(k, v.muted)
                    }
                };
                let _ = m.tx.send(cmd);
                self.mix_at = Some(Instant::now());
                self.mark(Panel::Mixer);
            }
            Action::HideCard => {
                self.card_want = None;
                self.close_card();
            }
            Action::DockPlace(k, spot) => self.dock_place(&k, spot),
            Action::PinFiles(files, next) => {
                let new: Vec<Pin> = files.iter().filter_map(|f| apps::pin_file(f)).collect();
                self.pin(|v| new.into_iter().for_each(|p| put_pin(v, p, next.as_deref())));
            }
            Action::OpenWith(target, files) => {
                let args: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
                unsafe {
                    let _ = AllowSetForegroundWindow(u32::MAX);
                }
                worker::open(target, args.join(" "));
                self.scan_in(1500);
            }
            Action::AppMenu(k) => {
                self.drop_card();
                self.app_menu(&k);
            }
            Action::EntryMenu(name, target) => self.entry_menu(&name, &target),
            Action::MainMenu => {
                self.drop_card();
                self.main_menu();
            }
        }
    }

    /// Sabitleri degistirir; hicbir sey degismediyse dosyaya dokunmaz.
    fn pin(&mut self, f: impl FnOnce(&mut Vec<Pin>)) {
        let old = self.ctx.cfg.pins.clone().unwrap_or_default();
        let mut new = old.clone();
        f(&mut new);
        if new != old {
            self.change(|c| c.pins = Some(new));
        }
    }

    /// Dock'ta suruklenen uygulama birakildi.
    fn dock_place(&mut self, key: &str, spot: Spot) {
        let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == key) else { return };
        let p = Pin { name: a.name.clone(), target: a.target.clone(), key: a.key.clone() };
        match spot {
            Spot::Pin(next) => self.pin(|v| put_pin(v, p, next.as_deref())),
            Spot::Off => self.pin(|v| v.retain(|p| p.key != key)),
            Spot::Rest(next) => {
                self.tracker.put(key, next.as_deref());
                self.scan();
            }
        }
    }

    fn save_notes(&self) {
        save_file(&notes_file(), &self.ctx.state.notes.render());
    }

    /// Kutuda yazilmakta olan notu kaydeder; kutu kapanmadan ve yeniden kurulmadan once cagrilir.
    fn flush_notes(&mut self) {
        let Some(n) = self.wins.iter().position(|w| w.floating && !w.closing()) else { return };
        if let Some(a) = self.wins[n].surf.focus(&self.ctx, false) {
            self.act(a);
        }
    }

    /// Not kutusunu bu ekranda acar; ekran yoksa ya da doluysa bos olanda.
    fn put_notes(&mut self, n: usize) {
        let ok = self.scrs.list.get(n).is_some_and(|s| !s.full);
        let n = if ok { n } else { self.scrs.open().unwrap_or(0) };
        self.scrs.enter(&mut self.ctx, n);
        if let Ok(mut w) = Win::new(Box::new(ui::notes::NoteBox::new(&self.ctx)), None, &self.ctx, self.scrs.origin()) {
            (w.scr, w.base) = (n, n);
            self.wins.push(w);
        }
    }

    /// Yalnizca not kutusunu ekler/kaldirir; digerleri yerinde kalir.
    fn show_notes(&mut self) {
        if !self.ctx.state.notes.open {
            self.wins.iter_mut().filter(|w| w.floating).for_each(|w| w.close());
        } else {
            self.wins.retain(|w| !w.floating);
            // Dugmesine basilan ekranda acilir; orada oyun varsa bos ekranda.
            self.put_notes(self.scrs.at);
            if let Some(w) = self.wins.last().filter(|w| w.floating) {
                self.ctx.state.notes.screen = w.base;
                unsafe {
                    let _ = SetForegroundWindow(w.hwnd);
                }
            }
        }
        self.changed();
    }

    fn end_app(&mut self, key: &str) {
        let Some(row) = self.ctx.state.sys.rows.iter().find(|r| r.key == key).cloned() else { return };
        if row.system {
            return;
        }
        let wins: Vec<isize> =
            apps::windows().into_iter().filter(|h| row.pids.contains(&apps::pid(*h))).map(|h| h.0 as isize).collect();
        // Penceresi varsa once kibarca iste: kaydedilmemis is varsa program sorabilsin.
        if wins.is_empty() || self.asked.contains(key) {
            sampler::terminate(key, &row.pids);
        } else {
            apps::close(&wins);
            self.asked.insert(key.to_string());
        }
    }

    fn power(&mut self, p: Power) {
        self.close_panel();
        match p {
            Power::Lock => unsafe {
                let _ = LockWorkStation();
            },
            Power::Sleep => {
                // Cagri bilgisayar uyanana kadar donmez.
                std::thread::spawn(|| unsafe { SetSuspendState(0, 0, 0) });
            }
            // "/t 0" zorlamaz: kaydedilmemis isi olan program kapanmayi durdurabilir.
            Power::Restart => worker::open("shutdown.exe".into(), "/r /t 0".into()),
            Power::Off => worker::open("shutdown.exe".into(), "/s /t 0".into()),
        }
    }

    fn app_menu(&mut self, key: &str) {
        let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == key).cloned() else { return };
        let mut m = Menu::new();
        // Baska bir programin icinde calisan pencere tek basina acilamaz.
        let own = !a.target.is_empty();
        let path = apps::real_path(&a.target);
        // Acik pencereler en ustte: tikla, o gelsin.
        let front = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) }.0 as isize;
        for (n, h) in a.windows.iter().take(8).enumerate() {
            let t = apps::title(*h);
            let short: String = t.chars().take(38).collect();
            m.item(100 + n, &if short.len() < t.len() { format!("{}…", short.trim_end()) } else { short }, *h == front);
        }
        m.line();
        if own {
            m.item(1, if a.windows.is_empty() { "Aç" } else { "Yeni pencere" }, false);
            if path.is_some() {
                m.item(7, "Yönetici olarak aç", false);
                m.item(8, "Dosya konumunu aç", false);
            }
            m.line();
        }
        if a.pinned {
            m.item(3, "Sola taşı", false);
            m.item(4, "Sağa taşı", false);
            m.item(2, "Dock'tan kaldır", false);
        } else if own {
            m.item(2, "Dock'a sabitle", false);
        }
        if !a.windows.is_empty() {
            if own {
                m.line();
            }
            m.item(9, if a.windows.len() > 1 { "Hepsini küçült" } else { "Küçült" }, false);
            m.item(6, "Hep üstte tut", a.windows.iter().any(|h| apps::on_top(*h)));
            m.item(5, if a.windows.len() > 1 { "Bütün pencereleri kapat" } else { "Kapat" }, false);
            // Kaydedilmemis is gidebilir: yalnizca donmus uygulamada ya da Shift basiliyken gorunur.
            let shift = unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) } < 0;
            if a.key != "explorer.exe" && (shift || apps::hung(&a.windows)) {
                m.item(10, "Zorla kapat", false);
            }
            self.menu_windows = a.windows.clone();
        }
        self.show_menu(m, MenuFor::App(key.into()));
    }

    fn app_pick(&mut self, key: &str, n: usize) {
        // Menu acikken uygulama kapanmis ya da dock'tan kalkmis olabilir: yeniden bakilir.
        let Some(a) = self.ctx.state.apps.iter().find(|a| a.key == key).cloned() else { return };
        match n {
            1 => launch(&a.target),
            // Menu acildigindaki siraya gore; arada one arkaya gecmis olabilirler.
            100.. => {
                if let Some(h) = self.menu_windows.get(n - 100) {
                    self.act(Action::Focus(*h));
                }
            }
            9 => {
                if !apps::minimize(&a.windows) {
                    self.denied();
                }
            }
            10 => {
                let mut pids: Vec<u32> = a.windows.iter().map(|h| apps::pid(HWND(*h as *mut _))).collect();
                pids.sort_unstable();
                pids.dedup();
                sampler::terminate(key, &pids);
                self.scan_in(800);
            }
            7 => worker::run("runas", a.target.clone(), String::new()),
            8 => reveal(&apps::real_path(&a.target).unwrap_or_default()),
            2 => self.dock_place(key, if a.pinned { Spot::Off } else { Spot::Pin(None) }),
            d @ (3 | 4) => self.pin(|v| {
                if let Some(i) = v.iter().position(|p| p.key == a.key) {
                    let j = if d == 3 { i.saturating_sub(1) } else { (i + 1).min(v.len() - 1) };
                    v.swap(i, j);
                }
            }),
            5 => {
                if !apps::close(&a.windows) {
                    self.denied();
                }
                self.scan_in(800);
            }
            6 => self.toggle_top(&a.windows),
            _ => {}
        }
    }

    /// Menuyu tasiyan pencere: acik panel varsa odur, yoksa panel odagi kaybedip kapanirdi.
    /// Menuyu farenin yaninda acar; secilen satir `MenuPick` olarak gelir.
    fn show_menu(&mut self, m: Menu, of: MenuFor) {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        self.close_menu(false);
        self.wins.retain(|w| !w.menu);
        let was = unsafe { GetForegroundWindow() };
        if let Some(n) = self.scrs.under((p.x, p.y)) {
            self.scrs.enter(&mut self.ctx, n);
        } else {
            self.scrs.fit(&mut self.ctx);
        }
        let (at, k, (left, top)) = (self.scrs.at, self.ctx.scale, self.scrs.origin());
        let wide = m.0.iter().map(|i| self.text.line(&i.text, ui::menu::FONT * k, Weight::SemiBold).width / k).fold(0.0, f32::max);
        let s = ui::menu::Menu::new(m.0, ((p.x - left) as f32 / k, (p.y - top) as f32 / k), wide);
        let behind = self.behind(ui::Surface::bounds(&s, &self.ctx));
        if let Ok(mut w) = Win::new(Box::new(s), None, &self.ctx, self.scrs.origin()) {
            (w.scr, w.base, w.behind) = (at, at, behind);
            self.first_frame(&mut w);
            // `take_focus` acik panelin odagini alir; menusu acik panel bu yuzden kapanmaz.
            (self.menu_for, self.menu_was) = (Some(of), was);
            self.ctx.state.menu = Some(at);
            take_focus(w.hwnd);
            self.opened = Some(Instant::now());
            self.wins.push(w);
        }
        self.scrs.fit(&mut self.ctx);
        self.changed();
    }

    /// `back`: odak menuden onceki pencereye donsun.
    fn close_menu(&mut self, back: bool) {
        let Some(n) = self.wins.iter().position(|w| w.menu && !w.closing()) else { return };
        self.wins[n].close();
        (self.menu_for, self.ctx.state.menu) = (None, None);
        // Baska yere tiklandiysa odaga dokunma.
        if back && !self.menu_was.is_invalid() && unsafe { GetForegroundWindow() } == self.wins[n].hwnd {
            let _ = unsafe { SetForegroundWindow(self.menu_was) };
        }
        self.changed();
    }

    fn menu_pick(&mut self, n: usize) {
        let of = self.menu_for.take();
        self.close_menu(true);
        match of {
            Some(MenuFor::Widget(k)) => self.widget_pick(k, n),
            Some(MenuFor::App(k)) => self.app_pick(&k, n),
            Some(MenuFor::Entry(name, target)) => self.entry_pick(&name, &target, n),
            Some(MenuFor::Main) => self.main_pick(n),
            Some(MenuFor::Dock) => match n {
                1 => self.act(Action::DockHide),
                2 => self.change(|c| c.zoom = if c.zoom > 1.01 { 1.0 } else { 1.6 }),
                3 => self.act(Action::Panel(Panel::Style)),
                _ => self.act(Action::Panel(Panel::Settings)),
            },
            Some(MenuFor::Bin) if n == 1 => self.act(Action::OpenBin),
            Some(MenuFor::Bin) => self.act(Action::EmptyBin),
            None => {}
        }
    }

    /// Pencerenin ilk karesini hemen cizer ki gorunur olsun ve odagi alabilsin.
    fn first_frame(&mut self, w: &mut Win) {
        self.hide_new(Some(w.hwnd));
        if let Some(b) = &mut w.behind {
            std::mem::swap(&mut self.ctx.back, b);
        }
        w.frame(&self.ctx, self.scrs.origin(), &mut self.text, 1.0 / 60.0);
        if let Some(b) = &mut w.behind {
            std::mem::swap(&mut self.ctx.back, b);
        }
    }

    /// Baslat menusunde ya da aramada bir uygulamaya sag tiklandi.
    fn entry_menu(&mut self, name: &str, target: &str) {
        let path = apps::real_path(target);
        // Aramadan gelen dosya: kaldirilacak bir uygulama degildir, yeri her zaman bellidir.
        let file = target.get(1..3) == Some(":\\") && !self.ctx.state.entries.iter().any(|e| e.target == target);
        let runs = !file || target.to_lowercase().ends_with(".exe") || target.to_lowercase().ends_with(".lnk");
        let pin = apps::pin_entry(name, target).filter(|_| runs);
        let pins = self.ctx.cfg.pins.iter().flatten();
        let old = pin.as_ref().and_then(|n| pins.clone().find(|p| p.key == n.key)).map(|p| p.key.clone());
        let mut m = Menu::new();
        m.item(1, "Aç", false);
        if path.is_some() && runs {
            m.item(2, "Yönetici olarak aç", false);
        }
        if path.is_some() || file {
            m.item(3, "Dosya konumunu aç", false);
        }
        if !file || pin.is_some() {
            m.line();
        }
        if pin.is_some() {
            m.item(4, if old.is_some() { "Dock'tan kaldır" } else { "Dock'a sabitle" }, false);
        }
        if !file {
            m.item(5, "Kaldır (Windows ayarları açılır)", false);
        }
        self.show_menu(m, MenuFor::Entry(name.into(), target.into()));
    }

    fn entry_pick(&mut self, name: &str, target: &str, n: usize) {
        let path = apps::real_path(target);
        let pin = apps::pin_entry(name, target);
        let old = pin.as_ref().and_then(|n| self.ctx.cfg.pins.iter().flatten().find(|p| p.key == n.key)).map(|p| p.key.clone());
        match n {
            1 => self.act(Action::Launch(target.into())),
            2 => {
                self.close_panel();
                worker::run("runas", target.into(), String::new());
                self.scan_in(1500);
            }
            3 => {
                self.close_panel();
                reveal(&path.unwrap_or_else(|| target.into()));
            }
            4 => match (old, pin) {
                (Some(k), _) => self.pin(|v| v.retain(|p| p.key != k)),
                (None, Some(p)) => self.pin(|v| put_pin(v, p, None)),
                _ => {}
            },
            5 => {
                self.close_panel();
                worker::open("ms-settings:appsfeatures".into(), String::new());
            }
            _ => {}
        }
    }

    fn main_menu(&mut self) {
        let auto = status::autostart();
        let mut m = Menu::new();
        m.item(1, "Hızlı arama", false);
        m.item(2, "Sistem paneli", false);
        m.item(3, "Hızlı ayarlar", false);
        m.item(10, "Takvim ve hava durumu", false);
        m.item(11, "Temalar", false);
        m.item(8, "Yapılacaklar", self.ctx.state.notes.open);
        m.item(22, "Masaüstü widget'ları", false);
        m.item(24, "Arka planlar", false);
        m.item(29, "Dock stili ve fare oku", false);
        m.item(12, "Masaüstü simgelerini göster", self.ctx.state.desk_icons);
        m.item(13, "Sesler ve mikrofon", false);
        m.item(17, "Ekrandaki yazıyı kopyala", false);
        m.item(25, "Pano geçmişi", false);
        m.item(26, "Yapay zekaya sor", false);
        m.item(27, "Ekrandan renk al", false);
        m.line();
        m.item(14, "Oyun modu", self.ctx.state.game);
        m.item(16, "Windows bildirimleri adada", self.ctx.cfg.toasts);
        m.item(18, "Şarkı sözleri (şarkının adı lrclib.net'e sorulur)", self.ctx.cfg.lyrics);
        m.line();
        m.item(28, "Ayarlar", false);
        m.item(4, "Ayar dosyasını aç", false);
        m.item(6, "Windows görev çubuğunu gizle", self.ctx.cfg.hide_taskbar);
        m.item(7, "Windows ile başlat", auto);
        m.line();
        m.item(9, "Buğu'yu kapat", false);
        self.show_menu(m, MenuFor::Main);
    }

    fn main_pick(&mut self, n: usize) {
        match n {
            1 => self.act(Action::Panel(Panel::Launcher)),
            2 => self.act(Action::Panel(Panel::System)),
            3 => self.act(Action::Panel(Panel::Quick)),
            4 => worker::open("notepad.exe".into(), format!("\"{}\"", self.config_file.display())),
            25 => self.act(Action::Panel(Panel::Clips)),
            26 => self.act(Action::Panel(Panel::Ask)),
            27 => self.act(Action::PickColor),
            28 => self.act(Action::Panel(Panel::Settings)),
            29 => self.act(Action::Panel(Panel::Style)),
            22 => self.act(Action::Panel(Panel::Widgets)),
            24 => self.act(Action::Panel(Panel::Walls)),
            10 => self.act(Action::Panel(Panel::Calendar)),
            11 => self.act(Action::Panel(Panel::Themes)),
            12 => self.act(Action::ToggleDesk),
            13 => self.act(Action::Panel(Panel::Mixer)),
            14 => self.act(Action::ToggleGame),
            16 => {
                self.tell_access = !self.ctx.cfg.toasts;
                self.change(|c| c.toasts = !c.toasts);
            }
            17 => self.act(Action::ReadScreen),
            18 => self.act(Action::ToggleLyrics),
            6 => self.change(|c| c.hide_taskbar = !c.hide_taskbar),
            7 => status::set_autostart(!status::autostart()),
            8 => self.act(Action::ToggleNotes),
            9 => self.quit = true,
            _ => {}
        }
    }
}

/// Kisa zil sesi. Windows calarken bellegi okudugu icin sesler program boyunca saklanir.
fn chime(up: bool) {
    use std::sync::OnceLock;
    use windows::Win32::Media::Audio::*;
    static WAV: [OnceLock<Vec<u8>>; 2] = [const { OnceLock::new() }; 2];
    let v = WAV[up as usize].get_or_init(|| crate::sound::chime(up));
    unsafe {
        let _ = PlaySoundW(PCWSTR(v.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

/// Tusu parcaya iletir; panellerde once klavyeyle gezilebilen yerlere bakilir.
fn type_key(w: &mut Win, ctx: &Ctx, k: Key) -> Option<Action> {
    if w.panel.is_some() {
        let v = w.surf.spots(ctx);
        match ui::walk(&v, w.focus, k) {
            Some(Walk::To(n)) => {
                w.focus = Some(n);
                w.surf.hover(ctx, Some(v[n].mid()));
                return None;
            }
            Some(Walk::Press(n)) => return w.surf.click(ctx, v[n].mid(), Button::Left),
            Some(Walk::Slide(n, by)) => return w.surf.wheel(ctx, v[n].mid(), by),
            None => {}
        }
    }
    w.surf.key(ctx, k)
}

/// Dosyayi klasorunde secili gosterir.
fn reveal(path: &str) {
    worker::open("explorer.exe".into(), format!("/select,\"{path}\""));
}

fn launch(target: &str) {
    unsafe {
        let _ = AllowSetForegroundWindow(u32::MAX);
    }
    // Magaza uygulamalari explorer uzerinden acilir; digerleri dogrudan.
    if target.starts_with("shell:") {
        worker::open("explorer.exe".into(), format!("\"{target}\""));
    } else {
        worker::open(target.into(), String::new());
    }
}

fn clipboard() -> String {
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    const UNICODE_TEXT: u32 = 13;
    unsafe {
        if OpenClipboard(None).is_err() {
            return String::new();
        }
        let mut out = String::new();
        if let Ok(h) = GetClipboardData(UNICODE_TEXT) {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if !p.is_null() {
                out = from_buf(std::slice::from_raw_parts(p, GlobalSize(g) / 2));
                let _ = GlobalUnlock(g);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

fn put_clipboard(owner: HWND, s: &str) -> bool {
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    const UNICODE_TEXT: u32 = 13;
    let v: Vec<u16> = s.replace('\n', "\r\n").encode_utf16().chain([0]).collect();
    unsafe {
        // Pano o an baska bir programda acik olabilir.
        if !(0..5).any(|n| {
            if n > 0 {
                std::thread::sleep(Duration::from_millis(20));
            }
            OpenClipboard(Some(owner)).is_ok()
        }) {
            return false;
        }
        let ok = (|| {
            EmptyClipboard().ok()?;
            let g = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2).ok()?;
            let p = GlobalLock(g) as *mut u16;
            if p.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
            let _ = GlobalUnlock(g);
            // Bundan sonra bellek panonundur.
            SetClipboardData(UNICODE_TEXT, Some(HANDLE(g.0))).ok()
        })();
        let _ = CloseClipboard();
        ok.is_some()
    }
}

/// Fareye ya da klavyeye en son dokunulali kac ms oldu?
fn idle() -> u32 {
    use windows::Win32::System::SystemInformation::GetTickCount;
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if !GetLastInputInfo(&mut i).as_bool() {
            return 0;
        }
        GetTickCount().wrapping_sub(i.dwTime)
    }
}

fn escape(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// Asil gorev cubuguna ait pencereler (bildirim alani tasmasi dahil).
fn tray_window(h: HWND) -> bool {
    matches!(
        apps::class(h).as_str(),
        "Shell_TrayWnd" | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland" | "XamlExplorerHostIslandWindow"
    )
}

/// Asil cubuktan acilan bir pencere (gizli simgeler gibi) onde ya da farenin altinda mi?
fn tray_open() -> bool {
    unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        tray_window(GetForegroundWindow()) || tray_window(GetAncestor(WindowFromPoint(p), GA_ROOT))
    }
}

/// Tuslara sirayla basar, ters sirayla birakir.
fn tap(keys: &[VIRTUAL_KEY]) {
    let ev = |k: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: k,
                dwExtraInfo: keys::OURS,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                ..Default::default()
            },
        },
    };
    let v: Vec<INPUT> =
        keys.iter().map(|k| ev(*k, false)).chain(keys.iter().rev().map(|k| ev(*k, true))).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

/// "ctrl+shift+a" -> (MOD_CONTROL | MOD_SHIFT, 'A')
fn parse_key(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let mut m = HOT_KEY_MODIFIERS(0);
    let mut vk = None;
    for p in s.split('+') {
        match p {
            "ctrl" => m |= MOD_CONTROL,
            "alt" => m |= MOD_ALT,
            "shift" => m |= MOD_SHIFT,
            "win" => m |= MOD_WIN,
            "space" | "bosluk" | "boşluk" => vk = Some(VK_SPACE.0 as u32),
            "tab" => vk = Some(VK_TAB.0 as u32),
            p if p.len() == 1 && p.as_bytes()[0].is_ascii_alphanumeric() => {
                vk = Some(p.as_bytes()[0].to_ascii_uppercase() as u32)
            }
            p => {
                let n: u32 = p.strip_prefix('f')?.parse().ok().filter(|n| (1..=24).contains(n))?;
                vk = Some(VK_F1.0 as u32 + n - 1);
            }
        }
    }
    // Tek basina harf kisayol olursa o harf hicbir yere yazilamaz.
    let f_key = vk.is_some_and(|v| (0x70..0x88).contains(&v));
    (m.0 != 0 || f_key).then_some((m, vk?))
}

/// Acilacak menunun satirlari
struct Menu(Vec<ui::menu::Item>);

impl Menu {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn item(&mut self, id: usize, text: &str, checked: bool) {
        self.0.push(ui::menu::Item { id, text: text.into(), checked });
    }
    fn line(&mut self) {
        self.item(0, "", false);
    }
}

/// Acik menu neye ait?
enum MenuFor {
    Widget(ui::widgets::Kind),
    App(String),
    Entry(String, String),
    Main,
    /// Dock'un ayraci
    Dock,
    Bin,
}

/// Pencereyi one alir ve klavyeyi ona verir.
fn take_focus(h: HWND) {
    unsafe {
        let _ = SetForegroundWindow(h);
        if GetForegroundWindow() != h {
            // Windows odagi yalnizca son girdiyi alan programa verir; bos bir tus bunu saglar.
            tap(&[VIRTUAL_KEY(0xE8)]);
            let _ = SetForegroundWindow(h);
        }
        let _ = SetFocus(Some(h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kisayollar() {
        assert_eq!(parse_key("ctrl+space"), Some((MOD_CONTROL, 32)));
        assert_eq!(parse_key("ctrl+shift+a"), Some((MOD_CONTROL | MOD_SHIFT, 65)));
        assert_eq!(parse_key("f8"), Some((HOT_KEY_MODIFIERS(0), 0x77)));
        assert_eq!(parse_key("a"), None);
        assert_eq!(parse_key("yok"), None);
        assert_eq!(parse_key(""), None);
        assert_eq!(parse_key("ctrl"), None);
    }

    #[test]
    fn dosya_aramasi_guvenli_kodlanir() {
        assert_eq!(escape("a&b ş"), "a%26b%20%C5%9F");
    }
}
