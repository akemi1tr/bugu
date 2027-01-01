use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Wdk::System::Threading::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::{TOKEN_DUPLICATE, TOKEN_QUERY};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Is parcaciklari arasinda tasinabilen pencere tutamaci.
#[derive(Clone, Copy)]
pub struct Target(pub isize);

impl Target {
    pub fn new(h: HWND) -> Self {
        Self(h.0 as isize)
    }
    pub fn hwnd(self) -> HWND {
        HWND(self.0 as *mut _)
    }
    pub fn post(self, msg: u32) {
        self.post_with(msg, 0);
    }
    pub fn post_with(self, msg: u32, w: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.hwnd()), msg, WPARAM(w), LPARAM(0));
        }
    }
}

/// COM'un ayirdigi yaziyi okuyup serbest birakir.
pub fn take(p: PWSTR) -> String {
    unsafe {
        if p.is_null() {
            return String::new();
        }
        let s = p.to_hstring().to_string_lossy();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

pub fn from_buf(b: &[u16]) -> String {
    let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    String::from_utf16_lossy(&b[..n])
}

/// Artik dokunulmayan sayfalari RAM'den birakir; gereken geri gelir.
pub fn slim() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}

/// %APPDATA%\Bugu
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let d = base.join("Bugu");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Ortam degiskenlerini Windows'taki guncel hallerine getirir. Acilan programlar bizimkileri
/// alir; yenilenmezse Bugu acildiktan sonra silinen ya da degisen degerler onlara eski haliyle gider.
pub fn fresh_env() {
    let Some(new) = user_env() else { return };
    // Once yazilir, sonra silinir: baska is parcaciklari APPDATA gibi degerleri hep bulur.
    for (k, v) in &new {
        if std::env::var_os(k).as_ref() != Some(v) {
            std::env::set_var(k, v);
        }
    }
    for (k, _) in std::env::vars_os() {
        // "=C:" gibi gizli olanlar Windows'undur.
        if !k.to_string_lossy().starts_with('=') && !new.iter().any(|(n, _)| n.eq_ignore_ascii_case(&k)) {
            std::env::remove_var(&k);
        }
    }
}

/// Bu kullanicinin yeni acilan bir programa verilecek degiskenleri.
fn user_env() -> Option<Vec<(OsString, OsString)>> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &mut token).ok()?;
        let mut block = std::ptr::null_mut();
        let ok = CreateEnvironmentBlock(&mut block, Some(token), false);
        let _ = CloseHandle(token);
        ok.ok()?;
        let mut v = Vec::new();
        let mut p = block as *const u16;
        // Her satir sifirla biter; bos satir sondur.
        while *p != 0 {
            let n = (0..).take_while(|i| *p.add(*i) != 0).count();
            let line = std::slice::from_raw_parts(p, n);
            if let Some(i) = line.iter().position(|c| *c == b'=' as u16).filter(|i| *i > 0) {
                v.push((OsString::from_wide(&line[..i]), OsString::from_wide(&line[i + 1..])));
            }
            p = p.add(n + 1);
        }
        let _ = DestroyEnvironmentBlock(block);
        (!v.is_empty()).then_some(v)
    }
}

/// Windows'un dili; bizde olmayan dillerde Turkce.
pub fn language() -> usize {
    const AZERI: u16 = 0x2c;
    let l = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    if l & 0x3ff == AZERI { crate::lang::AZ } else { 0 }
}

/// Ayar dosyasindaki dil; dosya yoksa Windows'unki.
pub fn chosen() -> usize {
    std::fs::read_to_string(data_dir().join("ayarlar.ini")).map_or_else(|_| language(), |s| crate::config::Config::parse(&s).lang)
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_lowercase()
}

pub struct Process(pub HANDLE);

