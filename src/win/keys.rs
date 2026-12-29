//! Win, Win+A, Win+S, Win+V ve ses tuslari: Windows'un kendi pencereleri yerine Buğu'nunkiler acilsin.
//! Sol Alt'i da `grab` icin bu kanca izler. Ham giris (raw input) kullanilmaz: onu kullanan programin
//! kancasi, kendi penceresi ondeyken Windows tarafindan cagrilmaz ve Win tusu kacardi.
//! Yalnizca bu tuslara bakilir, hicbir tus saklanmaz ya da baska yere yollanmaz. Tam ekran
//! oyunda ve yonetici pencerelerinde tuslar Windows'undur.

use super::util::*;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Start,
    Quick,
    Search,
    Clips,
    Louder,
    Softer,
    Mute,
}

pub const ALL: [Press; 7] = [Press::Start, Press::Quick, Press::Search, Press::Clips, Press::Louder, Press::Softer, Press::Mute];

/// Buğu'nun kendi yolladigi tuslarin isareti; kanca onlara karismaz.
pub const OURS: usize = 0x4255_4b59;

/// Tam ekran bir oyun onde: tuslara karisma.
pub static OFF: AtomicBool = AtomicBool::new(false);
/// Win ve ses tuslari bizim mi? Degilse kanca yalnizca Alt'i izler.
pub static OURS_ON: AtomicBool = AtomicBool::new(false);
/// Sol Alt'in haberi verilecek is parcacigi; 0 = yok. Haber: `ALT`, wParam 1 = basildi.
pub static ALT_TO: AtomicU32 = AtomicU32::new(0);
pub const ALT: u32 = WM_APP + 1;

/// Bir tus olayina ne yapilir?
#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Pass,
    /// Windows gormesin
    Eat,
    Tell(Press),
    /// Win baska bir tusla kullaniliyor: once sakladigimiz Win'i Windows'a ver, sonra bu tusu birak gecsin
    Wake(u16),
}

/// Win tusunun hali. Win basilinca Windows'a hic soylenmez: yalnizca tek basina birakilirsa bizim
/// menumuz acilir, arkasindan baska tus gelirse o anda Windows'a verilir. Araya bos tus sokmak
/// yetmiyor, Windows kendi menusunu bazen yine aciyor.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Win {
    /// Basili ve Windows'tan saklanan Win tusu; 0 = yok
    hidden: u16,
    /// Basiliyken bizim bir kisayolumuzda kullanildi
    used: bool,
    /// Windows'un bildigi basili Win
    open: bool,
    /// Yuttugumuz harf; birakilisi da yutulur
    ate: u16,
}

fn step(w: &mut Win, key: VIRTUAL_KEY, up: bool, other: bool, off: bool) -> Do {
    if matches!(key, VK_LWIN | VK_RWIN) {
        if up {
            w.open = false;
            return match std::mem::take(&mut w.hidden) {
                0 => Do::Pass,
                _ if std::mem::take(&mut w.used) => Do::Eat,
                _ => Do::Tell(Press::Start),
            };
        }
        // Basili tutunca olay tekrar gelir.
        if w.hidden != 0 {
            return Do::Eat;
        }
        if w.open || other || off {
            w.open = true;
            return Do::Pass;
        }
        (w.hidden, w.used) = (key.0, false);
        return Do::Eat;
    }
    if up {
        return if w.ate == key.0 && std::mem::take(&mut w.ate) != 0 { Do::Eat } else { Do::Pass };
    }
    let p = match key {
        _ if off => None,
        VK_VOLUME_UP => Some(Press::Louder),
        VK_VOLUME_DOWN => Some(Press::Softer),
        VK_VOLUME_MUTE => Some(Press::Mute),
        VK_A if w.hidden != 0 => Some(Press::Quick),
        VK_S | VK_Q if w.hidden != 0 => Some(Press::Search),
        VK_V if w.hidden != 0 => Some(Press::Clips),
        _ => None,
    };
    let Some(p) = p else {
        return match std::mem::take(&mut w.hidden) {
            0 => Do::Pass,
            win => {
                w.open = true;
                Do::Wake(win)
            }
        };
    };
    w.used = true;
    // Basili tutulan harf paneli acip acip kapatmasin; ses tusu ise tekrarlanabilir.
    if w.ate == key.0 && !matches!(p, Press::Louder | Press::Softer) {
        return Do::Eat;
    }
    w.ate = key.0;
    Do::Tell(p)
}

thread_local! {
    static STATE: Cell<(Win, u32, Option<(Target, u32)>)> = const { Cell::new((Win { hidden: 0, used: false, open: false, ate: 0 }, 0, None)) };
}

/// Win basili tutulurken Windows olayi yineler; bundan uzun sessizlikte birakildigi haberi kacmistir.
const LOST_MS: u32 = 1500;

