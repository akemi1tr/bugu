//! Kisa internet istekleri (hava durumu, sarki sozu). Her istek kendi is parcaciginda yapilir ve biter;
//! arada bekleyen hicbir sey kalmaz.

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

/// Yalnizca deneme derlemelerinde dolu olur (yerel deneme sunucusu).
const TEST: Option<&str> = option_env!("BUGU_HAVA");
/// Kelime zamanli soz aramasi yuzlerce KB tutar.
const LIMIT: usize = 4 << 20;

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

/// Istek yollar; hata kodlarinda da cevabin yazisini doner. Anahtar yalnizca verilen makineye gider:
/// sunucu baska yere yonlendirirse takip edilmez.
pub fn post(host: &str, port: u16, safe: bool, path: &str, head: &str, body: &[u8]) -> Option<(u32, String)> {
    let r = ask("desktop-widget", (host, port, safe), path, Some((head, body)), LIMIT)?;
    Some((r.0, String::from_utf8_lossy(&r.1).into_owned()))
}

/// Resim gibi ikili dosya indirir.
pub fn fetch(host: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    ask("desktop-widget", (host, INTERNET_DEFAULT_HTTPS_PORT, true), path, None, limit).filter(|r| r.0 == 200).map(|r| r.1)
}

/// `agent`: karsi tarafa soylenen ad. Kullaniciya ait hicbir bilgi gonderilmez.
pub fn get(agent: &str, host: &str, path: &str) -> Result<String, Fail> {
    match ask(agent, (host, INTERNET_DEFAULT_HTTPS_PORT, true), path, None, LIMIT) {
        Some((200, s)) => String::from_utf8(s).map_err(|_| Fail::Net),
        Some((404, _)) => Err(Fail::Missing),
        _ => Err(Fail::Net),
    }
}

fn ask(agent: &str, (host, port, safe): (&str, u16, bool), path: &str, send: Option<(&str, &[u8])>, limit: usize) -> Option<(u32, Vec<u8>)> {
    let (host, port, safe) = match TEST.and_then(|t| t.split_once(':')) {
        Some((h, p)) => (h, p.parse().ok()?, false),
        None => (host, port, safe),
    };
    let flags = if safe { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
    unsafe {
        let none = PCWSTR::null();
        let agent = HSTRING::from(agent);
        let s = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, none, none, 0))
            .or_else(|| Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, none, none, 0)))?;
        // Yapay zekanin cevabi uzun surebilir.
        WinHttpSetTimeouts(s.0, 6000, 6000, if send.is_some() { 60_000 } else { 6000 }, if send.is_some() { 120_000 } else { 10_000 }).ok()?;
        let c = Handle::new(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, if send.is_some() { windows::core::w!("POST") } else { windows::core::w!("GET") }, &HSTRING::from(path), none, none, std::ptr::null(), flags))?;
        match send {
            Some((head, body)) => {
                let no = WINHTTP_DISABLE_REDIRECTS.to_le_bytes();
                WinHttpSetOption(Some(r.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&no)).ok()?;
                let head: Vec<u16> = head.encode_utf16().collect();
                WinHttpSendRequest(r.0, Some(&head), Some(body.as_ptr() as *const _), body.len() as u32, body.len() as u32, 0).ok()?;
            }
            None => WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?,
        }
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(r.0, what, none, Some(&mut code as *mut _ as *mut _), &mut n, std::ptr::null_mut()).ok()?;
        if code != 200 && send.is_none() {
            return Some((code, Vec::new()));
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).ok()?;
            if n == 0 {
                return Some((code, out));
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > limit {
                return None;
            }
        }
    }
}
