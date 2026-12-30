//! Diskten okuma isteyen isler (simge, duvar kagidi, uygulama listesi) burada yapilir;
//! ekran bu yuzden hic takilmaz. Is yokken uyur.

use super::image;
use super::util::*;
use crate::gfx::Backdrop;
use crate::state::Entry;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use tiny_skia::Pixmap;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub enum Job {
    /// Dock simgesi: (anahtar, hedef, boyut)
    /// `true`: yuvarlak karenin icinde
    Icon(String, String, u32, bool),
    /// Cop kutusunda bir sey var mi?
    Bin,
    /// Pencerenin kendi simgesi: (anahtar, HICON)
    WindowIcon(String, isize, bool),
    /// Arama sonucu simgesi
    EntryIcon(String, u32),
    Wallpaper(RECT),
    Index,
    /// Raftaki dosyanin kucuk resmi
    Thumb(String, u32),
    /// Bildirimin sahibi olan uygulamanin simgesi
    Note(super::toast::Note, u32),
    /// Bluetooth kulaklik ve sarji
    Gear,
}

pub enum Done {
    Icon(String, Arc<Pixmap>),
    Bin(bool),
    /// None: simgesi yok
    EntryIcon(String, Option<Arc<Pixmap>>),
    /// Hangi ekranin duvar kagidi oldugu ekranin yerinden anlasilir
    Wallpaper(RECT, Backdrop),
    Index(Vec<Entry>),
    Thumb(String, Arc<Pixmap>),
    /// Raftaki dosya silinmis
    Gone(String),
    Note(super::toast::Note, Option<Arc<Pixmap>>),
    Gear(Option<crate::state::Headset>),
}

pub fn start(ui: Target, msg: u32) -> (Sender<Job>, Receiver<Done>) {
    let (tx, jobs) = channel::<Job>();
    let (done, rx) = channel();
    let _ = std::thread::Builder::new().name("yukleyici".into()).stack_size(1 << 20).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        while let Ok(j) = jobs.recv() {
            let r = match j {
                Job::Icon(k, t, s, plate) => image::icon(&t, s).map(|p| Done::Icon(k, Arc::new(shaped(p, plate)))),
                Job::WindowIcon(k, i, plate) => image::window_icon(i).map(|p| Done::Icon(k, Arc::new(shaped(p, plate)))),
                Job::Bin => {
                    let mut q = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
                    let ok = unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut q) }.is_ok();
                    Some(Done::Bin(ok && q.i64NumItems > 0))
                }
                Job::EntryIcon(t, s) => {
                    let i = image::icon(&t, s).map(Arc::new);
                    Some(Done::EntryIcon(t, i))
                }
                Job::Wallpaper(r) => Some(Done::Wallpaper(r, image::wallpaper(r))),
                Job::Index => Some(Done::Index(index())),
                Job::Gear => Some(Done::Gear(super::gear::headset())),
                Job::Thumb(p, _) if super::shelf::gone(&p) => Some(Done::Gone(p)),
                Job::Thumb(p, s) => image::thumb(&p, s).map(|i| Done::Thumb(p, Arc::new(i))),
                Job::Note(n, s) => {
                    let i = if n.from.is_empty() { None } else { image::icon(&super::apps::store_target(&n.from), s) };
                    Some(Done::Note(n, i.map(Arc::new)))
                }
            };
            if let Some(r) = r {
                if done.send(r).is_err() {
                    return;
                }
                ui.post(msg);
            }
        }
    });
    (tx, rx)
}

/// Dock simgesinin son hali
fn shaped(p: Pixmap, plate: bool) -> Pixmap {
    let p = image::trimmed(p);
    if plate { crate::plate::plated(&p).unwrap_or(p) } else { p }
}

/// Baslat menusundeki butun uygulamalar.
fn index() -> Vec<Entry> {
    let uses = load_uses();
    let mut v: Vec<Entry> = Vec::new();
    let mut add = |name: String, target: String| {
        if !name.is_empty() && !v.iter().any(|e| e.name == name) {
            let n = uses.get(&target).copied().unwrap_or(0);
            v.push(Entry { name, target, uses: n });
        }
    };
    let _ = (|| -> windows::core::Result<()> {
        unsafe {
            let folder: IShellItem = SHCreateItemFromParsingName(&HSTRING::from("shell:AppsFolder"), None)?;
            let list: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
            loop {
                let mut item = [None];
                let mut n = 0;
                if list.Next(&mut item, Some(&mut n)).is_err() || n == 0 {
                    return Ok(());
                }
                let Some(i) = item[0].take() else { return Ok(()) };
                let name = i.GetDisplayName(SIGDN_NORMALDISPLAY).map(take).unwrap_or_default();
                let id = i.GetDisplayName(SIGDN_PARENTRELATIVEPARSING).map(take).unwrap_or_default();
                if !id.is_empty() && !id.starts_with("http") {
                    add(name, super::apps::store_target(&id));
                }
            }
        }
    })();
    // Kabuk listesi okunamazsa Baslat menusu klasorlerini tara.
    if v.is_empty() {
        let mut add = |name: String, target: String| {
            if !v.iter().any(|e| e.name == name) {
                let n = uses.get(&target).copied().unwrap_or(0);
                v.push(Entry { name, target, uses: n });
            }
        };
        for (var, sub) in [("ProgramData", ""), ("APPDATA", "")] {
            if let Some(b) = std::env::var_os(var) {
                let d = std::path::PathBuf::from(b).join(sub).join("Microsoft\\Windows\\Start Menu\\Programs");
                walk(&d, 0, &mut add);
            }
        }
    }
    v
}

