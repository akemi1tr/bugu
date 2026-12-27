//! Mikrofonu ve kamerayi kim kullaniyor? Windows bunu kendi gizlilik kayitlarinda tutar;
//! kayit degisince haber gelir, o ana kadar bu is parcacigi uyur.

use super::image::display_name;
use super::util::*;
use crate::state::Use;
use std::sync::{Arc, Mutex};
use windows::core::{w, HSTRING, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::ProcessStatus::EnumProcesses;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount64};
use windows::Win32::System::Threading::*;

const STORE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\";
/// Cokerek kapanan bir program kaydini kapatamaz; kullanan varken arada bir hala acik mi diye bakilir.
const RECHECK: u32 = 20_000;

/// Birakilinca is parcacigi biter.
pub struct Watch {
    stop: isize,
    pub out: Arc<Mutex<Vec<Use>>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(HANDLE(self.stop as *mut _));
        }
    }
}

struct Key(HKEY);

impl Key {
    fn open(path: &str) -> Option<Self> {
        let mut k = HKEY::default();
        let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, KEY_READ | KEY_NOTIFY, &mut k) };
        (r.0 == 0).then_some(Self(k))
    }
    fn children(&self) -> Vec<String> {
        let mut v = Vec::new();
        let mut b = [0u16; 512];
        loop {
            let mut n = b.len() as u32;
            let r = unsafe { RegEnumKeyExW(self.0, v.len() as u32, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) };
            if r.0 != 0 {
                return v;
            }
            v.push(String::from_utf16_lossy(&b[..n as usize]));
        }
    }
    fn time(&self, child: &str, name: &str) -> Option<u64> {
        let (mut v, mut n) = (0u64, 8u32);
        let r = unsafe {
            RegGetValueW(self.0, &HSTRING::from(child), &HSTRING::from(name), RRF_RT_REG_QWORD, None, Some(&mut v as *mut _ as *mut _), Some(&mut n))
        };
        (r.0 == 0).then_some(v)
    }
    /// Suan kullanan kayitlar: baslama zamani var, bitis zamani yok.
    fn live(&self, boot: u64) -> Vec<String> {
        let mut v = self.children();
        v.retain(|c| self.time(c, "LastUsedTimeStop") == Some(0) && self.time(c, "LastUsedTimeStart").is_some_and(|t| t > boot));
        v
    }
    fn watch(&self, event: HANDLE) -> bool {
        unsafe { RegNotifyChangeKeyValue(self.0, true, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, Some(event), true).0 == 0 }
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// Bilgisayarin acildigi an. Ondan eski "hala kullaniyor" kayitlari ani kapanmadan kalmadir.
fn boot() -> u64 {
    unsafe {
        let t = GetSystemTimeAsFileTime();
        let now = (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        now.saturating_sub(GetTickCount64() * 10_000)
    }
}

fn running() -> Vec<String> {
    let mut v = vec![0u32; 4096];
    let mut n = 0;
    unsafe {
        if EnumProcesses(v.as_mut_ptr(), (v.len() * 4) as u32, &mut n).is_err() {
            return Vec::new();
        }
    }
    v[..n as usize / 4].iter().filter(|p| **p > 4).filter_map(|p| process_path(*p)).map(|p| p.to_lowercase()).collect()
}

/// "Microsoft.WindowsCamera_8wekyb3d8bbwe" -> "Kamera", bulunamazsa "WindowsCamera"
fn package_name(family: &str) -> String {
    display_name(&super::apps::store_target(&format!("{family}!App"))).unwrap_or_else(|| short_name(family))
}

fn short_name(family: &str) -> String {
    let s = family.rsplit_once('_').map_or(family, |s| s.0);
    s.rsplit('.').next().unwrap_or(s).to_string()
}

fn scan(keys: &[Option<Key>; 2], known: &[Use]) -> Vec<Use> {
    let boot = boot();
    let mut v: Vec<Use> = Vec::new();
    let mut alive: Option<Vec<String>> = None;
    for (n, k) in keys.iter().enumerate() {
        let Some(k) = k else { continue };
        let mut found: Vec<(String, bool)> = k.live(boot).into_iter().map(|c| (c, true)).collect();
        if let Some(d) = open_sub(k) {
            // Klasik programlar: yolu kayit adinda "#" ile yazilir.
            found.extend(d.live(boot).into_iter().map(|c| (c.replace('#', "\\"), false)));
        }
        for (id, store) in found {
            if id == "NonPackaged" {
                continue;
            }
            let key = id.to_lowercase();
            if !store {
                let a = alive.get_or_insert_with(running);
                if !a.contains(&key) || file_name(&key) == "svchost.exe" {
                    continue;
                }
            }
            let i = match v.iter().position(|u| u.key == key) {
                Some(i) => i,
                None => {
                    let old = known.iter().find(|u| u.key == key).map(|u| u.name.clone());
                    let name = old.unwrap_or_else(|| if store { package_name(&id) } else { pretty_name(&id) });
                    v.push(Use { key, name, mic: false, cam: false });
                    v.len() - 1
                }
            };
            if n == 0 { v[i].mic = true } else { v[i].cam = true }
        }
    }
    v
}

fn open_sub(k: &Key) -> Option<Key> {
    let mut h = HKEY::default();
    let r = unsafe { RegOpenKeyExW(k.0, w!("NonPackaged"), None, KEY_READ, &mut h) };
    (r.0 == 0).then_some(Key(h))
}

pub fn start(ui: Target, msg: u32) -> Option<Watch> {
    let out = Arc::new(Mutex::new(Vec::new()));
    let stop = unsafe { CreateEventW(None, true, false, None).ok()? }.0 as isize;
    let list = out.clone();
    let run = move || unsafe {
        let stop = HANDLE(stop as *mut _);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let keys = ["microphone", "webcam"].map(|n| Key::open(&format!("{STORE}{n}")));
        let ev: Vec<HANDLE> = (0..2).filter_map(|_| CreateEventW(None, false, false, None).ok()).collect();
        if ev.len() == 2 {
            let mut wait = vec![stop];
            for (k, e) in keys.iter().zip(&ev) {
                if k.as_ref().is_some_and(|k| k.watch(*e)) {
                    wait.push(*e);
                }
            }
            let mut last: Option<Vec<Use>> = None;
            loop {
                let now = scan(&keys, last.as_deref().unwrap_or_default());
                let busy = !now.is_empty();
                if last.as_ref() != Some(&now) {
                    *list.lock().unwrap() = now.clone();
                    last = Some(now);
                    ui.post(msg);
                }
                let r = WaitForMultipleObjects(&wait, false, if busy { RECHECK } else { INFINITE });
                if r == WAIT_OBJECT_0 || r == WAIT_FAILED {
                    break;
                }
                if r != WAIT_TIMEOUT {
                    // Ayni anda birkac deger yazilir; hepsi bitsin.
                    if WaitForSingleObject(stop, 120) == WAIT_OBJECT_0 {
                        break;
                    }
                    let e = wait[(r.0 - WAIT_OBJECT_0.0) as usize];
                    if let Some(k) = ev.iter().position(|x| *x == e).and_then(|i| keys[i].as_ref()) {
                        k.watch(e);
                    }
                }
            }
        }
        drop(keys);
        for e in ev {
            let _ = CloseHandle(e);
        }
        let _ = CloseHandle(stop);
    };
    match std::thread::Builder::new().name("gizlilik".into()).stack_size(512 << 10).spawn(run) {
        Ok(_) => Some(Watch { stop, out }),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paket_adi_kisalir() {
        assert_eq!(short_name("Microsoft.WindowsCamera_8wekyb3d8bbwe"), "WindowsCamera");
        assert_eq!(short_name("Zoom"), "Zoom");
    }
}