fn held(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

/// Sakladigimiz Win'i Windows'a verir. Kancanin icinden yollanan tus, o an islenen tustan once sayilir.
fn wake(win: u16) {
    let k = KEYBDINPUT { wVk: VIRTUAL_KEY(win), dwFlags: KEYEVENTF_EXTENDEDKEY, dwExtraInfo: OURS, ..Default::default() };
    let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: k } };
    unsafe { SendInput(&[i], size_of::<INPUT>() as i32) };
}

unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        // Klavye ve fare yazilimlari tuslari kendileri yollar; onlar da kullanicinin basisidir.
        if k.dwExtraInfo != OURS && k.vkCode != 0xE8 {
            let (key, up) = (VIRTUAL_KEY(k.vkCode as u16), k.flags.0 & LLKHF_UP.0 != 0);
            let to = ALT_TO.load(Relaxed);
            if key == VK_LMENU && to != 0 {
                let _ = PostThreadMessageW(to, ALT, WPARAM(!up as usize), LPARAM(0));
            }
            let off = OFF.load(Relaxed) || !OURS_ON.load(Relaxed);
            let other = held(VK_CONTROL) || held(VK_SHIFT) || held(VK_MENU);
            let (mut s, last, ui) = STATE.get();
            // Win'in birakildigi haberi kacmis olabilir (kilit ekrani, yonetici penceresi).
            if s.hidden != 0 && k.time.wrapping_sub(last) > LOST_MS {
                s.hidden = 0;
            }
            if s.open && !held(VK_LWIN) && !held(VK_RWIN) {
                s.open = false;
            }
            let r = step(&mut s, key, up, other, off);
            STATE.set((s, k.time, ui));
            match r {
                Do::Pass => {}
                Do::Eat => return LRESULT(1),
                Do::Wake(win) => wake(win),
                Do::Tell(p) => {
                    if let Some((t, m)) = ui {
                        t.post_with(m, ALL.iter().position(|a| *a == p).unwrap_or(0));
                    }
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}

/// Birakilinca kanca kalkar.
pub struct Keys {
    thread: u32,
}

impl Drop for Keys {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

/// `msg` iletisinin `wParam`i `ALL` icindeki siradir.
pub fn start(ui: Target, msg: u32) -> Option<Keys> {
    let (tx, rx) = std::sync::mpsc::channel();
    let run = move || unsafe {
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, WM_USER, WM_USER, PM_NOREMOVE);
        STATE.set((Win::default(), 0, Some((ui, msg))));
        let Ok(h) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(None).ok().map(Into::into), 0) else { return };
        let _ = tx.send(GetCurrentThreadId());
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
        let _ = UnhookWindowsHookEx(h);
    };
    std::thread::Builder::new().name("tuslar".into()).stack_size(256 << 10).spawn(run).ok()?;
    rx.recv().ok().map(|thread| Keys { thread })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_tek_basina_ve_harfle() {
        let mut w = Win::default();
        let mut go = |k, up, other, off| step(&mut w, k, up, other, off);
        let (win, a) = (VK_LWIN, Press::Quick);
        // Tek basina: Windows hic gormez, baslat menusu bizim. Arka arkaya da ayni.
        for _ in 0..3 {
            assert_eq!((go(win, false, false, false), go(win, false, false, false), go(win, true, false, false)), (Do::Eat, Do::Eat, Do::Tell(Press::Start)));
        }
        // Win+A bizim, basili tutunca bir kez; Win birakilinca hicbir sey acilmaz.
        go(win, false, false, false);
        assert_eq!((go(VK_A, false, false, false), go(VK_A, false, false, false), go(VK_A, true, false, false)), (Do::Tell(a), Do::Eat, Do::Eat));
        assert_eq!(go(win, true, false, false), Do::Eat);
        // Win+D: Win o anda Windows'a verilir, birakilisi da ona gider.
        go(win, false, false, false);
        assert_eq!((go(VK_D, false, false, false), go(VK_D, true, false, false), go(win, false, false, false)), (Do::Wake(win.0), Do::Pass, Do::Pass));
        assert_eq!((go(win, true, false, false), go(VK_A, false, false, false)), (Do::Pass, Do::Pass));
        // Win+Shift+S Windows'undur.
        go(win, false, false, false);
        assert_eq!((go(VK_LSHIFT, false, false, false), go(VK_S, false, true, false)), (Do::Wake(win.0), Do::Pass));
    }

    #[test]
    fn oyunda_karisilmaz_ve_ses_tekrarlanir() {
        let mut w = Win::default();
        assert_eq!(step(&mut w, VK_VOLUME_UP, false, false, true), Do::Pass);
        step(&mut w, VK_LWIN, false, false, true);
        assert_eq!(step(&mut w, VK_LWIN, true, false, true), Do::Pass);
        for _ in 0..3 {
            assert_eq!(step(&mut w, VK_VOLUME_UP, false, false, false), Do::Tell(Press::Louder));
        }
        assert_eq!(step(&mut w, VK_VOLUME_UP, true, false, false), Do::Eat);
    }
}
