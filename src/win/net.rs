//! Kisa internet istekleri (hava durumu, sarki sozu). Her istek kendi is parcaciginda yapilir ve biter;
//! arada bekleyen hicbir sey kalmaz.

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

/// Yalnizca deneme derlemelerinde dolu olur (yerel deneme sunucusu).
const TEST: Option<&str> = option_env!("BUGU_HAVA");
const LIMIT: usize = 1 << 20;

#[derive(Debug, PartialEq)]
pub enum Fail {
    /// Sunucu cevap verdi ama boyle bir sey yok.
    Missing,
    /// Baglanti kurulamadi ya da sunucu hata verdi.
    Net,
}

struct Handle(*mut core::ffi::c_void);

impl Handle {
    fn new(h: *mut core::ffi::c_void) -> Option<Self> {
        (!h.is_null()).then_some(Self(h))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// `agent`: karsi tarafa soylenen ad. Kullaniciya ait hicbir bilgi gonderilmez.
pub fn get(agent: &str, host: &str, path: &str) -> Result<String, Fail> {
    match ask(agent, host, path) {
        Some((200, s)) => Ok(s),
        Some((404, _)) => Err(Fail::Missing),
        _ => Err(Fail::Net),
    }
}

fn ask(agent: &str, host: &str, path: &str) -> Option<(u32, String)> {
    let (host, port, flags) = match TEST.and_then(|t| t.split_once(':')) {
        Some((h, p)) => (h, p.parse().ok()?, WINHTTP_OPEN_REQUEST_FLAGS(0)),
        None => (host, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_FLAG_SECURE),
    };
    unsafe {
        let none = PCWSTR::null();
        let agent = HSTRING::from(agent);
        let s = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, none, none, 0))
            .or_else(|| Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, none, none, 0)))?;
        WinHttpSetTimeouts(s.0, 6000, 6000, 6000, 10_000).ok()?;
        let c = Handle::new(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, windows::core::w!("GET"), &HSTRING::from(path), none, none, std::ptr::null(), flags))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(r.0, what, none, Some(&mut code as *mut _ as *mut _), &mut n, std::ptr::null_mut()).ok()?;
        if code != 200 {
            return Some((code, String::new()));
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).ok()?;
            if n == 0 {
                return Some((code, String::from_utf8(out).ok()?));
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > LIMIT {
                return None;
            }
        }
    }
}
