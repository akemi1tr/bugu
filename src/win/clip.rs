//! Pano: yazi, resim (ekran goruntusu) ve dosya. Okuma ayri bir is parcacigindadir; pano o an baska
//! programda aciksa bir sure yeniden denenir. Resimler bellekte sikistirilmis (PNG) durur.

use super::image;
use super::util::*;
use crate::state::{Clip, Kept, Shot};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_BITFIELDS, BI_RGB};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Shell::{DragQueryFileW, DROPFILES, HDROP};

const DIB: u32 = 8;
const TEXT: u32 = 13;
const FILES: u32 = 15;
/// Listedeki kucuk resmin boyu, piksel; kutuyu doldursun diye ortasindan kirpilir
const SMALL: (u32, u32) = (168, 104);

struct Open;

impl Open {
    /// Pano o an baska bir programda acik olabilir; `tries` kez 25 ms arayla denenir.
    fn new(owner: Option<HWND>, tries: u32) -> Option<Self> {
        for n in 0..tries {
            if n > 0 {
                std::thread::sleep(Duration::from_millis(25));
            }
            if unsafe { OpenClipboard(owner) }.is_ok() {
                return Some(Self);
            }
        }
        None
    }
    fn get<T>(&self, format: u32, f: impl FnOnce(&[u8]) -> Option<T>) -> Option<T> {
        unsafe {
            IsClipboardFormatAvailable(format).ok()?;
            let g = HGLOBAL(GetClipboardData(format).ok()?.0);
            let p = GlobalLock(g) as *const u8;
            if p.is_null() {
                return None;
            }
            let r = f(std::slice::from_raw_parts(p, GlobalSize(g)));
            let _ = GlobalUnlock(g);
            r
        }
    }
    fn put(&self, format: u32, b: &[u8]) -> Option<()> {
        unsafe {
            let g = GlobalAlloc(GMEM_MOVEABLE, b.len()).ok()?;
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
            let _ = GlobalUnlock(g);
            // Bundan sonra bellek panonundur.
            SetClipboardData(format, Some(HANDLE(g.0))).ok().map(drop)
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

fn named(n: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(n) }
}

/// Parola yoneticileri panoya koyduklari yazinin saklanmamasini boyle ister.
fn hidden(o: &Open) -> bool {
    let has = |n| unsafe { IsClipboardFormatAvailable(named(n)) }.is_ok();
    has(w!("ExcludeClipboardContentFromMonitorProcessing"))
        || has(w!("Clipboard Viewer Ignore"))
        || o.get(named(w!("CanIncludeInClipboardHistory")), |b| Some(b.iter().take(4).all(|v| *v == 0))).unwrap_or(false)
}

/// Panodaki DIB'i ust satirdan baslayan BGRA'ya cevirir.
fn pixels(b: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let n = |o: usize| b.get(o..o + 4).map(|v| i32::from_le_bytes(v.try_into().unwrap()));
    let (head, w, h) = (n(0)? as usize, n(4)?, n(8)?);
    let bits = u16::from_le_bytes(b.get(14..16)?.try_into().ok()?) as usize;
    let kind = n(16)? as u32;
    let (down, h) = (h < 0, h.unsigned_abs());
    if head < 40 || !(1..=16384).contains(&w) || !(1..=16384).contains(&h) || !matches!(bits, 24 | 32) || kind != BI_RGB.0 && kind != BI_BITFIELDS.0 {
        return None;
    }
    // Maskeler 40 baytlik basliktan sonra gelir; daha uzun basliklarin icindedir.
    let from = head + if kind == BI_BITFIELDS.0 && head == 40 { 12 } else { 0 } + n(32)?.max(0) as usize * 4;
    let (w, h) = (w as usize, h as usize);
    let row = (w * bits).div_ceil(32) * 4;
    let src = b.get(from..from + row * h)?;
    let mut out = vec![255u8; w * h * 4];
    for (y, o) in out.chunks_exact_mut(w * 4).enumerate() {
        let s = &src[if down { y } else { h - 1 - y } * row..][..row];
        for (o, s) in o.chunks_exact_mut(4).zip(s.chunks_exact(bits / 8)) {
            o[..3].copy_from_slice(&s[..3]);
        }
    }
    Some((out, w as u32, h as u32))
}

fn sum(px: &[u8]) -> u64 {
    px.chunks_exact(8).fold(px.len() as u64, |h, b| (h.rotate_left(5) ^ u64::from_le_bytes(b.try_into().unwrap())).wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

/// Panoda ne var? Resim icin once ham pikseller alinir, pano birakildiktan sonra sikistirilir.
fn read() -> Option<Clip> {
    let o = Open::new(None, 40)?;
    if hidden(&o) {
        return None;
    }
    let files = o.get(FILES, |_| None::<()>).or_else(|| unsafe {
        // DragQueryFile tutamacin kendisini ister.
        IsClipboardFormatAvailable(FILES).ok()?;
        Some(())
    });
    if files.is_some() {
        let v = unsafe {
            let d = HDROP(GetClipboardData(FILES).ok()?.0);
            let n = DragQueryFileW(d, u32::MAX, None);
            (0..n.min(500))
                .map(|i| {
                    let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                    DragQueryFileW(d, i, Some(&mut b));
                    from_buf(&b)
                })
                .collect::<Vec<_>>()
        };
        return (!v.is_empty()).then_some(Clip::Files(v));
    }
    // Tarayicidan kopyalanan yazinin yaninda resmi de olabilir; yazi varsa istenen odur.
    let text = o.get(TEXT, |b| Some(from_buf(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())));
    if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
        return Some(Clip::Text(t));
    }
    let (px, w, h) = o.get(DIB, pixels)?;
    drop(o);
    Some(Clip::Image(Arc::new(shot(&px, w, h)?)))
}

fn shot(px: &[u8], w: u32, h: u32) -> Option<Shot> {
    let png = image::png(px, w, h)?;
    let small = image::fitted(&png, SMALL.0, SMALL.1)?;
    Some(Shot { png, small: Arc::new(small), size: (w, h), mark: sum(px) })
}

/// Bazi parola yoneticileri yaziyi Windows'un gecmisinden degil, yalnizca bizim gibi dinleyenlerden saklar.
fn secret(v: &windows::ApplicationModel::DataTransfer::DataPackageView) -> bool {
    ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore"].iter().any(|n| v.Contains(&windows::core::HSTRING::from(*n)).unwrap_or(false))
}

fn picture(v: &windows::ApplicationModel::DataTransfer::DataPackageView) -> windows::core::Result<Shot> {
    let s = v.GetBitmapAsync()?.join()?.OpenReadAsync()?.join()?;
    let n = s.Size()? as u32;
    let r = windows::Storage::Streams::DataReader::CreateDataReader(&s)?;
    r.LoadAsync(n)?.join()?;
    let mut b = vec![0u8; n as usize];
    r.ReadBytes(&mut b)?;
    let none = || windows::core::Error::from(E_FAIL);
    let (mut px, w, h) = image::unpack(&b).ok_or_else(none)?;
    // Panodan okununca da saydamlik atilir; ayni resim iki kez sayilmasin.
    px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
    shot(&px, w, h).ok_or_else(none)
}

fn apart(f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name("gecmis-pano".into()).stack_size(1 << 20).spawn(move || {
        unsafe {
            // Bu sinif yalnizca tek is parcacikli ortamda acilir.
            let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        f()
    });
}

/// Buğu kapaliyken kopyalananlari ve onceki acilistan kalanlari getirir.
pub fn recall(ui: Target, msg: u32, tx: Sender<Kept>) {
    apart(move || {
        for k in past(std::time::Instant::now()) {
            if tx.send(k).is_err() {
                return;
            }
        }
        ui.post(msg);
    });
}

/// Buğu'da silinen kayit Windows'un gecmisinde de silinir; yoksa yeniden acilista geri gelirdi.
/// None: hepsi (Windows'ta sabitlenenler kalir).
pub fn forget(what: Option<Clip>) {
    use windows::ApplicationModel::DataTransfer::{Clipboard, StandardDataFormats};
    apart(move || {
        let _ = (|| -> windows::core::Result<()> {
            let Some(what) = what else { return Clipboard::ClearHistory().map(drop) };
            let Clip::Text(t) = &what else {
                // Resimler icerigiyle karsilastirilir.
                let Clip::Image(s) = &what else { return Ok(()) };
                let bitmap = StandardDataFormats::Bitmap()?;
                for i in Clipboard::GetHistoryItemsAsync()?.join()?.Items()? {
                    if i.Content()?.Contains(&bitmap)? && picture(&i.Content()?).is_ok_and(|p| p.mark == s.mark) {
                        Clipboard::DeleteItemFromHistory(&i)?;
                    }
                }
                return Ok(());
            };
            let text = StandardDataFormats::Text()?;
            for i in Clipboard::GetHistoryItemsAsync()?.join()?.Items()? {
                let v = i.Content()?;
                if v.Contains(&text)? && v.GetTextAsync()?.join()?.to_string_lossy() == *t {
                    Clipboard::DeleteItemFromHistory(&i)?;
                }
            }
            Ok(())
        })();
    });
}

/// Windows'un kendi pano gecmisi (Win+V'nin asli), en yenisi basta. Buğu yeniden acildiginda eskiler buradan gelir;
/// diske bir sey yazmamiz gerekmez. Gecmis kapaliysa ya da izin yoksa bos doner.
fn past(now: std::time::Instant) -> Vec<Kept> {
    use windows::ApplicationModel::DataTransfer::{Clipboard, StandardDataFormats};
    let all = || -> windows::core::Result<Vec<Kept>> {
        let list = Clipboard::GetHistoryItemsAsync()?.join()?.Items()?;
        let (text, bitmap) = (StandardDataFormats::Text()?, StandardDataFormats::Bitmap()?);
        let today = {
            let t = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
            ((t.dwHighDateTime as i64) << 32) | t.dwLowDateTime as i64
        };
        let mut out = Vec::new();
        for i in list {
            let one = || -> windows::core::Result<Kept> {
                let v = i.Content()?;
                if secret(&v) {
                    return Err(E_FAIL.into());
                }
                let what = if v.Contains(&text)? {
                    Clip::Text(v.GetTextAsync()?.join()?.to_string_lossy())
                } else if v.Contains(&bitmap)? {
                    Clip::Image(Arc::new(picture(&v)?))
                } else {
                    return Err(E_FAIL.into());
                };
                let ago = (today - i.Timestamp()?.universal_time).max(0) as u64 / 10_000_000;
                Ok(Kept { what, at: now.checked_sub(Duration::from_secs(ago)).unwrap_or(now), app: String::new(), icon: None })
            };
            out.extend(one());
        }
        Ok(out)
    };
    all().unwrap_or_default()
}

/// Panoyu okuyup sonucu yollar.
pub fn ask(ui: Target, msg: u32, tx: Sender<Kept>) {
    let at = std::time::Instant::now();
    // Panoyu dolduran pencere; ekran goruntusunde alet hemen kapanabildigi icin en basta sorulur.
    let owner = unsafe { GetClipboardOwner() }.ok().map(super::apps::pid).or_else(|| Some(super::apps::pid(unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() })));
    let path = owner.filter(|p| *p != std::process::id()).and_then(process_path);
    let _ = std::thread::Builder::new().name("pano".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        if let Some(what) = read() {
            let app = path.as_deref().map(pretty_name).unwrap_or_default();
            let icon = path.as_deref().and_then(|p| image::icon(p, 48)).map(Arc::new);
            if tx.send(Kept { what, at, app, icon }).is_ok() {
                ui.post(msg);
            }
        }
    });
}

/// Resmin kutuya sigan buyuk halini hazirlar.
pub fn big(s: Arc<Shot>, w: u32, h: u32, ui: Target, msg: u32, tx: Sender<(u64, tiny_skia::Pixmap)>) {
    let _ = std::thread::Builder::new().name("onizleme".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let k = (w as f32 / s.size.0 as f32).min(h as f32 / s.size.1 as f32).min(1.0);
        let one = |n: u32| ((n as f32 * k).round() as u32).max(1);
        if let Some(p) = image::fitted(&s.png, one(s.size.0), one(s.size.1)) {
            if tx.send((s.mark, p)).is_ok() {
                ui.post(msg);
            }
        }
    });
}

/// Listedeki bir kaydi yeniden panoya koyar.
pub fn put(owner: HWND, c: &Clip) -> bool {
    // Pikseller pano acilmadan once hazirlanir; acikken baskalari beklemesin.
    let dib = match c {
        Clip::Image(s) => match image::unpack(&s.png) {
            Some((px, w, h)) => Some(dib(&px, w, h)),
            None => return false,
        },
        _ => None,
    };
    let Some(o) = Open::new(Some(owner), 12) else { return false };
    if unsafe { EmptyClipboard() }.is_err() {
        return false;
    }
    match c {
        Clip::Text(t) => {
            let v: Vec<u8> = t.replace("\r\n", "\n").replace('\n', "\r\n").encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            o.put(TEXT, &v).is_some()
        }
        Clip::Files(f) => o.put(FILES, &drop_list(f)).is_some(),
        Clip::Image(s) => {
            // Saydamligi bilen programlar PNG'yi, digerleri DIB'i alir.
            let _ = o.put(named(w!("PNG")), &s.png);
            dib.is_some_and(|d| o.put(DIB, &d).is_some())
        }
    }
}

fn dib(px: &[u8], w: u32, h: u32) -> Vec<u8> {
    let head = BITMAPINFOHEADER { biSize: 40, biWidth: w as i32, biHeight: h as i32, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, biSizeImage: w * h * 4, ..Default::default() };
    let mut v = unsafe { std::slice::from_raw_parts(&head as *const _ as *const u8, 40) }.to_vec();
    // Bazi eski programlar ustten baslayan DIB'i okuyamaz; satirlar alttan yazilir.
    px.chunks_exact(w as usize * 4).rev().for_each(|r| v.extend_from_slice(r));
    v
}

fn drop_list(files: &[String]) -> Vec<u8> {
    let head = DROPFILES { pFiles: size_of::<DROPFILES>() as u32, fWide: true.into(), ..Default::default() };
    let mut v = unsafe { std::slice::from_raw_parts(&head as *const _ as *const u8, size_of::<DROPFILES>()) }.to_vec();
    for f in files {
        v.extend(f.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    v.extend([0, 0]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows'un gecmisine ulasilabiliyor mu? Icerik yazilmaz, yalnizca turu ve sayisi.
    #[test]
    #[ignore]
    fn windows_gecmisi() {
        unsafe {
            let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        let r = windows::ApplicationModel::DataTransfer::Clipboard::GetHistoryItemsAsync().and_then(|a| a.join());
        println!("GECMIS durum {:?}", r.and_then(|r| r.Status()));
        let t = std::time::Instant::now();
        let v = past(t);
        let n = |f: fn(&Clip) -> bool| v.iter().filter(|k| f(&k.what)).count();
        println!("GECMIS {} kayit, {} yazi, {} resim, en eski {} dk, {} ms", v.len(), n(|c| matches!(c, Clip::Text(_))), n(|c| matches!(c, Clip::Image(_))), v.iter().map(|k| t.duration_since(k.at).as_secs() / 60).max().unwrap_or(0), t.elapsed().as_millis());
    }

    #[test]
    fn dib_iki_yonde_okunur() {
        let px: Vec<u8> = (0..3 * 2).flat_map(|n| [n * 10, n, 200 - n, 255]).collect();
        let d = dib(&px, 3, 2);
        assert_eq!(pixels(&d), Some((px.clone(), 3, 2)));
        // 24 bit, ustten baslayan, satir sonu dolgulu
        let mut t = d[..40].to_vec();
        t[8..12].copy_from_slice(&(-2i32).to_le_bytes());
        t[14..16].copy_from_slice(&24u16.to_le_bytes());
        for r in px.chunks_exact(12) {
            r.chunks_exact(4).for_each(|p| t.extend(&p[..3]));
            t.extend([0; 3]);
        }
        assert_eq!(pixels(&t), Some((px, 3, 2)));
        assert_eq!(pixels(&d[..50]), None, "yarim kalan resim alinmaz");
        assert_eq!(pixels(&[]), None);
    }

    #[test]
    fn png_gidip_gelir() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let px: Vec<u8> = (0..64u32 * 40).flat_map(|n| [(n % 251) as u8, (n % 13) as u8, (n % 7) as u8, 255]).collect();
        let png = image::png(&px, 64, 40).unwrap();
        assert_eq!(image::unpack(&png), Some((px, 64, 40)));
    }
}
