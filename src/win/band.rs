//! Uygulamalarin gorev cubugu dugmelerine koyduklari isaret ve ilerleme: Discord'un kirmizi sayisi,
//! tarayicinin indirme cubugu. Uygulamalar bunu `Shell_TrayWnd`in `TaskbandHWND` ozelliginde yazan
//! pencereye yollar. Dock varken orayi bizim gizli pencerimiz tutar, geleni not eder ve Explorer'in
//! asil penceresine aynen iletir. (Yontem: RetroBar ve crafter-station/Muelle.)
//! Onceden acilmis uygulamalar eski pencereyi bilir. Explorer yeniden baslayinca yolladigi
//! "TaskbarButtonCreated" iletisini biz de yollariz: uygulama yeni pencereye baglanir. Isareti yalnizca
//! degisince yollayanlar (Discord) icin son isaretler dosyada saklanir.

use super::image;
use super::taskbar::tray;
use super::util::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tiny_skia::Pixmap;
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

const PROPERTY: PCWSTR = w!("TaskbandHWND");
const CLASS: PCWSTR = w!("BuguSerit");
const VALUE: u32 = WM_USER + 64;
const STATE: u32 = WM_USER + 65;
const OVERLAY: u32 = WM_USER + 79;

/// Bir pencerenin dugmesindeki isaretler
#[derive(Clone, Default, PartialEq)]
pub struct Mark {
    pub icon: Option<Arc<Pixmap>>,
    /// Ne kadari bitti, 0..1
    pub done: Option<f32>,
    /// Orani belli olmayan is
    pub busy: bool,
    /// Durdu ya da hata verdi
    pub stuck: bool,
}

static MARKS: Mutex<Option<HashMap<isize, Mark>>> = Mutex::new(None);
static TELL: Mutex<Option<(Target, u32)>> = Mutex::new(None);

impl Mark {
    fn state(&mut self, flags: isize) {
        (self.busy, self.stuck) = (flags & 1 != 0, flags & 12 != 0);
        self.done = if flags == 0 { None } else { Some(self.done.unwrap_or(0.0)) };
    }
    fn value(&mut self, raw: isize) {
        self.busy = false;
        self.done = Some(raw.clamp(0, 0xFFFF) as f32 / 65535.0);
    }
}

pub fn marks() -> HashMap<isize, Mark> {
    MARKS.lock().ok().and_then(|m| m.clone()).unwrap_or_default()
}

/// Kapanan pencerelerin isaretleri birikmesin. Tepsiye inen pencere gizlidir ama yasar; isareti durur.
pub fn forget() {
    if let Some(m) = MARKS.lock().ok().as_mut().and_then(|m| m.as_mut()) {
        m.retain(|h, _| unsafe { IsWindow(Some(HWND(*h as *mut _))) }.as_bool());
    }
}

fn file() -> std::path::PathBuf {
    data_dir().join("isaretler.bin")
}

/// Isaret resimleri: pencere, sureci, en, boy ve pikseller. Ilerleme saklanmaz, zaten akar.
fn pack(all: &[(isize, u32, Arc<Pixmap>)]) -> Vec<u8> {
    let mut v = Vec::new();
    for (h, pid, p) in all {
        v.extend((*h as i64).to_le_bytes());
        for n in [*pid, p.width(), p.height()] {
            v.extend(n.to_le_bytes());
        }
        v.extend(p.data());
    }
    v
}

fn unpack(mut b: &[u8]) -> Vec<(isize, u32, Arc<Pixmap>)> {
    let mut out = Vec::new();
    while b.len() >= 20 {
        let n = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let (h, pid, w, t) = (i64::from_le_bytes(b[..8].try_into().unwrap_or_default()) as isize, n(8), n(12), n(16));
        // Bozuk dosyada boyutlar cok buyuk cikabilir; carpmadan once sinanir.
        if !(1..=256).contains(&w) || !(1..=256).contains(&t) {
            break;
        }
        let size = w as usize * t as usize * 4;
        if b.len() < 20 + size {
            break;
        }
        if let Some(p) = image::pixmap(b[20..20 + size].to_vec(), w, t) {
            out.push((h, pid, Arc::new(p)));
        }
        b = &b[20 + size..];
    }
    out
}

fn save(all: &HashMap<isize, Mark>) {
    let v: Vec<_> = all.iter().filter_map(|(h, m)| Some((*h, super::apps::pid(HWND(*h as *mut _)), m.icon.clone()?))).collect();
    let _ = std::fs::write(file(), pack(&v));
}

