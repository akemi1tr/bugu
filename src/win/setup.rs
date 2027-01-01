//! Kurulum ve kaldirma. Ayri bir arac yoktur: exe'nin adi "Bugu-Setup" ile basliyorsa kurulum acilir,
//! `--kaldir` ile kaldirma. Yalnizca kullanicinin kendi klasorune yazar, yonetici izni gerekmez.

use super::util::*;
use super::window::{self, Dib};
use super::{image, status, update};
use crate::gfx::{Backdrop, Canvas};
use crate::text::Text;
use crate::ui::setup::{logo, Hit, Mode, Setup, Stage, H, PAD, W};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bugu");
const EXE: &str = "bugu.exe";
const LINK: &str = "Buğu.lnk";

/// Exe ile birlikte konanlar. Kaldirirken yalnizca bunlar silinir.
const FILES: [(&str, &[u8]); 4] = [
    ("BENIOKU.txt", include_bytes!("../../BENIOKU.txt")),
    ("gorev-cubugunu-geri-getir.bat", include_bytes!("../../gorev-cubugunu-geri-getir.bat")),
    ("lisanslar/LICENSE-Urbanist.txt", include_bytes!("../../lisanslar/LICENSE-Urbanist.txt")),
    ("lisanslar/KUTUPHANELER.txt", include_bytes!("../../lisanslar/KUTUPHANELER.txt")),
];

/// Komut satirindan ya da exe'nin adindan ne istendigi. None: Buğu'nun kendisi acilacak.
pub fn wanted(exe: &str, args: &[String]) -> Option<bool> {
    match args.first().map(String::as_str) {
        Some("--kur") => Some(true),
        Some("--kaldir" | "--kaldir-gecici") => Some(false),
        None if file_name(exe).starts_with("bugu-setup") => Some(true),
        _ => None,
    }
}

fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok().map(|p| PathBuf::from(take(p))) }
}

fn home() -> Option<PathBuf> {
    known(&FOLDERID_LocalAppData).map(|d| d.join("Programs").join("Bugu"))
}

fn links() -> [Option<PathBuf>; 2] {
    [known(&FOLDERID_Programs), known(&FOLDERID_Desktop)].map(|d| d.map(|d| d.join(LINK)))
}

fn put_text(name: PCWSTR, v: &str) {
    let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32) };
}

fn put_number(name: PCWSTR, v: u32) {
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_DWORD.0, Some(&v as *const _ as *const _), 4) };
}

/// Ayarlar > Uygulamalar listesindeki yeri
fn installed_at() -> Option<PathBuf> {
    let (mut buf, mut n) = ([0u16; 1024], 2048u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut n)) };
    (r.0 == 0).then(|| PathBuf::from(from_buf(&buf)))
}

/// Kendiliginden guncellenince listedeki surum de degissin.
pub fn note_version() {
    let here = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    if here.is_some() && installed_at() == here {
        put_text(w!("DisplayVersion"), update::NOW);
    }
}

fn shortcut(at: &Path, exe: &Path) -> windows::core::Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(d) = exe.parent() {
            l.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?;
        }
        l.SetDescription(w!("Buğu: sıvı camlı masaüstü"))?;
        windows::core::Interface::cast::<IPersistFile>(&l)?.Save(&HSTRING::from(at.as_os_str()), true)
    }
}

/// Acik olan Buğu'yu kibarca kapatir ve bitmesini bekler.
fn close_running() -> bool {
    let find = || unsafe { FindWindowW(w!("BuguPencere"), w!("BuguMerkez")).ok() };
    let Some(h) = find() else { return true };
    unsafe {
        let _ = PostMessageW(Some(h), super::M_QUIT, WPARAM(0), LPARAM(0));
    }
    for _ in 0..100 {
        std::thread::sleep(Duration::from_millis(100));
        if find().is_none() {
            // Yan islemler de kapansin.
            std::thread::sleep(Duration::from_millis(700));
            return true;
        }
    }
    false
}

type Tell<'a> = &'a dyn Fn(&str, f32);

/// Exe ve yanindakileri `to` klasorune koyar. Calisan eski exe silinemez, adi degistirilir.
fn copy(from: &[u8], to: &Path) -> std::io::Result<PathBuf> {
    let exe = to.join(EXE);
    std::fs::create_dir_all(to)?;
    let half = to.join("bugu.inen");
    std::fs::write(&half, from)?;
    if exe.exists() {
        let old = to.join("bugu.eski.exe");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old)?;
        let _ = std::fs::remove_file(&old);
    }
    std::fs::rename(&half, &exe)?;
    for (name, data) in FILES {
        let f = to.join(name);
        std::fs::create_dir_all(f.parent().unwrap_or(to))?;
        std::fs::write(f, data)?;
    }
    Ok(exe)
}

