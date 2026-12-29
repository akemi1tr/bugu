//! Kuculen pencerenin dock'taki simgesine akmasi ve geri gelmesi. Ayri bir is parcaciginda calisir,
//! dock bu sirada akici kalir. Baska programlarin icine hicbir sey yuklenmez: Windows'un "kuculuyor"
//! haberi beklenir, pencerenin yerine bir an Windows'un sakladigi son goruntusu konur, ekrandan
//! kopyasi alinir ve o kopya akitilir.

use super::thumb::Thumb;
use super::util::*;
use super::window::Dib;
use crate::genie::{Flight, Sheet};
use crate::gfx::Rect;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;
use windows::core::{w, BOOL};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Efektin suresi, saniye
const TIME: f32 = 0.46;
/// Geri gelen pencere kendini cizene kadar goruntusu bu kadar bekler, sonra bu surede soner.
const HOLD: Duration = Duration::from_millis(150);
const MELT: Duration = Duration::from_millis(120);
/// Yeni pencerenin acilis animasyonu bu surede biter.
const SETTLE: Duration = Duration::from_millis(1200);
/// Geri gelirken kullanilacak goruntuler; en cok bu kadari saklanir (yari boyda, ~0.5 MB).
const KEEP: usize = 12;

struct Kept {
    image: Pixmap,
    window: RECT,
    at: Instant,
}

static SHOTS: Mutex<Option<HashMap<isize, Kept>>> = Mutex::new(None);

/// Kendi gecis animasyonu kapatilan pencereler
static CALM: Mutex<Vec<isize>> = Mutex::new(Vec::new());
/// Pencereler ilk ne zaman goruldu?
static SEEN: Mutex<Vec<(isize, Instant)>> = Mutex::new(Vec::new());

/// Acilis animasyonu bitmis olanlar. Yeni gorulenler `seen`e yazilir, kapananlar silinir.
fn settled(windows: &[isize], seen: &mut Vec<(isize, Instant)>, now: Instant) -> Vec<isize> {
    seen.retain(|s| windows.contains(&s.0));
    for h in windows {
        if !seen.iter().any(|s| s.0 == *h) {
            seen.push((*h, now));
        }
    }
    seen.iter().filter(|s| now - s.1 >= SETTLE).map(|s| s.0).collect()
}

fn calm_file() -> std::path::PathBuf {
    data_dir().join("gecis.durum")
}

fn still(h: isize, on: bool) {
    let v = BOOL::from(on);
    unsafe {
        let _ = DwmSetWindowAttribute(HWND(h as *mut _), DWMWA_TRANSITIONS_FORCEDISABLED, &v as *const _ as *const _, 4);
    }
}

/// Bu pencerelerde Windows'un kendi kuculme animasyonu kapatilir, yoksa ikisi ust uste binerdi.
/// Bos liste hepsini geri acar. Zorla kapatilirsak bekci dosyadan bakip geri acar.
/// Yeni acilan pencereye acilisi bitene kadar dokunulmaz: animasyon ortasinda kesilince pencere
/// bir an gorunup kaybolurdu. Bekleyen varsa ne kadar sonra yeniden bakilacagi doner (ms).
pub fn calm(windows: &[isize]) -> Option<u32> {
    let all = windows.len();
    let windows = settled(windows, &mut *SEEN.lock().ok()?, Instant::now());
    let wait = (windows.len() < all).then_some(SETTLE.as_millis() as u32);
    let mut c = CALM.lock().ok()?;
    // Pencereler one arkaya gectikce sira degisir; dosya yalnizca liste degisince yazilir.
    let mut windows = windows;
    windows.sort_unstable();
    if *c == windows {
        return wait;
    }
    c.iter().filter(|h| !windows.contains(h)).for_each(|h| still(*h, false));
    windows.iter().filter(|h| !c.contains(h)).for_each(|h| still(*h, true));
    *c = windows;
    let _ = if c.is_empty() {
        std::fs::remove_file(calm_file())
    } else {
        std::fs::write(calm_file(), c.iter().map(|h| h.to_string()).collect::<Vec<_>>().join(" "))
    };
    wait
}

pub fn restore() {
    if let Ok(s) = std::fs::read_to_string(calm_file()) {
        s.split(' ').filter_map(|h| h.parse().ok()).for_each(|h| still(h, false));
        let _ = std::fs::remove_file(calm_file());
    }
}

