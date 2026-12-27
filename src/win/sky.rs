//! Hava durumu baglantisi. Yalnizca sehir secildiyse calisir: 30 dakikada bir tek kisa istek.
//! Her istek kendi is parcaciginda yapilir ve biter; arada bekleyen hicbir sey kalmaz.

use super::util::Target;
use crate::weather::{self, City, Place, Weather};
use std::sync::mpsc::Sender;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

pub enum Out {
    /// Hangi sehir icin istendi, bulunan sehir ve hava.
    Weather(City, Option<(City, Weather)>),
    Places(u32, Option<Vec<Place>>),
}

/// Yalnizca deneme derlemelerinde dolu olur (yerel deneme sunucusu).
const TEST: Option<&str> = option_env!("BUGU_HAVA");
const LIMIT: usize = 512 << 10;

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

fn get(host: &str, path: &str) -> Option<String> {
    let (host, port, flags) = match TEST.and_then(|t| t.split_once(':')) {
        Some((h, p)) => (h, p.parse().ok()?, WINHTTP_OPEN_REQUEST_FLAGS(0)),
        None => (host, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_FLAG_SECURE),
    };
    unsafe {
        let none = PCWSTR::null();
        let s = Handle::new(WinHttpOpen(w!("weather-widget"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, none, none, 0))
            .or_else(|| Handle::new(WinHttpOpen(w!("weather-widget"), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, none, none, 0)))?;
        WinHttpSetTimeouts(s.0, 6000, 6000, 6000, 8000).ok()?;
        let c = Handle::new(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(path), none, none, std::ptr::null(), flags))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(r.0, what, none, Some(&mut code as *mut _ as *mut _), &mut n, std::ptr::null_mut()).ok()?;
        if code != 200 {
            return None;
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).ok()?;
            if n == 0 {
                return String::from_utf8(out).ok();
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > LIMIT {
                return None;
            }
        }
    }
}

fn run(ui: Target, msg: u32, tx: Sender<Out>, f: impl FnOnce() -> Out + Send + 'static) {
    let _ = std::thread::Builder::new().name("hava".into()).stack_size(512 << 10).spawn(move || {
        if tx.send(f()).is_ok() {
            ui.post(msg);
        }
    });
}

fn find(q: &str) -> Option<Vec<Place>> {
    weather::places(&get(weather::SEARCH_HOST, &weather::search_path(q))?)
}

pub fn forecast(ui: Target, msg: u32, tx: Sender<Out>, asked: City) {
    run(ui, msg, tx, move || {
        // Ayar dosyasina yalnizca ad yazilmissa once konumu bul.
        let city = match asked.at {
            Some(_) => Some(asked.clone()),
            None => find(&asked.name).and_then(|v| v.into_iter().next()).map(|p| p.city),
        };
        let got = city.and_then(|c| {
            let w = weather::forecast(&get(weather::FORECAST_HOST, &weather::forecast_path(c.at?))?)?;
            Some((c, w))
        });
        Out::Weather(asked, got)
    });
}

pub fn search(ui: Target, msg: u32, tx: Sender<Out>, seq: u32, q: String) {
    run(ui, msg, tx, move || Out::Places(seq, find(&q)));
}
