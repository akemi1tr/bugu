//! Ekrandan secme: ekran dondurulur, bir alan ya da nokta secilir. Yaziyi Windows'un kendi okuyucusu
//! okur; goruntu hicbir yere kaydedilmez ve kullanici ayrica yollamadikca bilgisayardan cikmaz.

use super::util::Target;
use crate::gfx::Rgba;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::Sender;
use std::time::Duration;
use tiny_skia::{FilterQuality, IntSize, Pixmap, PixmapPaint, Transform};
use windows::core::{w, Result};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Secilen yerle ne yapilsin?
#[derive(Clone, Copy, PartialEq)]
pub enum Want {
    Text,
    /// Resmin kendisi (yapay zekaya sormak icin)
    Shot,
    /// Tek noktanin rengi; fare buyutecle gezer
    Color,
}

pub enum Out {
    Text(String),
    Shot(Pixmap),
    Color(u8, u8, u8),
    /// Secilen yerde yazi yok.
    Empty,
    /// Windows'ta okuyucu dili kurulu degil.
    NoEngine,
}

/// Ayni anda tek secim.
static BUSY: AtomicBool = AtomicBool::new(false);
/// Karartma, 256'da kac
const DIM: u32 = 118;

/// Ekran goruntusu; pikseller BGRA, ustten alta.
struct Shot {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}

impl Shot {
    fn new(w: i32, h: i32) -> Option<Self> {
        unsafe {
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let dc = CreateCompatibleDC(None);
            let mut bits = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let old = SelectObject(dc, bmp.into());
            Some(Self { dc, bmp, old, bits: bits as *mut u8, w, h })
        }
    }
    fn px(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize) }
    }
    fn px_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) }
    }
}

impl Drop for Shot {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

struct Pick {
    bright: Shot,
    dim: Shot,
    edge: COLORREF,
    line: i32,
    from: Option<POINT>,
    sel: RECT,
    active: bool,
    done: Option<RECT>,
    /// Renk aliniyor: farenin yeri
    dot: Option<POINT>,
}

/// Buyutecin boyu ve kac pikseli gosterdigi
const LENS: i32 = 132;
const ZOOM: i32 = 11;

thread_local! {
    static PICK: RefCell<Option<Pick>> = const { RefCell::new(None) };
}

fn span(a: POINT, b: POINT) -> RECT {
    RECT { left: a.x.min(b.x), top: a.y.min(b.y), right: a.x.max(b.x), bottom: a.y.max(b.y) }
}

fn grow(r: RECT, n: i32) -> RECT {
    RECT { left: r.left - n, top: r.top - n, right: r.right + n, bottom: r.bottom + n }
}

impl Pick {
    /// Buyutecin yeri: farenin sag altinda, ekrana sigmiyorsa obur yanda.
    fn lens(&self, p: POINT) -> RECT {
        let side = |v: i32, max: i32| if v + 24 + LENS + 8 > max { v - 24 - LENS } else { v + 24 };
        let (x, y) = (side(p.x, self.bright.w), side(p.y, self.bright.h));
        RECT { left: x, top: y, right: x + LENS, bottom: y + LENS }
    }
    fn color(&self, p: POINT) -> (u8, u8, u8) {
        let i = ((p.y.clamp(0, self.bright.h - 1) * self.bright.w + p.x.clamp(0, self.bright.w - 1)) * 4) as usize;
        let b = &self.bright.px()[i..i + 3];
        (b[2], b[1], b[0])
    }
    fn paint_lens(&self, dc: HDC, p: POINT) {
        let q = self.lens(p);
        let (r, g, b) = self.color(p);
        let half = ZOOM / 2;
        unsafe {
            // Cerceve o anki rengin kendisidir.
            let edge = CreateSolidBrush(COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16));
            let line = CreateSolidBrush(COLORREF(0x00ff_ffff));
            FillRect(dc, &grow(q, 9), line);
            FillRect(dc, &grow(q, 8), edge);
            SetStretchBltMode(dc, COLORONCOLOR);
            let _ = StretchBlt(dc, q.left, q.top, LENS, LENS, Some(self.bright.dc), p.x - half, p.y - half, ZOOM, ZOOM, SRCCOPY);
            let cell = LENS / ZOOM;
            let mid = RECT { left: q.left + half * cell, top: q.top + half * cell, right: q.left + (half + 1) * cell, bottom: q.top + (half + 1) * cell };
            FrameRect(dc, &grow(mid, 1), line);
            let dark = CreateSolidBrush(COLORREF(0));
            FrameRect(dc, &mid, dark);
            let _ = DeleteObject(dark.into());
            let _ = DeleteObject(edge.into());
            let _ = DeleteObject(line.into());
            let o = grow(q, 9);
            ExcludeClipRect(dc, o.left, o.top, o.right, o.bottom);
        }
    }

