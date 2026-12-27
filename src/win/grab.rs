//! Alt basiliyken pencereyi neresinden tutarsan tut, suruklenir.
//! Fare yalnizca sol Alt basiliyken dinlenir; Alt basili degilken bu is parcacigi uyur.

use super::apps;
use super::util::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Kendi gonderdigimiz fare tiklamalarinin isareti.
const OURS: usize = 0x4255_4755;
/// Hicbir tusa ait olmayan kod: Alt birakilinca programin menusu acilmasin diye gonderilir.
const NO_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

/// Birakilinca is parcacigi biter.
pub struct Grab {
    thread: u32,
}

impl Drop for Grab {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

/// Suren tasima. Fare olayi yalnizca yeri yazar, pencereyi ayri bir is parcacigi kare basina bir kez tasir.
struct Move {
    window: Target,
    /// Farenin pencere icindeki yeri
    grip: (i32, i32),
    at: AtomicU64,
    done: AtomicBool,
}

enum Hold {
    None,
    /// Basildi ama henuz kaydirilmadi; kaydirilmazsa tiklama programa geri verilir.
    Armed { window: HWND, at: POINT, full: bool },
    Moving(Arc<Move>),
}

struct Local {
    skip: Vec<String>,
    held: bool,
    hook: Option<HHOOK>,
    hold: Hold,
}

thread_local! {
    static LOCAL: RefCell<Local> = const { RefCell::new(Local { skip: Vec::new(), held: false, hook: None, hold: Hold::None }) };
}

fn pack(p: POINT) -> u64 {
    (p.x as u32 as u64) << 32 | p.y as u32 as u64
}

fn unpack(v: u64) -> (i32, i32) {
    ((v >> 32) as u32 as i32, v as u32 as i32)
}

fn down(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

/// Noktadaki tasinabilir pencere ve tam boy (ekrani kaplamis) olup olmadigi.
fn target(p: POINT, skip: &[String]) -> Option<(HWND, bool)> {
    unsafe {
        let h = GetAncestor(WindowFromPoint(p), GA_ROOT);
        if h.is_invalid() || h == GetDesktopWindow() || h == GetShellWindow() || IsHungAppWindow(h).as_bool() {
            return None;
        }
        let pid = apps::pid(h);
        if pid == std::process::id() || matches!(apps::class(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return None;
        }
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        // Baslik cubugu olmayan pencereler (oyun, menu, ipucu) yerinde kalir.
        if style & WS_CAPTION.0 != WS_CAPTION.0 && style & WS_THICKFRAME.0 == 0 {
            return None;
        }
        if process_path(pid).is_some_and(|p| skip.contains(&file_name(&p))) {
            return None;
        }
        Some((h, IsZoomed(h).as_bool()))
    }
}

/// Ekrani kaplayan pencereyi eski boyuna dondurup farenin altina getirir.
fn shrink(h: HWND, p: POINT) -> Option<RECT> {
    unsafe {
        let mut full = RECT::default();
        GetWindowRect(h, &mut full).ok()?;
        let size = |r: RECT| (r.right - r.left, r.bottom - r.top);
        let mut w = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        if GetWindowPlacement(h, &mut w).is_ok() {
            // Kuculurken eski yerine ugramasin, dogrudan farenin altina gelsin.
            let r = under(full, size(w.rcNormalPosition), p);
            w.rcNormalPosition = r;
            w.showCmd = SW_SHOWNORMAL.0 as u32;
            w.flags = WPF_ASYNCWINDOWPLACEMENT;
            if SetWindowPlacement(h, &w).is_ok() {
                return Some(r);
            }
        }
        let _ = ShowWindow(h, SW_RESTORE);
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        (!IsZoomed(h).as_bool()).then(|| under(full, size(r), p))
    }
}

/// Fare, kucuk pencerede de ayni oranda dursun.
fn under(full: RECT, (w, h): (i32, i32), p: POINT) -> RECT {
    let part = |a: i32, lo: i32, hi: i32, n: i32| (a - lo) as i64 * n as i64 / (hi - lo).max(1) as i64;
    let left = p.x - part(p.x, full.left, full.right, w) as i32;
    let top = p.y - part(p.y, full.top, full.bottom, h) as i32;
    RECT { left, top, right: left + w, bottom: top + h }
}

fn begin(h: HWND, at: POINT, full: bool) -> Option<Arc<Move>> {
    let mut r = RECT::default();
    unsafe {
        if full {
            r = shrink(h, at)?;
        } else {
            GetWindowRect(h, &mut r).ok()?;
        }
    }
    tap_blank();
    let m = Arc::new(Move { window: Target::new(h), grip: (at.x - r.left, at.y - r.top), at: AtomicU64::new(pack(at)), done: AtomicBool::new(false) });
    let run = m.clone();
    std::thread::Builder::new().name("tasi".into()).stack_size(256 << 10).spawn(move || carry(&run)).ok()?;
    Some(m)
}

fn carry(m: &Move) {
    unsafe {
        let _ = SetForegroundWindow(m.window.hwnd());
    }
    let mut last = m.at.load(Relaxed);
    loop {
        let t = Instant::now();
        let done = m.done.load(Relaxed);
        let now = m.at.load(Relaxed);
        if now != last {
            last = now;
            let (x, y) = unpack(now);
            let f = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;
            if unsafe { SetWindowPos(m.window.hwnd(), None, x - m.grip.0, y - m.grip.1, 0, 0, f) }.is_err() {
                return;
            }
        }
        if done {
            return;
        }
        let _ = unsafe { DwmFlush() };
        // Ekran kapaliyken ya da DWM yokken beklemeden doner.
        if t.elapsed() < Duration::from_micros(300) {
            std::thread::sleep(Duration::from_micros(6900));
        }
    }
}

fn tap_blank() {
    let ev = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: NO_KEY, dwFlags: f, ..Default::default() } } };
    unsafe { SendInput(&[ev(KEYBD_EVENT_FLAGS(0)), ev(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32) };
}

/// Kaydirma olmadi: yuttugumuz tiklamayi programa ver.
fn replay() {
    let ev = |f| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: f, dwExtraInfo: OURS, ..Default::default() } } };
    // Solak kullanimda Windows tuslari cevirir; ayni fiziksel tus gonderilsin.
    let swap = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let (a, b) = if swap { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    unsafe { SendInput(&[ev(a), ev(b)], size_of::<INPUT>() as i32) };
}