fn install(boot: bool, desk: bool, tell: Tell) -> Result<PathBuf, String> {
    let to = home().ok_or("Klasör bulunamadı")?;
    tell("Açık olan Buğu kapatılıyor", 0.15);
    if !close_running() {
        return Err("Açık olan Buğu kapanmadı. Elle kapatıp yeniden dene.".into());
    }
    tell("Dosyalar kopyalanıyor", 0.5);
    let own = std::env::current_exe().and_then(std::fs::read).map_err(|e| format!("Dosya okunamadı: {e}"))?;
    let exe = copy(&own, &to).map_err(|e| format!("Klasöre yazılamadı: {e}"))?;
    tell("Kısayollar ekleniyor", 0.8);
    let [menu, desktop] = links();
    if let Some(l) = menu {
        let _ = shortcut(&l, &exe);
    }
    if let Some(l) = desktop.filter(|_| desk) {
        let _ = shortcut(&l, &exe);
    }
    if boot {
        status::set_autostart_to(&exe);
    } else if status::autostart_path().is_some_and(|p| Path::new(&p) == exe) {
        status::set_autostart(false);
    }
    let path = exe.display().to_string();
    put_text(w!("DisplayName"), "Buğu");
    put_text(w!("DisplayVersion"), update::NOW);
    put_text(w!("Publisher"), "akemi1tr");
    put_text(w!("DisplayIcon"), &path);
    put_text(w!("InstallLocation"), &to.display().to_string());
    put_text(w!("UninstallString"), &format!("\"{path}\" --kaldir"));
    put_text(w!("URLInfoAbout"), "https://github.com/akemi1tr/bugu");
    put_number(w!("EstimatedSize"), (own.len() / 1024) as u32);
    put_number(w!("NoModify"), 1);
    put_number(w!("NoRepair"), 1);
    tell("Tamam", 1.0);
    Ok(exe)
}

/// `dir`deki kendi dosyalarimizi siler. Baska dosya varsa klasorle birlikte durur.
fn erase(dir: &Path) -> std::io::Result<()> {
    for (name, _) in FILES {
        let _ = std::fs::remove_file(dir.join(name));
    }
    let _ = std::fs::remove_dir(dir.join("lisanslar"));
    for f in std::fs::read_dir(dir)?.flatten() {
        let name = f.file_name().to_string_lossy().to_lowercase();
        if matches!(name.as_str(), "bugu.eski.exe" | "bugu.inen" | "bugu.bozuk") || name.starts_with("bugu-") && name.ends_with(".yeni.exe") {
            let _ = std::fs::remove_file(f.path());
        }
    }
    // Yan islemler birkac saniye daha dosyayi tutabilir.
    let exe = dir.join(EXE);
    let mut r = Ok(());
    for _ in 0..40 {
        r = std::fs::remove_file(&exe);
        if r.is_ok() || !exe.exists() {
            let _ = std::fs::remove_dir(dir);
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    r
}

fn uninstall(dir: &Path, data: bool, tell: Tell) -> Result<(), String> {
    tell("Buğu kapatılıyor", 0.2);
    if !close_running() {
        return Err("Buğu kapanmadı. Elle kapatıp yeniden dene.".into());
    }
    // Once Windows'un eski hali; dosyalar silinince bunu yapacak kimse kalmaz.
    super::taskbar::undo_all();
    tell("Kısayollar siliniyor", 0.5);
    let exe = dir.join(EXE);
    for l in links().into_iter().flatten() {
        let ours = image::read_link(&l.to_string_lossy()).is_some_and(|k| Path::new(&k.path) == exe);
        if ours {
            let _ = std::fs::remove_file(l);
        }
    }
    if status::autostart_path().is_some_and(|p| Path::new(&p) == exe) {
        status::set_autostart(false);
    }
    tell("Dosyalar siliniyor", 0.8);
    erase(dir).map_err(|e| format!("Silinemedi: {e}"))?;
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, KEY) };
    if data {
        let _ = std::fs::remove_dir_all(data_dir());
    }
    tell("Tamam", 1.0);
    Ok(())
}

/// Calisan exe kendini silemez: kaldirma, gecici klasordeki kopyadan surer.
fn from_temp(more: &[String]) -> Option<()> {
    let own = std::env::current_exe().ok()?;
    let tmp = std::env::temp_dir().join("Bugu-Kaldir.exe");
    std::fs::write(&tmp, std::fs::read(&own).ok()?).ok()?;
    std::process::Command::new(tmp).arg("--kaldir-gecici").arg(own.parent()?).args(more).spawn().ok().map(drop)
}