    fn paint(&self, dc: HDC, r: RECT) {
        if let Some(p) = self.dot {
            self.paint_lens(dc, p);
        }
        let copy = |from: &Shot, r: RECT| unsafe {
            let _ = BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, Some(from.dc), r.left, r.top, SRCCOPY);
        };
        let s = self.sel;
        if s.right > s.left && s.bottom > s.top {
            unsafe {
                copy(&self.bright, s);
                let b = CreateSolidBrush(self.edge);
                let o = grow(s, self.line);
                for e in [
                    RECT { bottom: s.top, ..o },
                    RECT { top: s.bottom, ..o },
                    RECT { right: s.left, top: s.top, bottom: s.bottom, ..o },
                    RECT { left: s.right, top: s.top, bottom: s.bottom, ..o },
                ] {
                    FillRect(dc, &e, b);
                }
                let _ = DeleteObject(b.into());
                // Her nokta tek kez cizilir, bu yuzden titreme olmaz.
                ExcludeClipRect(dc, o.left, o.top, o.right, o.bottom);
            }
        }
        copy(&self.dim, r);
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let at = POINT { x: lp.0 as i16 as i32, y: (lp.0 >> 16) as i16 as i32 };
    let quit = || {
        let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
    };
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut p = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut p);
            PICK.with(|k| {
                if let Ok(Some(k)) = k.try_borrow().as_deref() {
                    k.paint(dc, p.rcPaint);
                }
            });
            let _ = EndPaint(h, &p);
            return LRESULT(0);
        }
        WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
            let redraw = PICK.with(|k| {
                let Ok(mut k) = k.try_borrow_mut() else { return None };
                let k = k.as_mut()?;
                if let Some(old) = k.dot {
                    k.dot = Some(at);
                    if msg == WM_LBUTTONUP {
                        k.done = Some(RECT { left: at.x, top: at.y, right: at.x + 1, bottom: at.y + 1 });
                    }
                    return Some((k.lens(old), k.lens(at), 10, k.done.is_some()));
                }
                let old = k.sel;
                if msg == WM_LBUTTONDOWN {
                    k.from = Some(at);
                }
                k.sel = span(k.from?, at);
                if msg == WM_LBUTTONUP {
                    k.from = None;
                    if k.sel.right - k.sel.left > 5 && k.sel.bottom - k.sel.top > 5 {
                        k.done = Some(k.sel);
                    } else {
                        k.sel = RECT::default();
                    }
                }
                Some((old, k.sel, k.line, k.done.is_some()))
            });
            if let Some((a, b, n, done)) = redraw {
                for r in [a, b] {
                    let _ = InvalidateRect(Some(h), Some(&grow(r, n)), false);
                }
                match msg {
                    WM_LBUTTONDOWN => drop(SetCapture(h)),
                    WM_LBUTTONUP => drop(ReleaseCapture()),
                    _ => {}
                }
                if done {
                    quit();
                }
            }
            return LRESULT(0);
        }
        WM_RBUTTONUP => quit(),
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => quit(),
        WM_ACTIVATE => {
            let on = wp.0 & 0xffff != 0;
            let left = PICK.with(|k| {
                k.try_borrow_mut().ok().and_then(|mut k| k.as_mut().map(|k| std::mem::replace(&mut k.active, on) && !on)).unwrap_or(false)
            });
            // Baska pencereye gecildi: vazgecilmis say.
            if left {
                quit();
            }
        }
        WM_CLOSE => {
            let _ = DestroyWindow(h);
            return LRESULT(0);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => {}
    }
    DefWindowProcW(h, msg, wp, lp)
}