/// true: olay yutulsun.
fn mouse(msg: u32, m: &MSLLHOOKSTRUCT) -> bool {
    if m.dwExtraInfo == OURS {
        return false;
    }
    // Pencere one gelirken kanca ic ice cagrilabilir; o sirada gelen olaya karisma.
    LOCAL.with(|l| l.try_borrow_mut().is_ok_and(|mut l| step(&mut l, msg, m)))
}

fn step(l: &mut Local, msg: u32, m: &MSLLHOOKSTRUCT) -> bool {
    match msg {
        WM_LBUTTONDOWN => {
            if !matches!(l.hold, Hold::None) || !down(VK_LMENU) || down(VK_CONTROL) || down(VK_SHIFT) || down(VK_LWIN) || down(VK_RWIN) {
                return false;
            }
            match target(m.pt, &l.skip) {
                Some((window, full)) => {
                    l.hold = Hold::Armed { window, at: m.pt, full };
                    true
                }
                None => false,
            }
        }
        WM_MOUSEMOVE => {
            match &l.hold {
                Hold::Moving(v) => v.at.store(pack(m.pt), Relaxed),
                Hold::Armed { window, at, full } => {
                    let far = unsafe { GetSystemMetrics(SM_CXDRAG) }.max(4);
                    if (m.pt.x - at.x).abs() >= far || (m.pt.y - at.y).abs() >= far {
                        // Tasinamiyorsa (yonetici penceresi gibi) birakilana kadar sessizce bekle.
                        if let Some(v) = begin(*window, *at, *full) {
                            v.at.store(pack(m.pt), Relaxed);
                            l.hold = Hold::Moving(v);
                        }
                    }
                }
                Hold::None => {}
            }
            false
        }
        WM_LBUTTONUP => match std::mem::replace(&mut l.hold, Hold::None) {
            Hold::None => false,
            Hold::Armed { .. } => {
                replay();
                true
            }
            Hold::Moving(v) => {
                v.at.store(pack(m.pt), Relaxed);
                v.done.store(true, Relaxed);
                true
            }
        },
        _ => false,
    }
}