enum Said {
    Step(String, f32),
    Done(Option<PathBuf>),
    Fail(String),
}

fn work(install_: bool, on: [bool; 2], dir: Option<PathBuf>, tx: Sender<Said>) {
    let _ = std::thread::Builder::new().name("kurulum".into()).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let tell = |t: &str, f: f32| {
            let _ = tx.send(Said::Step(t.into(), f));
            // Adimlar goz acip kapayana kadar biter; ne yapildigi okunabilsin.
            std::thread::sleep(Duration::from_millis(350));
        };
        let r = if install_ {
            install(on[0], on[1], &tell).map(Some)
        } else {
            dir.ok_or_else(|| "Klasör bulunamadı".to_string()).and_then(|d| uninstall(&d, on[0], &tell)).map(|_| None)
        };
        let _ = tx.send(r.map_or_else(Said::Fail, Said::Done));
    });
}

pub fn main(install_: bool, args: &[String]) {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    if !install_ && args.first().is_some_and(|a| a == "--kaldir") && from_temp(&args[1..]).is_some() {
        return;
    }
    let dir = if install_ { None } else { args.get(1).filter(|a| !a.starts_with("--")).map(PathBuf::from).or_else(installed_at) };
    let again = home().is_some_and(|d| d.join(EXE).exists());
    let mode = if !install_ { Mode::Remove } else if again { Mode::Again } else { Mode::Install };
    // `--sessiz`: pencere acmadan; Windows ile baslatma ayarina dokunmaz. Olmadiysa cikis kodu 1.
    if args.iter().any(|a| a == "--sessiz") {
        let tell = |_: &str, _: f32| {};
        let ok = if install_ {
            let boot = status::autostart_path().is_some_and(|p| home().is_some_and(|h| Path::new(&p) == h.join(EXE)));
            install(boot, false, &tell).is_ok()
        } else {
            dir.is_some_and(|d| uninstall(&d, false, &tell).is_ok())
        };
        std::process::exit(!ok as i32);
    }
    // Ustune kurarken eski secim durur.
    let boot = mode == Mode::Install || status::autostart();
    show(mode, [install_ && boot, false], dir);
}

