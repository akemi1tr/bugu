//! Windows gorev cubugunu gizleme ve GERI GETIRME.
//!
//! Gizlenen cubugun geri gelmesi uc ayri yolla guvence altinda:
//!   1. program kapanirken (cokse bile) `restore`,
//!   2. program zorla oldurulurse bekci islemi (`--bekci`),
//!   3. ikisi de olurse `bugu.exe --geri-al`.

use super::util::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static HIDDEN: AtomicBool = AtomicBool::new(false);
static PEEK: AtomicBool = AtomicBool::new(false);

fn marker() -> PathBuf {
    data_dir().join("gorev_cubugu.durum")
}

pub fn tray() -> Option<HWND> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).ok() }
}

/// Diger ekranlardaki cubuklar; Windows her ekrana ayri bir tane koyar.
fn others() -> Vec<HWND> {
    let mut v: Vec<HWND> = Vec::new();
    // Listede geri donup sonsuza kadar dolasmasin diye sinirli.
    while v.len() < 16 {
        match unsafe { FindWindowExW(None, v.last().copied(), w!("Shell_SecondaryTrayWnd"), PCWSTR::null()) } {
            Ok(h) if !h.is_invalid() && !v.contains(&h) => v.push(h),
            _ => break,
        }
    }
    v
}

fn show(h: HWND, on: bool) {
    unsafe {
        let _ = ShowWindow(h, if on { SW_SHOWNA } else { SW_HIDE });
    }
}

fn state() -> u32 {
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) as u32 }
}

/// Kullanicinin kendi cubugu kendiliginden gizleniyor mu? Biz gizlediysek saklanan ayarina bakilir.
pub fn auto() -> bool {
    let was = std::fs::read_to_string(marker()).ok().and_then(|s| s.trim().parse().ok());
    was.unwrap_or_else(state) & ABS_AUTOHIDE != 0
}

fn set_state(h: HWND, s: u32) {
    let mut d =
        APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, lParam: LPARAM(s as isize), ..Default::default() };
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
}

pub fn hide() {
    let Some(h) = tray() else { return };
    if !HIDDEN.swap(true, SeqCst) && !marker().exists() {
        // Kullanicinin kendi ayarini sakla; cikista aynen geri konur.
        let _ = std::fs::write(marker(), state().to_string());
    }
    // Otomatik gizleme acilmazsa cubugun yeri bos kalir.
    set_state(h, ABS_AUTOHIDE);
    show(h, false);
    others().into_iter().for_each(|h| show(h, false));
}

pub fn restore() {
    let m = marker();
    let was = std::fs::read_to_string(&m).ok();
    if !HIDDEN.swap(false, SeqCst) && was.is_none() {
        return;
    }
    PEEK.store(false, SeqCst);
    others().into_iter().for_each(|h| show(h, true));
    if let Some(h) = tray() {
        show(h, true);
        set_state(h, was.and_then(|s| s.trim().parse().ok()).unwrap_or(0));
        let _ = std::fs::remove_file(m);
    }
}

pub fn peeking() -> bool {
    PEEK.load(SeqCst)
}