unsafe extern "system" fn hook(code: i32, w: WPARAM, p: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && mouse(w.0 as u32, &*(p.0 as *const MSLLHOOKSTRUCT)) {
        return LRESULT(1);
    }
    let r = CallNextHookEx(None, code, w, p);
    // Alt'in birakildigi haberi kacmis olabilir (kilit ekrani gibi).
    if w.0 as u32 == WM_MOUSEMOVE && !down(VK_LMENU) {
        let _ = PostThreadMessageW(GetCurrentThreadId(), WM_APP, WPARAM(0), LPARAM(0));
    }
    r
}

/// Alt basildi ya da birakildi: fareyi dinlemeye basla ya da birak.
fn alt(on: bool) {
    LOCAL.with_borrow_mut(|l| {
        l.held = on;
        if on && l.hook.is_none() {
            l.hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(hook), GetModuleHandleW(None).ok().map(Into::into), 0) }.ok();
        }
    });
    rest();
}

/// Alt birakildi ve suren is yoksa kancayi kaldir.
fn rest() {
    LOCAL.with_borrow_mut(|l| {
        if !l.held && matches!(l.hold, Hold::None) {
            if let Some(h) = l.hook.take() {
                let _ = unsafe { UnhookWindowsHookEx(h) };
            }
        }
    });
}

/// Sol Alt mi? Sag Alt (AltGr) E0 isaretiyle gelir, ona dokunulmaz.
fn left_alt(l: LPARAM) -> Option<bool> {
    unsafe {
        let mut r = RAWINPUT::default();
        let mut n = size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(HRAWINPUT(l.0 as *mut _), RID_INPUT, Some(&mut r as *mut _ as *mut _), &mut n, size_of::<RAWINPUTHEADER>() as u32);
        if got == u32::MAX || r.header.dwType != RIM_TYPEKEYBOARD.0 {
            return None;
        }
        let k = r.data.keyboard;
        (k.VKey == VK_MENU.0 && k.Flags as u32 & RI_KEY_E0 == 0).then_some(k.Flags as u32 & RI_KEY_BREAK == 0)
    }
}

fn listen(on: Option<HWND>) -> bool {
    let d = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,
        dwFlags: if on.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: on.unwrap_or_default(),
    };
    unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32).is_ok() }
}

pub fn start(skip: Vec<String>) -> Option<Grab> {
    let (tx, rx) = std::sync::mpsc::channel();
    let run = move || unsafe {
        let inst = GetModuleHandleW(None).ok().map(Into::into);
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, inst, None);
        let mut m = MSG::default();
        // Ileti kuyrugu kurulsun ki kapatma istegi kaybolmasin.
        let _ = PeekMessageW(&mut m, None, WM_USER, WM_USER, PM_NOREMOVE);
        let Some(h) = h.ok().filter(|h| listen(Some(*h))) else { return };
        LOCAL.with_borrow_mut(|l| l.skip = skip);
        let _ = tx.send(GetCurrentThreadId());
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            match m.message {
                WM_INPUT => {
                    if let Some(on) = left_alt(m.lParam) {
                        alt(on);
                    }
                }
                WM_APP if m.hwnd.is_invalid() && !down(VK_LMENU) => alt(false),
                _ => {}
            }
            DispatchMessageW(&m);
        }
        listen(None);
        LOCAL.with_borrow_mut(|l| {
            if let Hold::Moving(v) = std::mem::replace(&mut l.hold, Hold::None) {
                v.done.store(true, Relaxed);
            }
            l.held = false;
        });
        rest();
        let _ = DestroyWindow(h);
    };
    std::thread::Builder::new().name("tasima".into()).stack_size(512 << 10).spawn(run).ok()?;
    rx.recv().ok().map(|thread| Grab { thread })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eksi_koordinat_bozulmaz() {
        for p in [(0, 0), (-1920, 40), (3840, -200), (-1, -1)] {
            assert_eq!(unpack(pack(POINT { x: p.0, y: p.1 })), p);
        }
    }

    #[test]
    fn kuculen_pencere_farenin_altinda_kalir() {
        let full = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let r = under(full, (960, 540), POINT { x: 1440, y: 20 });
        assert_eq!((r.left, r.top, r.right, r.bottom), (720, 10, 1680, 550));
    }
}