/// Kullaniciya alan sectirir. Vazgecerse None.
fn pick(hint: &Pixmap, place: POINT, accent: Rgba, line: i32, want: Want) -> Option<Pixmap> {
    unsafe {
        let [x, y, w, h] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m));
        let mut bright = Shot::new(w, h)?;
        let mut dim = Shot::new(w, h)?;
        let screen = GetDC(None);
        let ok = BitBlt(bright.dc, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT).is_ok();
        ReleaseDC(None, screen);
        if !ok {
            return None;
        }
        let _ = GdiFlush();
        // Renk alirken ekran karartilmaz: goz gordugu rengi secsin.
        let shade = if want == Want::Color { 256 } else { DIM };
        for (d, s) in dim.px_mut().chunks_exact_mut(4).zip(bright.px_mut().chunks_exact_mut(4)) {
            s[3] = 255;
            for i in 0..3 {
                d[i] = (s[i] as u32 * shade >> 8) as u8;
            }
            d[3] = 255;
        }
        blend(&mut dim, hint, place.x - x, place.y - y);

        let inst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        let c = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: inst,
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
            lpszClassName: w!("BuguSecim"),
            ..Default::default()
        };
        RegisterClassExW(&c);
        let mut m = POINT::default();
        let _ = GetCursorPos(&mut m);
        let dot = (want == Want::Color).then_some(POINT { x: m.x - x, y: m.y - y });
        let edge = COLORREF(accent.0 as u32 | (accent.1 as u32) << 8 | (accent.2 as u32) << 16);
        PICK.set(Some(Pick { bright, dim, edge, line, from: None, sel: RECT::default(), active: false, done: None, dot }));
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        if let Ok(h) = CreateWindowExW(ex, w!("BuguSecim"), w!("Yazı seç"), WS_POPUP, x, y, w, h, None, None, Some(inst), None) {
            let _ = ShowWindow(h, SW_SHOW);
            let _ = SetForegroundWindow(h);
            let _ = SetFocus(Some(h));
            // Pencere odagi alamasa bile Esc her zaman vazgecirsin.
            let _ = RegisterHotKey(None, 1, HOT_KEY_MODIFIERS(0), VK_ESCAPE.0 as u32);
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                if m.message == WM_HOTKEY {
                    let _ = DestroyWindow(h);
                    continue;
                }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let _ = UnregisterHotKey(None, 1);
        let k = PICK.take()?;
        let _ = UnregisterClassW(w!("BuguSecim"), Some(inst));
        crop(k.bright.px(), k.bright.w, k.bright.h, k.done?)
    }
}

/// Ipucu balonunu karartilmis resmin ustune koyar (on carpimli BGRA).
fn blend(d: &mut Shot, s: &Pixmap, x: i32, y: i32) {
    let (w, h) = (d.w, d.h);
    let px = d.px_mut();
    for (n, c) in s.data().chunks_exact(4).enumerate() {
        let (cx, cy) = (x + n as i32 % s.width() as i32, y + n as i32 / s.width() as i32);
        if c[3] == 0 || cx < 0 || cy < 0 || cx >= w || cy >= h {
            continue;
        }
        let o = ((cy * w + cx) * 4) as usize;
        for i in 0..3 {
            px[o + i] = (c[i] as u32 + px[o + i] as u32 * (255 - c[3] as u32) / 255).min(255) as u8;
        }
    }
}

fn crop(px: &[u8], w: i32, h: i32, r: RECT) -> Option<Pixmap> {
    let (l, t) = (r.left.clamp(0, w), r.top.clamp(0, h));
    let (cw, ch) = (r.right.clamp(0, w) - l, r.bottom.clamp(0, h) - t);
    let size = IntSize::from_wh(cw.max(0) as u32, ch.max(0) as u32)?;
    let mut v = Vec::with_capacity((cw * ch * 4) as usize);
    for y in t..t + ch {
        let a = ((y * w + l) * 4) as usize;
        v.extend_from_slice(&px[a..a + cw as usize * 4]);
    }
    Pixmap::from_vec(v, size)
}