/// Onceki calismadan kalan isaretler; pencere hala ayni programinsa gecerlidir.
fn load() {
    let old = unpack(&std::fs::read(file()).unwrap_or_default());
    if let Ok(mut m) = MARKS.lock() {
        let all = m.get_or_insert_default();
        for (h, pid, p) in old {
            if pid != 0 && super::apps::pid(HWND(h as *mut _)) == pid {
                all.entry(h).or_default().icon.get_or_insert(p);
            }
        }
    }
}

/// Pencereye "gorev cubugu dugmen yeniden kuruldu" der; uygulama cagrilarini yeni adrese yollar.
pub fn announce(windows: impl IntoIterator<Item = isize>) {
    unsafe {
        let m = RegisterWindowMessageW(w!("TaskbarButtonCreated"));
        for h in windows {
            let _ = PostMessageW(Some(HWND(h as *mut _)), m, WPARAM(0), LPARAM(0));
        }
    }
}

/// Explorer'in kendi penceresi
fn band(tray: HWND) -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        if super::apps::class(h) == "MSTaskSwWClass" {
            *(l.0 as *mut Option<HWND>) = Some(h);
            return false.into();
        }
        true.into()
    }
    let mut v: Option<HWND> = None;
    unsafe {
        let _ = EnumChildWindows(Some(tray), Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ours = matches!(m, VALUE | STATE | OVERLAY);
    if ours {
        // Uygulama simgeyi hemen silebilir: cagri bitmeden kopyasi alinir.
        let icon = if m == OVERLAY && lp.0 != 0 { image::window_icon(lp.0).map(|p| Arc::new(image::trimmed(p))) } else { None };
        if let Ok(mut all) = MARKS.lock() {
            let k = all.get_or_insert_default().entry(wp.0 as isize).or_default();
            let old = k.clone();
            match m {
                VALUE => k.value(lp.0),
                STATE => k.state(lp.0),
                _ => k.icon = icon,
            }
            // Indirme saniyede yuzlerce kez haber verebilir; gozle gorulur degisiklik yeter.
            let near = old.icon.is_some() == k.icon.is_some() && m != OVERLAY && (old.busy, old.stuck, old.done.is_some()) == (k.busy, k.stuck, k.done.is_some())
                && (old.done.unwrap_or(0.0) - k.done.unwrap_or(0.0)).abs() < 0.004;
            if near {
                k.done = old.done;
            } else if let Some((t, msg)) = {
                if m == OVERLAY {
                    save(all.as_ref().unwrap_or(&HashMap::new()));
                }
                TELL.lock().ok().and_then(|t| *t)
            } {
                t.post(msg);
            }
        }
    }
    if m >= WM_USER || m == WM_COPYDATA {
        // Explorer da bilsin: Buğu kapaninca asil cubukta isaretler eksik kalmaz.
        if let Some(b) = tray().and_then(band) {
            let mut r = 0usize;
            let _ = std::mem::size_of::<COPYDATASTRUCT>();
            SendMessageTimeoutW(b, m, wp, lp, SMTO_ABORTIFHUNG, 200, Some(&mut r));
            return LRESULT(r as isize);
        }
        return LRESULT(0);
    }
    DefWindowProcW(h, m, wp, lp)
}

/// Birakilinca ozellik Explorer'a geri verilir.
pub struct Band {
    thread: u32,
}

impl Drop for Band {
    fn drop(&mut self) {
        restore();
        // Uygulamalar Explorer'a geri baglansin.
        announce(super::apps::windows().into_iter().map(|h| h.0 as isize));
        if let Ok(mut m) = MARKS.lock() {
            *m = None;
        }
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

/// Ozellik bizim (ya da olmus) bir pencereyi gosteriyorsa Explorer'inkine cevirir.
pub fn restore() {
    let Some(t) = tray() else { return };
    unsafe {
        let h = HWND(GetPropW(t, PROPERTY).0);
        if h.is_invalid() || !IsWindow(Some(h)).as_bool() || super::apps::class(h) == "BuguSerit" {
            if let Some(b) = band(t) {
                let _ = SetPropW(t, PROPERTY, Some(HANDLE(b.0)));
            }
        }
    }
}

/// Ayri is parcaciginda: ana program mesgulken uygulamalar bizi beklemesin.
pub fn start(ui: Target, msg: u32) -> Option<Band> {
    *TELL.lock().ok()? = Some((ui, msg));
    load();
    let (tx, rx) = std::sync::mpsc::channel();
    let run = move || unsafe {
        let Ok(inst) = GetModuleHandleW(None) else { return };
        let c = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&c);
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!(""), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None) else { return };
        let ok = tray().filter(|t| band(*t).is_some()).is_some_and(|t| SetPropW(t, PROPERTY, Some(HANDLE(h.0))).is_ok());
        if !ok {
            let _ = DestroyWindow(h);
            return;
        }
        let _ = tx.send(GetCurrentThreadId());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
        let _ = DestroyWindow(h);
    };
    std::thread::Builder::new().name("serit".into()).stack_size(512 << 10).spawn(run).ok()?;
    rx.recv().ok().map(|thread| Band { thread })
}

/// Bu bildirim dock'taki bu uygulamanin mi? `from` Windows'taki kimligi ("com.squirrel.Discord.Discord"),
/// `app` gorunen adi; `key` ve `target` dock'takiler ("discord.exe", "shell:AppsFolder\\...").
pub fn owns(from: &str, app: &str, key: &str, name: &str, target: &str) -> bool {
    let low = |s: &str| s.to_lowercase();
    let (from, key) = (low(from), low(key));
    if from.is_empty() && app.is_empty() {
        return false;
    }
    let stem = key.trim_end_matches(".exe");
    from == key
        || low(target).strip_prefix("shell:appsfolder\\").is_some_and(|t| t == from)
        || !app.is_empty() && low(app) == low(name)
        // Kimligin bir parcasi exe'nin adiyla ayni: "electron.app.Antigravity" ve "antigravity.exe"
        || stem.len() > 3 && from.split(['.', '!', '_', '\\', ' ']).any(|p| p == stem)
}

/// Pencere basliginin basindaki okunmamis sayisi: "(3) Discord", "(12) WhatsApp".
pub fn count(title: &str) -> Option<u32> {
    let t = title.trim_start_matches(['\u{200e}', '\u{200f}', ' ', '•', '●']).strip_prefix('(')?;
    let (n, _) = t.split_once(')')?;
    n.trim_end_matches('+').parse().ok().filter(|n| *n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baslikta_sayi() {
        assert_eq!(count("(3) Discord | #genel"), Some(3));
        assert_eq!(count("\u{200e}(12) WhatsApp"), Some(12));
        assert_eq!(count("(99+) Slack"), Some(99));
        for t in ["Discord", "(0) x", "(a) x", "rapor (3).docx", "(2", ""] {
            assert_eq!(count(t), None, "{t}");
        }
    }

    #[test]
    fn isaretler_saklanip_okunur() {
        let mut p = Pixmap::new(5, 3).unwrap();
        p.data_mut().iter_mut().enumerate().for_each(|(n, v)| *v = n as u8);
        let all = vec![(0x1234, 77, Arc::new(p.clone())), (-9, 5, Arc::new(p))];
        let b = pack(&all);
        assert!(unpack(&b) == all);
        assert_eq!(unpack(&b[..b.len() - 4]).len(), 1, "yarim kalan kayit atilir");
        assert!(unpack(&[1, 2, 3]).is_empty() && unpack(&[255; 64]).is_empty());
    }

    #[test]
    fn bildirimin_sahibi() {
        let own = |from, app, key, name, target| owns(from, app, key, name, target);
        assert!(own("com.squirrel.Discord.Discord", "Discord", "discord.exe", "Discord", "x.lnk"));
        assert!(own("electron.app.Antigravity", "", "antigravity.exe", "Google Antigravity", ""));
        assert!(own("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "WhatsApp", "whatsapp.root.exe", "WhatsApp", "shell:AppsFolder\\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"));
        assert!(!own("com.squirrel.Discord.Discord", "Discord", "brave.exe", "Brave", ""));
        assert!(!own("com.nvidia.nvapp", "NVIDIA App", "app.exe", "Baska", ""), "kisa ad rastgele eslesmez");
        assert!(!own("", "", "discord.exe", "", ""));
    }

    #[test]
    fn ilerleme_gorev_cubugundaki_gibi() {
        let mut m = Mark::default();
        m.value(0x8000);
        assert!((m.done.unwrap() - 0.5).abs() < 0.01 && !m.busy);
        m.state(8);
        assert!(m.stuck && m.done.is_some());
        m.state(1);
        assert!(m.busy && !m.stuck);
        m.value(10);
        assert!(!m.busy);
        m.state(0);
        assert_eq!(m.done, None);
    }
}
