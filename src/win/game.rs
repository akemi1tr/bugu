//! Oyun modu. Oyunun kendisine asla dokunulmaz (hile korumalari bundan hoslanmaz);
//! yalnizca Windows'un guc ayari yukseltilir ve Bugu kendini geri ceker.
//!
//! Onceki guc ayari dosyaya yazilir; program cokse de bekci islemi onu geri koyar.

use super::util::*;
use std::path::PathBuf;
use windows::core::{s, w, GUID};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::Threading::*;

/// Ayarlar > Guc: "En iyi performans"
const BEST: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);
/// Klasik guc plani: "Yuksek performans" ve "Nihai performans"
const HIGH: GUID = GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
const ULTIMATE: GUID = GUID::from_u128(0xe9a42b02_d5df_448d_aa00_03f14749eb61);

/// Tam ekran olsa da oyun olmayanlar.
const NOT_GAMES: &[&str] = &[
    "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "brave.exe", "vivaldi.exe", "arc.exe", "zen.exe",
    "librewolf.exe", "yandex.exe", "browser.exe", "vlc.exe", "mpv.exe", "mpvnet.exe", "mpc-hc.exe", "mpc-hc64.exe", "mpc-be.exe",
    "mpc-be64.exe", "potplayer.exe", "potplayer64.exe", "potplayermini.exe", "potplayermini64.exe", "wmplayer.exe", "kmplayer64.exe",
    "microsoft.media.player.exe", "video.ui.exe", "applicationframehost.exe", "wwahost.exe", "photos.exe", "powerpnt.exe",
    "spotify.exe", "obs64.exe", "mstsc.exe", "vmware.exe", "virtualboxvm.exe", "explorer.exe", "snippingtool.exe",
    "screenclippinghost.exe", "code.exe", "acrobat.exe", "zoom.exe", "ms-teams.exe", "discord.exe",
];

pub fn is_game(exe: &str) -> bool {
    !NOT_GAMES.contains(&exe)
}

type Get = unsafe extern "system" fn(*mut GUID) -> u32;
type Set = unsafe extern "system" fn(GUID) -> u32;

/// Windows 10/11'deki guc kaydiricisi. Belgelenmemis; yoksa klasik guc plani kullanilir.
fn slider() -> Option<(Get, Set)> {
    unsafe {
        let m = LoadLibraryW(w!("powrprof.dll")).ok()?;
        let get = GetProcAddress(m, s!("PowerGetActualOverlayScheme"))?;
        let set = GetProcAddress(m, s!("PowerSetActiveOverlayScheme"))?;
        Some((std::mem::transmute(get), std::mem::transmute(set)))
    }
}

fn overlay(get: Get) -> Option<GUID> {
    let mut g = GUID::zeroed();
    (unsafe { get(&mut g) } == 0).then_some(g)
}

fn plan() -> Option<GUID> {
    unsafe {
        let mut p = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut p) != ERROR_SUCCESS || p.is_null() {
            return None;
        }
        let g = *p;
        let _ = LocalFree(Some(HLOCAL(p as _)));
        Some(g)
    }
}

fn marker() -> PathBuf {
    data_dir().join("oyun_modu.durum")
}

fn note(kind: &str, g: GUID) {
    let _ = std::fs::write(marker(), format!("{kind} {:032x}", g.to_u128()));
}

fn parse(s: &str) -> Option<(bool, GUID)> {
    let (k, g) = s.trim().split_once(' ')?;
    Some((k == "mod", GUID::from_u128(u128::from_str_radix(g, 16).ok()?)))
}

pub fn start() {
    if marker().exists() {
        return;
    }
    if let Some((get, set)) = slider() {
        if let Some(was) = overlay(get) {
            if was == BEST {
                return;
            }
            // Once eskisini yaz, sonra degistir: arada elektrik gitse de geri donulur.
            note("mod", was);
            if unsafe { set(BEST) } == 0 && overlay(get) == Some(BEST) {
                return;
            }
            unsafe { set(was) };
            let _ = std::fs::remove_file(marker());
        }
    }
    let Some(was) = plan().filter(|p| *p != HIGH && *p != ULTIMATE) else { return };
    note("plan", was);
    if unsafe { PowerSetActiveScheme(None, Some(&HIGH)) } != ERROR_SUCCESS {
        let _ = std::fs::remove_file(marker());
    }
}

/// Onceki guc ayarini geri koyar. Degistirilmediyse hicbir sey yapmaz.
pub fn restore() {
    let Ok(s) = std::fs::read_to_string(marker()) else { return };
    if let Some((is_slider, was)) = parse(&s) {
        if !is_slider {
            unsafe {
                let _ = PowerSetActiveScheme(None, Some(&was));
            }
        } else if let Some((_, set)) = slider() {
            unsafe { set(was) };
        }
    }
    let _ = std::fs::remove_file(marker());
}

/// Ekran kararmasin, bilgisayar uyumasin.
pub fn awake(on: bool) {
    let f = if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS };
    unsafe { SetThreadExecutionState(f) };
}

/// Oyun ekrandayken Bugu'nun onceligi duser ve kullanmadigi bellek Windows'a geri verilir.
pub fn step_back(on: bool) {
    unsafe {
        let me = GetCurrentProcess();
        let _ = SetPriorityClass(me, if on { BELOW_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS });
        if on {
            let _ = K32EmptyWorkingSet(me);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durum_dosyasi_geri_okunur() {
        for (k, slider) in [("mod", true), ("plan", false)] {
            let s = format!("{k} {:032x}\r\n", HIGH.to_u128());
            assert_eq!(parse(&s), Some((slider, HIGH)));
        }
        assert_eq!(parse("mod 00000000000000000000000000000000"), Some((true, GUID::zeroed())));
        assert_eq!(parse(""), None);
        assert_eq!(parse("mod bozuk"), None);
    }

    #[test]
    fn oyun_olmayanlar() {
        assert!(is_game("oyunum.exe"));
        assert!(!is_game("chrome.exe"));
        assert!(NOT_GAMES.iter().all(|n| *n == n.to_lowercase()));
    }
}