/// Kuculmus pencerenin kuculmeden onceki yeri.
fn place(h: HWND) -> Option<(RECT, MONITORINFO)> {
    unsafe {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        GetWindowPlacement(h, &mut p).ok()?;
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mon = MonitorFromRect(&p.rcNormalPosition, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(mon, &mut m).ok().ok()?;
        if p.flags.contains(WPF_RESTORETOMAXIMIZED) {
            return Some((m.rcWork, m));
        }
        // Bu yer, ekranin serit ayrilmamis kosesine goredir.
        let (dx, dy) = (m.rcWork.left - m.rcMonitor.left, m.rcWork.top - m.rcMonitor.top);
        let r = p.rcNormalPosition;
        Some((RECT { left: r.left + dx, top: r.top + dy, right: r.right + dx, bottom: r.bottom + dy }, m))
    }
}

/// Pencerenin bulundugu ekranin sol ust kosesi; dock'taki yeri o ekranda aranir.
pub fn screen_of(h: isize) -> Option<(i32, i32)> {
    place(HWND(h as *mut _)).map(|p| (p.1.rcMonitor.left, p.1.rcMonitor.top))
}

/// Ekrandaki alanin kopyasi, tam boy.
fn copy(r: RECT) -> Option<Pixmap> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let d = Dib::new(w.max(1) as u32, h.max(1) as u32)?;
    unsafe {
        let from = GetDC(None);
        let ok = BitBlt(d.dc, 0, 0, w, h, Some(from), r.left, r.top, SRCCOPY).is_ok();
        ReleaseDC(None, from);
        if !ok {
            return None;
        }
        let mut v = std::slice::from_raw_parts(d.bits, (w * h * 4) as usize).to_vec();
        v.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        super::image::pixmap(v, w as u32, h as u32)
    }
}

/// Efektin cizildigi saydam, tiklamayi geciren pencere. Yalnizca efekt surerken vardir.
struct Stage {
    hwnd: HWND,
    dib: Dib,
    at: (i32, i32),
    /// Son karenin satirlari
    rows: (usize, usize),
    shown: bool,
}