fn show(mode: Mode, on: [bool; 2], dir: Option<PathBuf>) -> Option<()> {
    window::register_class();
    crate::lang::set(chosen());
    let hwnd = window::create(WS_EX_LAYERED | WS_EX_APPWINDOW, (0, 0)).ok()?;
    let (s, at) = unsafe {
        let _ = SetWindowTextW(hwnd, &HSTRING::from(&*crate::lang::tr(if mode == Mode::Remove { "Buğu'yu kaldır" } else { "Buğu Kurulumu" })));
        let s = (GetDpiForWindow(hwnd) as f32 / 96.0).max(0.5);
        let mut r = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        (s, r)
    };
    let (w, h) = (((W + 2.0 * PAD) * s).ceil() as u32, ((H + 2.0 * PAD) * s).ceil() as u32);
    let mut pos = POINT { x: (at.left + at.right - w as i32) / 2, y: ((at.top + at.bottom - h as i32) / 2).max(at.top) };
    let mut text = Text::new(&[], map_file);
    let c = crate::config::Config::default();
    let (sw, sh) = ((W * s).ceil() as u32, (H * s).ceil() as u32);
    let px = crate::scene::Scene::Aurora.render(sw, sh, &crate::scene::Tone { dark: c.tint, accent: c.accent });
    let scene = tiny_skia::Pixmap::from_vec(px, tiny_skia::IntSize::from_wh(sw, sh)?)?;
    let back = Backdrop::part(scene.clone(), 1, (PAD * s, PAD * s), None);
    let mut ui = Setup::new(mode, on, logo((96.0 * s).round() as u32, &mut text));
    let dib = Dib::new(w, h)?;
    let mut cache = Default::default();
    let (tx, rx) = channel();
    let (mut done, mut down, mut shown) = (None::<PathBuf>, None::<Hit>, false);
    let mut last = Instant::now();
    loop {
        let mut m = MSG::default();
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        while let Ok(o) = rx.try_recv() {
            ui.go_to(match o {
                Said::Step(t, f) => Stage::Work(t, f),
                Said::Done(p) => {
                    done = p;
                    Stage::Done
                }
                Said::Fail(t) => Stage::Fail(t),
            });
        }
        for e in window::events() {
            let p = ((e.l as i16) as f32 / s, ((e.l >> 16) as i16) as f32 / s);
            let mut hit = None;
            match e.msg {
                WM_MOUSEMOVE => {
                    ui.hover(Some(p));
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                    let _ = unsafe { TrackMouseEvent(&mut t) };
                }
                WM_MOUSELEAVE => ui.hover(None),
                WM_LBUTTONDOWN => {
                    down = ui.hit(p);
                    if down.is_none() && !ui.pet(p) {
                        // Bos yerinden tutulup tasinir.
                        unsafe {
                            let _ = ReleaseCapture();
                            SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
                            let mut r = RECT::default();
                            let _ = GetWindowRect(hwnd, &mut r);
                            pos = POINT { x: r.left, y: r.top };
                        }
                        last = Instant::now();
                    }
                }
                WM_LBUTTONUP => hit = ui.hit(p).filter(|h| down.take() == Some(*h)),
                WM_KEYDOWN if e.w == VK_ESCAPE.0 as usize && !ui.busy() => hit = Some(Hit::Close),
                WM_KEYDOWN if e.w == VK_RETURN.0 as usize && !ui.busy() => hit = Some(Hit::Go),
                WM_CLOSE if !ui.busy() => hit = Some(Hit::Close),
                _ => {}
            }
            match hit {
                Some(Hit::Close) => return Some(()),
                Some(Hit::Switch(n)) => ui.switch(n),
                Some(Hit::Go) if ui.stage == Stage::Done => {
                    if let Some(exe) = &done {
                        let _ = std::process::Command::new(exe).arg("--yeni").current_dir(exe.parent()?).spawn();
                    }
                    return Some(());
                }
                Some(Hit::Go) => {
                    ui.go_to(Stage::Work("Hazırlanıyor".into(), 0.05));
                    work(mode != Mode::Remove, ui.on, dir.clone(), tx.clone());
                }
                None => {}
            }
        }
        let now = Instant::now();
        ui.tick((now - last).as_secs_f32().min(0.05));
        last = now;
        unsafe {
            let px = std::slice::from_raw_parts_mut(dib.bits, (w * h * 4) as usize);
            px.fill(0);
            ui.paint(&mut Canvas::new(px, w, h, s, (0.0, 0.0), &mut text, &mut cache)?, &back, &scene);
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let size = SIZE { cx: w as i32, cy: h as i32 };
            let _ = UpdateLayeredWindow(hwnd, None, Some(&pos), Some(&size), Some(dib.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
            if !std::mem::replace(&mut shown, true) {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
            let _ = DwmFlush();
        }
        // Ekran kapaliyken beklemeden donmesin.
        if let Some(left) = Duration::from_millis(14).checked_sub(now.elapsed()) {
            std::thread::sleep(left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ne_zaman_kurulum_acilir() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(wanted("C:\\x\\Bugu-Setup.exe", &[]), Some(true));
        assert_eq!(wanted("C:\\x\\Bugu-Setup (1).exe", &[]), Some(true), "tarayici adi degistirebilir");
        assert_eq!(wanted("C:\\Bugu-Setup\\bugu.exe", &[]), None);
        assert_eq!(wanted("C:\\x\\bugu.exe", &a(&["--kaldir"])), Some(false));
        assert_eq!(wanted("C:\\x\\Bugu-Setup.exe", &a(&["--mercek"])), None);
    }

    #[test]
    fn dosyalar_konur_ve_yalnizca_bizimkiler_silinir() {
        let d = std::env::temp_dir().join(format!("bugu-kurulum-{}", std::process::id()));
        assert_eq!(std::fs::read(copy(b"bir", &d).unwrap()).unwrap(), b"bir");
        assert_eq!(std::fs::read(copy(b"iki", &d).unwrap()).unwrap(), b"iki", "ustune kurulur");
        assert!(d.join("lisanslar/KUTUPHANELER.txt").exists() && !d.join("bugu.inen").exists() && !d.join("bugu.eski.exe").exists());
        std::fs::write(d.join("benim.txt"), "x").unwrap();
        erase(&d).unwrap();
        let left: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|f| f.file_name()).collect();
        assert_eq!(left, ["benim.txt"], "baskasinin dosyasi durur");
        std::fs::remove_file(d.join("benim.txt")).unwrap();
        copy(b"uc", &d).unwrap();
        erase(&d).unwrap();
        assert!(!d.exists());
    }

    #[test]
    fn kisayol_dogru_yeri_gosterir() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let d = std::env::temp_dir().join(format!("bugu-kisayol-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (exe, l) = (d.join(EXE), d.join(LINK));
        std::fs::write(&exe, "x").unwrap();
        shortcut(&l, &exe).unwrap();
        assert_eq!(Path::new(&image::read_link(&l.to_string_lossy()).unwrap().path).file_name(), exe.file_name());
        std::fs::remove_dir_all(d).unwrap();
    }
}
