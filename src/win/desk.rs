//! Masaustundeki simgeleri gosterme/gizleme. Windows'un kendi "Masaustu simgelerini goster"
//! secenegini kullanir: hicbir dosya silinmez, tasinmaz.

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Sag tik > Gorunum > Masaustu simgelerini goster menusunun komut numarasi.
const TOGGLE: usize = 0x7402;

/// Simgeleri tutan pencere. Duvar kagidi turune gore iki ayri yerde durabilir.
fn view() -> Option<HWND> {
    unsafe {
        let inside = |p: HWND| FindWindowExW(Some(p), None, w!("SHELLDLL_DefView"), None).ok();
        if let Some(v) = FindWindowW(w!("Progman"), None).ok().and_then(inside) {
            return Some(v);
        }
        let mut last = None;
        while let Ok(p) = FindWindowExW(None, last, w!("WorkerW"), None) {
            if let Some(v) = inside(p) {
                return Some(v);
            }
            last = Some(p);
        }
        None
    }
}

/// Masaustunun kendi penceresi mi?
pub fn is(h: HWND) -> bool {
    let mut b = [0u16; 16];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    matches!(String::from_utf16_lossy(&b[..n]).as_str(), "Progman" | "WorkerW")
}

/// "Masaustunu goster" acik mi: masaustu, en altta durmasi gereken `h` penceresinin onune mi gecti?
pub fn above(h: HWND) -> bool {
    let Some(d) = view().map(|v| unsafe { GetAncestor(v, GA_ROOT) }) else { return false };
    let mut at = h;
    for _ in 0..4000 {
        match unsafe { GetWindow(at, GW_HWNDPREV) } {
            Ok(p) if p == d => return true,
            Ok(p) => at = p,
            Err(_) => return false,
        }
    }
    false
}

pub fn shown() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
            w!("HideIcons"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as *mut _),
            Some(&mut n),
        );
    }
    v == 0
}

/// Istek iletildiyse true.
pub fn toggle() -> bool {
    view().is_some_and(|v| unsafe { PostMessageW(Some(v), WM_COMMAND, WPARAM(TOGGLE), LPARAM(0)).is_ok() })
}