impl Process {
    pub fn open(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<Self> {
        unsafe { OpenProcess(access, false, pid).ok().map(Self) }
    }
    pub fn path(&self) -> Option<String> {
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(self.0, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut n).ok()?;
        }
        Some(String::from_utf16_lossy(&buf[..n as usize]))
    }
    /// Bu programi baslatan programin numarasi. O program kapanmissa numara baskasina gecmis
    /// olabilir; `born` ile karsilastirilir.
    pub fn parent(&self) -> Option<u32> {
        // PROCESS_BASIC_INFORMATION: alti isaretci boyunda alan, sonuncusu ebeveyn.
        let mut b = [0usize; 6];
        let r = unsafe { NtQueryInformationProcess(self.0, ProcessBasicInformation, b.as_mut_ptr() as *mut _, 48, std::ptr::null_mut()) };
        (r.is_ok() && b[5] != 0).then_some(b[5] as u32)
    }
    /// Baslama ani.
    pub fn born(&self) -> Option<u64> {
        let mut t = [FILETIME::default(); 4];
        let [a, b, c, d] = &mut t;
        unsafe { GetProcessTimes(self.0, a, b, c, d).ok()? };
        Some((t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64)
    }
    pub fn command(&self) -> Option<String> {
        unsafe {
            let mut n = 0u32;
            let _ = NtQueryInformationProcess(self.0, ProcessCommandLineInformation, std::ptr::null_mut(), 0, &mut n);
            if n == 0 || n > 1 << 17 {
                return None;
            }
            let mut buf = vec![0u64; n as usize / 8 + 1];
            let p = buf.as_mut_ptr();
            NtQueryInformationProcess(self.0, ProcessCommandLineInformation, p as *mut _, n, &mut n).ok().ok()?;
            let s = &*(p as *const UNICODE_STRING);
            if s.Buffer.is_null() {
                return None;
            }
            Some(String::from_utf16_lossy(std::slice::from_raw_parts(s.Buffer.0, s.Length as usize / 2)))
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn process_path(pid: u32) -> Option<String> {
    Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION)?.path()
}

/// Exe'nin "Google Chrome" gibi okunur adi.
pub fn file_description(path: &str) -> Option<String> {
    unsafe {
        let p = HSTRING::from(path);
        let n = GetFileVersionInfoSizeW(&p, None);
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        GetFileVersionInfoW(&p, None, n, buf.as_mut_ptr() as *mut _).ok()?;
        let get = |key: &str| -> Option<String> {
            let mut ptr = std::ptr::null_mut();
            let mut len = 0u32;
            if !VerQueryValueW(buf.as_ptr() as *const _, &HSTRING::from(key), &mut ptr, &mut len).as_bool() || len == 0 {
                return None;
            }
            Some(from_buf(std::slice::from_raw_parts(ptr as *const u16, len as usize)))
        };
        let mut ptr = std::ptr::null_mut();
        let mut len = 0u32;
        let q = HSTRING::from("\\VarFileInfo\\Translation");
        let mut langs = vec![0x0409_04b0u32, 0x0409_04e4, 0x0000_04b0];
        if VerQueryValueW(buf.as_ptr() as *const _, &q, &mut ptr, &mut len).as_bool() && len >= 4 {
            let t = std::slice::from_raw_parts(ptr as *const u16, 2);
            langs.insert(0, (t[0] as u32) << 16 | t[1] as u32);
        }
        langs
            .into_iter()
            .find_map(|l| get(&format!("\\StringFileInfo\\{l:08x}\\FileDescription")))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
}

/// Aciklama yoksa dosya adindan okunur bir ad uretir.
pub fn pretty_name(path: &str) -> String {
    file_description(path).unwrap_or_else(|| {
        let f = path.rsplit(['\\', '/']).next().unwrap_or(path);
        let stem = f.strip_suffix(".exe").or(f.strip_suffix(".EXE")).unwrap_or(f);
        let mut c = stem.chars();
        c.next().map(|a| a.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    })
}

/// Yazi tipi dosyasini bellege esler: yalnizca dokunulan sayfalar RAM'e gelir.
pub fn map_file(path: &str) -> Option<&'static [u8]> {
    use windows::Win32::System::Memory::*;
    unsafe {
        let f = CreateFileW(
            &HSTRING::from(path),
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()?;
        let mut size = 0i64;
        let ok = GetFileSizeEx(f, &mut size).is_ok() && size > 0;
        let map = if ok { CreateFileMappingW(f, None, PAGE_READONLY, 0, 0, PCWSTR::null()).ok() } else { None };
        let _ = CloseHandle(f);
        let map = map?;
        let view = MapViewOfFile(map, FILE_MAP_READ, 0, 0, 0);
        let _ = CloseHandle(map);
        // Esleme program kapanana kadar durur.
        (!view.Value.is_null()).then(|| std::slice::from_raw_parts(view.Value as *const u8, size as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eski_degiskenler_acilan_programa_gitmez() {
        let path = user_env().unwrap().into_iter().find(|(k, _)| k.eq_ignore_ascii_case("PATH")).unwrap().1;
        std::env::set_var("BUGU_ESKI_DENEME", "http://127.0.0.1:1");
        std::env::set_var("PATH", "eski");
        fresh_env();
        assert_eq!(std::env::var_os("BUGU_ESKI_DENEME"), None);
        assert_eq!(std::env::var_os("PATH"), Some(path));
        assert!(std::env::var_os("APPDATA").is_some());
    }
}