impl Stage {
    fn new(r: RECT) -> Option<Self> {
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        let hwnd = unsafe { CreateWindowExW(ex, w!("STATIC"), w!(""), WS_POPUP, r.left, r.top, 0, 0, None, None, None, None) }.ok()?;
        let dib = Dib::new((r.right - r.left) as u32, (r.bottom - r.top) as u32)?;
        let rows = (0, dib.h as usize);
        Some(Self { hwnd, dib, at: (r.left, r.top), rows, shown: false })
    }
    /// Son kareyi verilen saydamlikla gosterir.
    fn veil(&self, alpha: u8) {
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let _ = unsafe { UpdateLayeredWindow(self.hwnd, None, None, None, None, None, COLORREF(0), Some(&blend), ULW_ALPHA) };
    }
    fn show(&mut self, f: &Flight, t: f32, s: &Sheet) {
        let (w, h) = (self.dib.w as usize, self.dib.h as usize);
        let px = unsafe { std::slice::from_raw_parts_mut(self.dib.bits, w * h * 4) };
        let old = self.rows;
        self.rows = f.draw(t, s, px, w, h, old);
        unsafe {
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let (at, size) = (POINT { x: self.at.0, y: self.at.1 }, SIZE { cx: w as i32, cy: h as i32 });
            // Goruntu asagi aktikca ustte kalan yer Windows'a yeniden yollanmaz.
            let dirty = RECT { left: 0, top: old.0.min(self.rows.0) as i32, right: w as i32, bottom: old.1.max(self.rows.1) as i32 };
            let zero = POINT::default();
            let info = UPDATELAYEREDWINDOWINFO {
                cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                pptDst: &at,
                psize: &size,
                hdcSrc: self.dib.dc,
                pptSrc: &zero,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: if self.shown { &dirty } else { std::ptr::null() },
                ..Default::default()
            };
            let _ = UpdateLayeredWindowIndirect(self.hwnd, &info);
            if !std::mem::replace(&mut self.shown, true) {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// Pencerenin ve simgenin sigdigi en kucuk alan, ekranin icinde.
fn area(w: RECT, s: RECT, screen: RECT) -> RECT {
    RECT {
        left: w.left.min(s.left).max(screen.left),
        top: w.top.min(s.top).max(screen.top),
        right: w.right.max(s.right).min(screen.right),
        bottom: w.bottom.max(s.bottom).min(screen.bottom),
    }
}

fn local(r: RECT, a: RECT) -> Rect {
    Rect::new((r.left - a.left) as f32, (r.top - a.top) as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

fn fly(stage: &mut Stage, f: &Flight, s: &Sheet, back: bool, time: f32, mut first: impl FnMut()) {
    let mut start = None;
    loop {
        let t = start.map_or(0.0, |s: Instant| s.elapsed().as_secs_f32() / time).min(1.0);
        stage.show(f, if back { 1.0 - t } else { t }, s);
        let _ = unsafe { DwmFlush() };
        if start.is_none() {
            first();
            // Ilk kare hazirlanirken gecen sure efektten yemesin.
            start = Some(Instant::now());
        }
        if t >= 1.0 {
            return;
        }
    }
}

/// Suren efekt sayisi. "Masaustunu goster" butun pencereleri birden indirir; hepsi birden akmaz.
static FLYING: AtomicUsize = AtomicUsize::new(0);
const MOST: usize = 2;

struct Turn;

impl Turn {
    fn take() -> Option<Self> {
        // Once say, sonra bak: cok geldiyse `Turn` birakilirken sayi geri iner.
        let n = FLYING.fetch_add(1, SeqCst);
        let t = Self;
        (n < MOST).then_some(t)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        FLYING.fetch_sub(1, SeqCst);
    }
}

/// `h` simdi kuculdu: `slot`taki simgesine aksin.
pub fn away(h: isize, slot: RECT, speed: f32) {
    let Some(turn) = Turn::take() else { return };
    let _ = std::thread::Builder::new().name("genie".into()).stack_size(1 << 20).spawn(move || {
        let _turn = turn;
        let (whole, m) = place(HWND(h as *mut _))?;
        // Windows'un sakladigi son goruntu pencerenin durdugu yere konur: arada masaustu gorunmesin.
        let mut stand = Thumb::new(h, (whole.left, whole.top))?;
        let size = stand.size;
        let (w, t) = (whole.right - whole.left, whole.bottom - whole.top);
        // Pencerenin gorunmeyen kenarliklari goruntude yoktur.
        let side = ((w - size.0) / 2).clamp(0, 12);
        let seen = RECT { left: whole.left + side, top: whole.top, right: whole.right - side, bottom: whole.bottom - (t - size.1).clamp(0, 12) };
        let seen = area(seen, seen, m.rcMonitor);
        if seen.right - seen.left < 60 || seen.bottom - seen.top < 40 {
            return None;
        }
        stand.place(seen, 255);
        let _ = unsafe { DwmFlush() };
        let _ = unsafe { DwmFlush() };
        let sheet = Sheet::new(copy(seen)?);
        let a = area(seen, slot, m.rcMonitor);
        let f = Flight { window: local(seen, a), slot: local(slot, a) };
        let mut stage = Stage::new(a)?;
        let mut stand = Some(stand);
        fly(&mut stage, &f, &sheet, false, TIME / speed, || stand = None);
        if let (Some(image), Ok(mut s)) = (sheet.small(), SHOTS.lock()) {
            let all = s.get_or_insert_default();
            all.insert(h, Kept { image, window: seen, at: Instant::now() });
            while all.len() > KEEP {
                let old = *all.iter().min_by_key(|k| k.1.at)?.0;
                all.remove(&old);
            }
        }
        Some(())
    });
}

/// Kuculmus pencere dock'tan cagrildi: simgesinden cikip yerine otursun. Bitince `msg` yollanir
/// (`wParam` = pencere), ana program onu gercekten acar. Goruntusu yoksa false: hemen acilmali.
pub fn back(h: isize, slot: RECT, speed: f32, ui: Target, msg: u32) -> bool {
    let Some(turn) = Turn::take() else { return false };
    let Some(k) = SHOTS.lock().ok().and_then(|mut s| s.as_mut()?.remove(&h)) else { return false };
    let Some((_, m)) = place(HWND(h as *mut _)) else { return false };
    let run = move || {
        let _turn = turn;
        let a = area(k.window, slot, m.rcMonitor);
        let f = Flight { window: local(k.window, a), slot: local(slot, a) };
        let stage = Stage::new(a);
        if let Some(mut stage) = stage {
            fly(&mut stage, &f, &Sheet::new(k.image), true, TIME * 0.85 / speed, || {});
            ui.post_with(msg, h as usize);
            // Gercek pencere altinda belirene kadar goruntu yerinde dursun.
            for _ in 0..40 {
                std::thread::sleep(std::time::Duration::from_millis(8));
                if !unsafe { IsIconic(HWND(h as *mut _)) }.as_bool() {
                    break;
                }
            }
            // Pencere acildi ama uygulama icini daha cizmedi: goruntu hemen kalkarsa arada bosluk gorunur.
            std::thread::sleep(HOLD);
            let start = Instant::now();
            while start.elapsed() < MELT {
                stage.veil((255.0 * (1.0 - start.elapsed().as_secs_f32() / MELT.as_secs_f32())).clamp(0.0, 255.0) as u8);
                let _ = unsafe { DwmFlush() };
            }
        } else {
            ui.post_with(msg, h as usize);
        }
    };
    std::thread::Builder::new().name("genie".into()).stack_size(1 << 20).spawn(run).is_ok()
}

/// Kapanan pencerelerin goruntuleri bellekte kalmasin.
pub fn forget(alive: &[isize]) {
    if let Some(s) = SHOTS.lock().ok().as_mut().and_then(|s| s.as_mut()) {
        s.retain(|h, _| alive.contains(h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yeni_pencerenin_acilisi_kesilmez() {
        let (mut seen, t) = (Vec::new(), Instant::now());
        assert!(settled(&[1], &mut seen, t).is_empty());
        assert_eq!(settled(&[1, 2], &mut seen, t + SETTLE), [1], "yeni gelen bekler, eskisi beklemez");
        assert_eq!(settled(&[2], &mut seen, t + SETTLE * 2), [2]);
        assert!(settled(&[1], &mut seen, t + SETTLE * 2).is_empty(), "kapanip gelen pencere yeniden bekler");
    }
}