/// Bildirim alanina ulasmak icin asil cubugu kisa sureligine gosterir.
pub fn peek(on: bool) {
    if !HIDDEN.load(SeqCst) || PEEK.swap(on, SeqCst) == on {
        return;
    }
    let Some(h) = tray() else { return };
    unsafe {
        if on {
            let _ = ShowWindow(h, SW_SHOWNA);
            // Otomatik gizlenen cubuk odagi alinca yukari kayar.
            let _ = SetForegroundWindow(h);
        } else {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}

/// Baslat menusu acilinca Windows cubugu kendiliginden gosterir; yeniden gizle.
/// Asil cubuk one alinmis mi ya da fare uzerinde mi?
pub fn in_use() -> bool {
    let Some(h) = tray() else { return false };
    unsafe {
        let (mut p, mut r) = (POINT::default(), RECT::default());
        let _ = GetCursorPos(&mut p);
        let _ = GetWindowRect(h, &mut r);
        GetForegroundWindow() == h || p.x >= r.left && p.x < r.right && p.y >= r.top - 40 && p.y < r.bottom + 40
    }
}

pub fn shown_again(h: HWND) {
    if HIDDEN.load(SeqCst) && (!peeking() && Some(h) == tray() || others().contains(&h)) {
        show(h, false);
    }
}

/// Ayri, kucuk bir islem: ana program olurse cubugu geri getirir.
/// Windows'ta degistirdigimiz her seyi eski haline getirir.
pub fn undo_all() {
    super::genie::restore();
    super::band::restore();
    super::game::restore();
    super::pointer::restore();
    restore();
}

pub fn guard(pid: u32) {
    unsafe {
        if let Some(p) = Process::open(pid, PROCESS_SYNCHRONIZE) {
            WaitForSingleObject(p.0, INFINITE);
        }
    }
    if marker().exists() {
        restore();
    }
    super::game::restore();
    super::pointer::restore();
    super::genie::restore();
    super::band::restore();
}

pub fn spawn_guard() {
    use std::os::windows::process::CommandExt;
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe)
            .args(["--bekci", &std::process::id().to_string()])
            .creation_flags((DETACHED_PROCESS | CREATE_BREAKAWAY_FROM_JOB).0)
            .spawn()
            .or_else(|_| {
                std::process::Command::new(std::env::current_exe()?)
                    .args(["--bekci", &std::process::id().to_string()])
                    .creation_flags(DETACHED_PROCESS.0)
                    .spawn()
            });
    }
}

/// Buyutulen pencerelerin altina girmeyecegi serit.
pub struct AppBar {
    hwnd: HWND,
    /// Istenen yer: ekran, ustte mi, kalinlik
    want: Option<(RECT, bool, i32)>,
    /// En son istenen yer
    at: RECT,
}

/// `free`: ekranin bos kalan kismi. Serit onun kenarina yaslanir.
fn strip(mut free: RECT, top: bool, size: i32) -> RECT {
    if top {
        free.bottom = free.top + size;
    } else {
        free.top = free.bottom - size;
    }
    free
}

impl AppBar {
    pub fn new(hwnd: HWND, callback: u32) -> Self {
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uCallbackMessage: callback,
            ..Default::default()
        };
        unsafe { SHAppBarMessage(ABM_NEW, &mut d) };
        Self { hwnd, want: None, at: RECT::default() }
    }

    pub fn reserve(&mut self, screen: RECT, top: bool, size: i32) {
        self.want = Some((screen, top, size));
        self.fit();
    }

    /// Seridi kenara yaslar. Gizlenen gorev cubugu yerini gec birakir; o birakmadan istenen
    /// serit onun ustunde asili kalir, altinda bosluk olur. Yer degistikce yeniden cagrilir.
    pub fn fit(&mut self) {
        let Some((screen, top, size)) = self.want else { return };
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: self.hwnd,
            uEdge: if top { ABE_TOP } else { ABE_BOTTOM },
            rc: screen,
            ..Default::default()
        };
        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut d);
            d.rc = strip(d.rc, top, size);
            // Ayni yer yeniden istenmez: her istek butun cubuklara haber yollar, sonu gelmezdi.
            if d.rc != self.at {
                self.at = d.rc;
                SHAppBarMessage(ABM_SETPOS, &mut d);
            }
        }
    }
}

impl Drop for AppBar {
    fn drop(&mut self) {
        let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: self.hwnd, ..Default::default() };
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut d) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gorev cubugu cekilince serit ekranin dibine iner, altinda bosluk kalmaz.
    #[test]
    fn serit_bos_kalan_kenara_yaslanir() {
        let free = |top, bottom| RECT { left: 1920, top, right: 3840, bottom };
        assert_eq!(strip(free(129, 1161), false, 70), free(1091, 1161), "cubuk dururken ustunde");
        assert_eq!(strip(free(129, 1209), false, 70), free(1139, 1209), "cubuk gidince dipte");
        assert_eq!(strip(free(129, 1209), true, 50), free(129, 179));
    }
}
