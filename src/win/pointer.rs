//! Buğu'nun fare oklarini Windows'a verir. Kayit defterine dokunulmaz: Buğu kapaninca ya da coken
//! programin ardindan bekci islem Windows'un kendi oklarini geri yukler.

use super::util::data_dir;
use crate::pointer::{self, Paint2, Role};
use std::path::PathBuf;
use windows::core::HSTRING;
use windows::Win32::UI::WindowsAndMessaging::*;

fn marker() -> PathBuf {
    data_dir().join("imlec.durum")
}

/// `size`: piksel. Verilemeyen ok Windows'unki gibi kalir.
pub fn apply(k: &Paint2, size: u32) {
    let dir = data_dir().join("imlec");
    let _ = std::fs::create_dir_all(&dir);
    // Once isaret: yarida kalirsak bekci duzeltsin.
    let _ = std::fs::write(marker(), "1");
    for (r, id) in Role::ALL {
        let f = dir.join(format!("{id}.{}", if r.moving() { "ani" } else { "cur" }));
        let Some(b) = pointer::file(r, k, size) else { continue };
        if std::fs::write(&f, b).is_err() {
            continue;
        }
        unsafe {
            if let Ok(h) = LoadImageW(None, &HSTRING::from(f.as_os_str()), IMAGE_CURSOR, size as i32, size as i32, LR_LOADFROMFILE) {
                // Bundan sonra ok Windows'undur, silinmez.
                let _ = SetSystemCursor(HCURSOR(h.0), SYSTEM_CURSOR_ID(id));
            }
        }
    }
}

/// Windows'un kendi oklarini geri yukler; biz degistirmediysek bir sey yapmaz.
pub fn restore() {
    if marker().exists() {
        unsafe {
            let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        }
        let _ = std::fs::remove_file(marker());
    }
}