/// Okuyucu kucuk yazida zorlanir ve kenara yapisik harfi kacirir: buyut, cevresine bosluk koy.
fn ready(p: &Pixmap, max: u32) -> Option<Pixmap> {
    let big = p.width().max(p.height()) as f32;
    let pad = 16.0;
    let k = ((max as f32 - 2.0 * pad) / big).min(if big > 2400.0 { 1.0 } else { 2.0 });
    let side = |n: u32| (n as f32 * k + 2.0 * pad).ceil().max(64.0) as u32;
    let mut out = Pixmap::new(side(p.width()), side(p.height()))?;
    out.fill(p.pixel(0, 0)?.demultiply().into_color());
    let q = PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() };
    out.draw_pixmap(0, 0, p.as_ref(), &q, Transform::from_row(k, 0.0, 0.0, k, pad, pad), None);
    Some(out)
}

trait IntoColor {
    fn into_color(self) -> tiny_skia::Color;
}

impl IntoColor for tiny_skia::ColorU8 {
    fn into_color(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.red(), self.green(), self.blue(), 255)
    }
}

fn engine() -> Option<OcrEngine> {
    // Once Windows'un dili, olmazsa kurulu olan ilk dil.
    OcrEngine::TryCreateFromUserProfileLanguages().ok().or_else(|| {
        let l = OcrEngine::AvailableRecognizerLanguages().ok()?.GetAt(0).ok()?;
        OcrEngine::TryCreateFromLanguage(&l).ok()
    })
}

fn read(e: &OcrEngine, p: &Pixmap) -> Result<String> {
    let p = ready(p, OcrEngine::MaxImageDimension()?).ok_or_else(windows::core::Error::empty)?;
    let d = DataWriter::new()?;
    d.WriteBytes(p.data())?;
    let b = SoftwareBitmap::CreateCopyFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, p.width() as i32, p.height() as i32)?;
    let mut v = Vec::new();
    for l in e.RecognizeAsync(&b)?.join()?.Lines()? {
        v.push(l.Text()?.to_string_lossy());
    }
    Ok(v.join("\n"))
}

/// `hint`: ekranda `place`e konacak ipucu balonu. `wait`: acik panel kapansin diye beklenecek sure.
#[allow(clippy::too_many_arguments)]
pub fn start(want: Want, ui: Target, msg: u32, tx: Sender<Out>, hint: Pixmap, place: (i32, i32), accent: Rgba, scale: f32, wait: Duration) {
    if BUSY.swap(true, SeqCst) {
        return;
    }
    let run = move || {
        std::thread::sleep(wait);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let line = (2.0 * scale).round().max(1.0) as i32;
        let got = pick(&hint, POINT { x: place.0, y: place.1 }, accent, line, want);
        // Okuma surerken yeni secim yapilabilsin.
        BUSY.store(false, SeqCst);
        let Some(p) = got else { return };
        let out = match engine().filter(|_| want == Want::Text) {
            _ if want == Want::Color => {
                let k = p.data();
                Out::Color(k[2], k[1], k[0])
            }
            _ if want == Want::Shot => Out::Shot(p),
            None => Out::NoEngine,
            Some(e) => match read(&e, &p) {
                Ok(s) if !s.trim().is_empty() => Out::Text(s),
                _ => Out::Empty,
            },
        };
        if tx.send(out).is_ok() {
            ui.post(msg);
        }
    };
    if std::thread::Builder::new().name("yazi".into()).stack_size(1 << 20).spawn(run).is_err() {
        BUSY.store(false, SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secim_ters_yone_de_calisir() {
        let r = span(POINT { x: 90, y: 10 }, POINT { x: 20, y: 60 });
        assert_eq!((r.left, r.top, r.right, r.bottom), (20, 10, 90, 60));
    }

    #[test]
    fn kesilen_parca_dogru_yerden() {
        let px: Vec<u8> = (0..4 * 3).flat_map(|n| [n as u8, 0, 0, 255]).collect();
        let p = crop(&px, 4, 3, RECT { left: 1, top: 1, right: 9, bottom: 3 }).unwrap();
        assert_eq!((p.width(), p.height()), (3, 2));
        assert_eq!(p.data()[0], 5);
        assert_eq!(p.data()[3 * 4], 9);
    }

    #[test]
    fn kucuk_secim_buyur_dev_secim_siniri_asmaz() {
        let p = Pixmap::new(100, 12).unwrap();
        let r = ready(&p, 10_000).unwrap();
        assert_eq!((r.width(), r.height()), (232, 64));
        let p = Pixmap::new(3840, 100).unwrap();
        assert!(ready(&p, 2600).unwrap().width() <= 2600);
    }
}