fn walk(dir: &std::path::Path, depth: u32, add: &mut dyn FnMut(String, String)) {
    if depth > 5 {
        return;
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, depth + 1, add);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
            add(p.file_stem().unwrap_or_default().to_string_lossy().into(), p.to_string_lossy().into());
        }
    }
}

fn uses_file() -> std::path::PathBuf {
    data_dir().join("kullanim.txt")
}

pub fn load_uses() -> HashMap<String, u32> {
    std::fs::read_to_string(uses_file())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t').and_then(|(n, t)| Some((t.to_string(), n.parse().ok()?))))
        .collect()
}

pub fn count_use(target: &str) {
    let mut m = load_uses();
    *m.entry(target.to_string()).or_default() += 1;
    let s: String = m.iter().map(|(t, n)| format!("{n}\t{t}\n")).collect();
    let _ = std::fs::write(uses_file(), s);
}

/// Acilamayan programlar; ana dongu adada soyler.
static FAILED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static TELL: OnceLock<(Target, u32)> = OnceLock::new();

pub fn tell(ui: Target, msg: u32) {
    let _ = TELL.set((ui, msg));
}

pub fn failed() -> Vec<String> {
    FAILED.lock().map(|mut v| std::mem::take(&mut *v)).unwrap_or_default()
}

pub fn open(target: String, args: String) {
    run("open", target, args);
}

/// Program acmak saniyeler surebilir (ag surucusu, izin penceresi); kendi is parcaciginda yapilir.
/// `verb`: "open" ya da yonetici icin "runas"
pub fn run(verb: &'static str, target: String, args: String) {
    std::thread::spawn(move || unsafe {
        fresh_env();
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let (v, t, a) = (HSTRING::from(verb), HSTRING::from(target.as_str()), HSTRING::from(args.as_str()));
        // Program kendi klasorunde baslar; kimisi dosyalarini orada arar.
        let dir = target.to_lowercase().ends_with(".exe").then(|| target.rfind('\\').map(|n| HSTRING::from(&target[..n]))).flatten();
        let mut i = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
            lpVerb: PCWSTR(v.as_ptr()),
            lpFile: PCWSTR(t.as_ptr()),
            lpParameters: PCWSTR(a.as_ptr()),
            lpDirectory: dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        let Err(e) = ShellExecuteExW(&mut i) else { return };
        // Izin penceresinde "Hayır" denmesi hata degildir.
        if e.code() != ERROR_CANCELLED.to_hresult() {
            if let Ok(mut f) = FAILED.lock() {
                f.push(target);
            }
            if let Some((ui, msg)) = TELL.get() {
                ui.post(*msg);
            }
        }
    });
}

/// Harici ekranin parlakligi (DDC/CI). Yavas oldugu icin yalnizca hizli ayarlar acikken calisir.
pub struct Brightness {
    pub tx: Sender<f32>,
    pub level: Arc<std::sync::Mutex<Option<f32>>>,
}

/// `mon`: parlakligi degisecek ekran (HMONITOR).
pub fn brightness(ui: Target, msg: u32, mon: isize) -> Brightness {
    use windows::Win32::Devices::Display::*;
    let (tx, rx) = channel::<f32>();
    let level = Arc::new(std::sync::Mutex::new(None));
    let out = level.clone();
    std::thread::spawn(move || unsafe {
        let mon = windows::Win32::Graphics::Gdi::HMONITOR(mon as *mut _);
        let mut n = 0;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(mon, &mut n).is_err() || n == 0 {
            return;
        }
        let mut v = vec![PHYSICAL_MONITOR::default(); n as usize];
        if GetPhysicalMonitorsFromHMONITOR(mon, &mut v).is_err() {
            return;
        }
        let h = v[0].hPhysicalMonitor;
        let (mut lo, mut cur, mut hi) = (0, 0, 0);
        if GetMonitorBrightness(h, &mut lo, &mut cur, &mut hi) != 0 && hi > lo {
            *out.lock().unwrap() = Some((cur.saturating_sub(lo)) as f32 / (hi - lo) as f32);
            ui.post(msg);
            while let Ok(x) = rx.recv() {
                // Surukleme sirasinda biriken degerlerin yalnizca sonuncusu uygulanir.
                let x = rx.try_iter().last().unwrap_or(x);
                SetMonitorBrightness(h, lo + ((hi - lo) as f32 * x.clamp(0.0, 1.0)).round() as u32);
            }
        }
        let _ = DestroyPhysicalMonitors(&v);
    });
    Brightness { tx, level }
}

#[allow(unused_imports)]
use Interface as _;
