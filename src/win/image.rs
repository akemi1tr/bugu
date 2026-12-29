//! Duvar kagidi, album kapagi ve uygulama simgelerini BGRA piksellere cevirir.

use super::util::*;
use crate::gfx::Backdrop;
use tiny_skia::{IntSize, Pixmap};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn pixmap(data: Vec<u8>, w: u32, h: u32) -> Option<Pixmap> {
    Pixmap::from_vec(data, IntSize::from_wh(w, h)?)
}

/// BGRA pikselleri JPEG yapar. `q` 0..1
pub fn jpeg(px: &[u8], w: u32, h: u32, q: f32) -> Option<Vec<u8>> {
    use windows::Win32::System::Com::StructuredStorage::{IPropertyBag2, PROPBAG2};
    use windows::Win32::System::Variant::VARIANT;
    unsafe {
        let f = factory().ok()?;
        let src = f.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGR, w * 4, px).ok()?;
        let out = SHCreateMemStream(None)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null()).ok()?;
        e.Initialize(&out, WICBitmapEncoderNoCache).ok()?;
        let (mut frame, mut bag): (Option<IWICBitmapFrameEncode>, Option<IPropertyBag2>) = (None, None);
        e.CreateNewFrame(&mut frame, &mut bag).ok()?;
        let frame = frame?;
        if let Some(b) = &bag {
            let mut name: Vec<u16> = "ImageQuality".encode_utf16().chain([0]).collect();
            let p = PROPBAG2 { pstrName: windows::core::PWSTR(name.as_mut_ptr()), ..Default::default() };
            let _ = b.Write(1, &p, &VARIANT::from(q));
        }
        frame.Initialize(bag.as_ref()).ok()?;
        frame.SetSize(w, h).ok()?;
        frame.WriteSource(&src, std::ptr::null()).ok()?;
        frame.Commit().ok()?;
        e.Commit().ok()?;
        let mut size = 0u64;
        out.Seek(0, STREAM_SEEK_END, Some(&mut size)).ok()?;
        out.Seek(0, STREAM_SEEK_SET, None).ok()?;
        let mut v = vec![0u8; size as usize];
        let mut got = 0;
        out.Read(v.as_mut_ptr() as *mut _, v.len() as u32, Some(&mut got)).ok().ok()?;
        (got as u64 == size && size > 0).then_some(v)
    }
}

/// BGRA pikselleri kayipsiz PNG yapar.
pub fn png(px: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    unsafe {
        let f = factory().ok()?;
        let src = f.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGR, w * 4, px).ok()?;
        let out = SHCreateMemStream(None)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).ok()?;
        e.Initialize(&out, WICBitmapEncoderNoCache).ok()?;
        let mut frame: Option<IWICBitmapFrameEncode> = None;
        e.CreateNewFrame(&mut frame, std::ptr::null_mut()).ok()?;
        let frame = frame?;
        frame.Initialize(None).ok()?;
        frame.SetSize(w, h).ok()?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format).ok()?;
        frame.WriteSource(&src, std::ptr::null()).ok()?;
        frame.Commit().ok()?;
        e.Commit().ok()?;
        let mut size = 0u64;
        out.Seek(0, STREAM_SEEK_END, Some(&mut size)).ok()?;
        out.Seek(0, STREAM_SEEK_SET, None).ok()?;
        let mut v = vec![0u8; size as usize];
        let mut got = 0;
        out.Read(v.as_mut_ptr() as *mut _, v.len() as u32, Some(&mut got)).ok().ok()?;
        (got as u64 == size && size > 0).then_some(v)
    }
}

/// Bellekteki resmi tam boyunda BGRA olarak acar.
pub fn unpack(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    unsafe {
        let f = factory().ok()?;
        let stream = SHCreateMemStream(Some(bytes))?;
        let d = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let frame = d.GetFrame(0).ok()?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h).ok()?;
        let c = f.CreateFormatConverter().ok()?;
        c.Initialize(&frame, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let mut px = vec![0u8; w as usize * h as usize * 4];
        c.CopyPixels(std::ptr::null(), w * 4, &mut px).ok()?;
        Some((px, w, h))
    }
}

/// Resmin ya da videonun kendi goruntusu (video ise bir karesi).
pub fn picture(path: &str, size: u32) -> Option<Pixmap> {
    shell_image(path, size, &[SIIGBF_THUMBNAILONLY | SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY])
}

fn factory() -> windows::core::Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn scaled(f: &IWICImagingFactory, src: &IWICBitmapSource, w: u32, h: u32) -> windows::core::Result<Vec<u8>> {
    unsafe {
        let s = f.CreateBitmapScaler()?;
        s.Initialize(src, w, h, WICBitmapInterpolationModeFant)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&s, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        c.CopyPixels(std::ptr::null(), w * 4, &mut buf)?;
        Ok(buf)
    }
}

/// Bellekteki resmi (album kapagi) kare olarak kirpip kucultur.
pub fn cover(bytes: &[u8], size: u32) -> Option<Pixmap> {
    unsafe {
        let f = factory().ok()?;
        let stream = SHCreateMemStream(Some(bytes))?;
        let d = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let frame: IWICBitmapSource = d.GetFrame(0).ok()?.cast().ok()?;
        fill(&f, &frame, size, size, 1.0, Fit::Cover, 0)
    }
}

/// Bellekteki resmi verilen boyu dolduracak sekilde kirpip kucultur.
pub fn fitted(bytes: &[u8], w: u32, h: u32) -> Option<Pixmap> {
    unsafe {
        let f = factory().ok()?;
        let stream = SHCreateMemStream(Some(bytes))?;
        let d = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let frame: IWICBitmapSource = d.GetFrame(0).ok()?.cast().ok()?;
        fill(&f, &frame, w, h, 1.0, Fit::Cover, 0)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fit {
    Cover,
    Contain,
    Stretch,
    /// Bire bir boyut, ortali.
    Center,
    /// Tek resim butun ekranlara yayilir; her ekran kendi parcasini gosterir.
    Span,
}

fn fill(f: &IWICImagingFactory, src: &IWICBitmapSource, w: u32, h: u32, cell: f32, fit: Fit, bg: u32) -> Option<Pixmap> {
    let (mut sw, mut sh) = (0, 0);
    unsafe { src.GetSize(&mut sw, &mut sh).ok()? };
    if sw == 0 || sh == 0 {
        return None;
    }
    let (fw, fh) = (w as f32 / sw as f32, h as f32 / sh as f32);
    let (kx, ky) = match fit {
        Fit::Cover | Fit::Span => (fw.max(fh), fw.max(fh)),
        Fit::Contain => (fw.min(fh), fw.min(fh)),
        Fit::Stretch => (fw, fh),
        Fit::Center => (1.0 / cell, 1.0 / cell),
    };
    let dw = ((sw as f32 * kx).round() as u32).clamp(1, 8192);
    let dh = ((sh as f32 * ky).round() as u32).clamp(1, 8192);
    let px = scaled(f, src, dw, dh).ok()?;
    if (dw, dh) == (w, h) {
        return pixmap(px, w, h);
    }
    // COLORREF 0x00BBGGRR -> BGRA
    let bg = [(bg >> 16) as u8, (bg >> 8) as u8, bg as u8, 255];
    let mut out: Vec<u8> = bg.iter().copied().cycle().take((w * h * 4) as usize).collect();
    let (ox, oy) = ((w as i32 - dw as i32) / 2, (h as i32 - dh as i32) / 2);
    for y in 0..h as i32 {
        let sy = y - oy;
        if sy < 0 || sy >= dh as i32 {
            continue;
        }
        let (x0, x1) = (ox.max(0), (ox + dw as i32).min(w as i32));
        let n = ((x1 - x0) * 4) as usize;
        let s = ((sy * dw as i32 + x0 - ox) * 4) as usize;
        let d = ((y * w as i32 + x0) * 4) as usize;
        out[d..d + n].copy_from_slice(&px[s..s + n]);
    }
    pixmap(out, w, h)
}

/// Ekranin o an gorunen bir parcasi, yari boyda. Panel acilmadan hemen once alinir, yalnizca
/// bellekte durur ve panel kapaninca silinir.
pub fn screen(r: RECT, at: (f32, f32), hue: Option<f32>) -> Option<Backdrop> {
    let (sw, sh) = (r.right - r.left, r.bottom - r.top);
    let c = Backdrop::cell_for(sw, sh) as i32;
    let (w, h) = (sw / c, sh / c);
    if w < 2 || h < 2 {
        return None;
    }
    unsafe {
        let from = GetDC(None);
        let dc = CreateCompatibleDC(Some(from));
        let bmp = CreateCompatibleBitmap(from, w, h);
        let old = SelectObject(dc, bmp.into());
        SetStretchBltMode(dc, HALFTONE);
        let ok = StretchBlt(dc, 0, 0, w, h, Some(from), r.left, r.top, w * c, h * c, SRCCOPY).as_bool();
        SelectObject(dc, old);
        let px = if ok { bits(bmp) } else { None };
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, from);
        let (mut px, w, h) = px?;
        px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Some(Backdrop::part(pixmap(px, w, h)?, c as u32, at, hue))
    }
}

/// Uygulama simgesinin cevresindeki bos payi atar: dock'ta hepsi ayni boyda gorunur.
pub fn trimmed(p: Pixmap) -> Pixmap {
    let (w, h) = (p.width() as i32, p.height() as i32);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1, -1);
    for (n, c) in p.data().chunks_exact(4).enumerate() {
        // Golge gibi neredeyse saydam kenarlar boydan sayilmaz.
        if c[3] > 40 {
            let (x, y) = (n as i32 % w, n as i32 / w);
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
    }
    let side = (x1 - x0 + 1).max(y1 - y0 + 1);
    // Kucuk bir isaret (bos zeminde nokta) dev gibi buyutulmez.
    if x1 < 0 || side >= w.max(h) || side * 2 < w.max(h) {
        return p;
    }
    let (ox, oy) = ((x0 + x1 + 1 - side) / 2, (y0 + y1 + 1 - side) / 2);
    let Some(mut out) = Pixmap::new(side as u32, side as u32) else { return p };
    for (n, o) in out.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = (n as i32 % side + ox, n as i32 / side + oy);
        if (0..w).contains(&x) && (0..h).contains(&y) {
            let i = (y * w + x) as usize * 4;
            o.copy_from_slice(&p.data()[i..i + 4]);
        }
    }
    out
}

/// Ekranin duvar kagidi, `Backdrop::CELL` kat kucuk.
pub fn wallpaper(screen: RECT) -> Backdrop {
    let (w, h) = ((screen.right - screen.left) as u32, (screen.bottom - screen.top) as u32);
    let mut bg = unsafe { GetSysColor(COLOR_BACKGROUND) };
    let mut path = String::new();
    let mut fit = Fit::Cover;
    unsafe {
        if let Ok(d) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL) {
            if let Ok(c) = d.GetBackgroundColor() {
                bg = c.0;
            }
            fit = match d.GetPosition() {
                Ok(DWPOS_FIT) => Fit::Contain,
                Ok(DWPOS_STRETCH) => Fit::Stretch,
                Ok(DWPOS_SPAN) => Fit::Span,
                Ok(DWPOS_CENTER) | Ok(DWPOS_TILE) => Fit::Center,
                _ => Fit::Cover,
            };
            for i in 0..d.GetMonitorDevicePathCount().unwrap_or(0) {
                let Ok(id) = d.GetMonitorDevicePathAt(i) else { continue };
                let same = d.GetMonitorRECT(PCWSTR(id.0)).is_ok_and(|r| r.left == screen.left && r.top == screen.top);
                if same {
                    if let Ok(p) = d.GetWallpaper(PCWSTR(id.0)) {
                        path = take(p);
                    }
                }
                CoTaskMemFree(Some(id.0 as *const _));
            }
        }
        if path.is_empty() {
            let mut buf = [0u16; 520];
            let _ = SystemParametersInfoW(
                SPI_GETDESKWALLPAPER,
                buf.len() as u32,
                Some(buf.as_mut_ptr() as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
            path = from_buf(&buf);
        }
    }
    let solid = || {
        let c = crate::gfx::Rgba(bg as u8, (bg >> 8) as u8, (bg >> 16) as u8, 1.0);
        Backdrop::plain(w, h, c)
    };
    if path.is_empty() {
        return solid();
    }
    // Asil dosya silinmis ya da okunamiyorsa Windows'un sakladigi kopya kullanilir.
    let copy = std::env::var("APPDATA").unwrap_or_default() + "\\Microsoft\\Windows\\Themes\\TranscodedWallpaper";
    let load = |path: &str| unsafe {
        let f = factory().ok()?;
        let d = f
            .CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame: IWICBitmapSource = d.GetFrame(0).ok()?.cast().ok()?;
        let c = Backdrop::CELL;
        if fit == Fit::Span {
            let m = |i| GetSystemMetrics(i);
            let (vx, vy, vw, vh) = (m(SM_XVIRTUALSCREEN), m(SM_YVIRTUALSCREEN), m(SM_CXVIRTUALSCREEN), m(SM_CYVIRTUALSCREEN));
            let cell = |v: i32| (v.max(0) as u32 / c) as i32;
            let all = fill(&f, &frame, cell(vw).max(1) as u32, cell(vh).max(1) as u32, c as f32, fit, bg)?;
            let (w, h) = ((w / c).clamp(1, all.width()), (h / c).clamp(1, all.height()));
            let x = cell(screen.left - vx).min((all.width() - w) as i32);
            let y = cell(screen.top - vy).min((all.height() - h) as i32);
            return all.clone_rect(tiny_skia::IntRect::from_xywh(x, y, w, h)?);
        }
        fill(&f, &frame, (w / c).max(1), (h / c).max(1), c as f32, fit, bg)
    };
    load(&path).or_else(|| load(&copy)).map_or_else(solid, Backdrop::new)
}

fn bits(hbm: HBITMAP) -> Option<(Vec<u8>, u32, u32)> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(hbm.into(), size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
            return None;
        }
        let mut bi = BITMAPINFO {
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
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let n = GetDIBits(dc, hbm, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        (n > 0).then_some((buf, w as u32, h as u32))
    }
}

/// Alfa kanalini duzeltir ve renkleri alfa ile carpar (zaten carpilmissa dokunmaz).
/// Resim bombossa false: baska kaynaktan denensin.
fn premultiply(px: &mut [u8]) -> bool {
    if px.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0) {
        return false;
    }
    if px.chunks_exact(4).all(|p| p[3] == 0) {
        px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        return true;
    }
    if px.chunks_exact(4).all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]) {
        return true;
    }
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        for c in &mut p[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
    true
}

/// Dosyanin kucuk resmi (fotograf, video, belge); yoksa turunun simgesi.
pub fn thumb(path: &str, size: u32) -> Option<Pixmap> {
    shell_image(path, size, &[SIIGBF_RESIZETOFIT, SIIGBF_ICONONLY])
}

fn from_shell(target: &str, size: u32) -> Option<Pixmap> {
    let get = |n| shell_image(target, n, &[SIIGBF_ICONONLY, SIIGBF_RESIZETOFIT]);
    let p = get(size)?;
    if !framed(&p) {
        return Some(p);
    }
    // Simgenin buyugu yok: kabuk onu ince bir cerceveye oturtmus. Kendi boyunu al, cizerken buyur.
    [48, 32, 24, 16].into_iter().filter(|n| *n < size).find_map(|n| get(n).filter(|p| !framed(p))).or(Some(p))
}

/// Kabuk, istenenden kucuk simgeyi yari saydam ince bir cercevenin ortasina koyar.
fn framed(p: &Pixmap) -> bool {
    let (w, h) = (p.width() as usize, p.height() as usize);
    if w < 24 || h < 24 {
        return false;
    }
    let at = |x: usize, y: usize| &p.data()[(y * w + x) * 4..][..4];
    let edge = at(w / 2, 0);
    let line = |x, y| at(x, y) == edge;
    let clear = |x, y| at(x, y)[3] == 0;
    (1..=120).contains(&edge[3])
        && (4..w - 4).all(|x| line(x, 0) && line(x, h - 1) && clear(x, 3) && clear(x, h - 4))
        && (4..h - 4).all(|y| line(0, y) && line(w - 1, y) && clear(3, y) && clear(w - 4, y))
}

fn shell_image(target: &str, size: u32, how: &[SIIGBF]) -> Option<Pixmap> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(target), None).ok()?;
        let s = SIZE { cx: size as i32, cy: size as i32 };
        let hbm = how.iter().find_map(|h| f.GetImage(s, *h).ok())?;
        let r = bits(hbm);
        let _ = DeleteObject(hbm.into());
        let (mut px, w, h) = r?;
        if !premultiply(&mut px) {
            return None;
        }
        pixmap(px, w, h)
    }
}

fn from_file(path: &str, index: i32, size: u32) -> Option<Pixmap> {
    unsafe {
        let mut name = [0u16; 260];
        let wide: Vec<u16> = path.encode_utf16().collect();
        if wide.len() >= 259 {
            return None;
        }
        name[..wide.len()].copy_from_slice(&wide);
        let mut icon = [HICON::default()];
        let n = PrivateExtractIconsW(&name, index, size as i32, size as i32, Some(&mut icon), None, 0);
        if n == 0 || n == u32::MAX || icon[0].is_invalid() {
            return None;
        }
        let r = from_handle(icon[0]);
        let _ = DestroyIcon(icon[0]);
        r
    }
}

fn from_handle(icon: HICON) -> Option<Pixmap> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let r = bits(info.hbmColor);
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        let (mut px, w, h) = r?;
        if !premultiply(&mut px) {
            return None;
        }
        pixmap(px, w, h)
    }
}

/// Acik bir pencerenin tasidigi simge (`HICON`); pencerenin sahibi onu silmis olabilir.
pub fn window_icon(icon: isize) -> Option<Pixmap> {
    from_handle(HICON(icon as *mut _))
}

/// Exe'nin icinde simge var mi?
pub fn has_icon(path: &str) -> bool {
    let mut name = [0u16; 260];
    let wide: Vec<u16> = path.encode_utf16().collect();
    if wide.len() >= 259 {
        return true;
    }
    name[..wide.len()].copy_from_slice(&wide);
    unsafe { PrivateExtractIconsW(&name, 0, 0, 0, None, None, 0) != 0 }
}

pub fn expand(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut buf = [0u16; 1024];
    unsafe { ExpandEnvironmentStringsW(&HSTRING::from(s), Some(&mut buf)) };
    from_buf(&buf)
}

/// .lnk dosyasinin icindekiler.
#[derive(Default, Debug)]
pub struct Link {
    pub path: String,
    pub args: String,
    pub icon: String,
    pub icon_index: i32,
    pub app_id: String,
}

pub fn read_link(path: &str) -> Option<Link> {
    use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
    use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
        let mut out = Link::default();
        let mut buf = [0u16; 1024];
        if l.GetPath(&mut buf, std::ptr::null_mut(), 0).is_ok() {
            out.path = expand(&from_buf(&buf));
        }
        buf.fill(0);
        if l.GetArguments(&mut buf).is_ok() {
            out.args = from_buf(&buf);
        }
        buf.fill(0);
        if l.GetIconLocation(&mut buf, &mut out.icon_index).is_ok() {
            out.icon = expand(&from_buf(&buf));
        }
        if let Ok(v) = l.cast::<IPropertyStore>().and_then(|s| s.GetValue(&PKEY_AppUserModel_ID)) {
            out.app_id = v.to_string();
        }
        Some(out)
    }
}

/// Uygulama simgesi. `target`: .lnk, .exe, klasor ya da shell:AppsFolder\...
pub fn icon(target: &str, size: u32) -> Option<Pixmap> {
    if target.to_lowercase().ends_with(".lnk") {
        // Kisayolun kendi simgesini istersek kosesinde ok cikabiliyor; asil kaynaga git.
        if let Some(l) = read_link(target) {
            if !l.icon.is_empty() {
                if let Some(p) = from_file(&l.icon, l.icon_index, size) {
                    return Some(p);
                }
            }
            if !l.path.is_empty() {
                if let Some(p) = from_shell(&l.path, size) {
                    return Some(p);
                }
            }
        }
    }
    from_shell(target, size).or_else(|| from_file(target, 0, size))
}

/// Kabuk ogesinin gorunen adi ("Hesap Makinesi").
/// Uygulama listesindeki ogenin gosterdigi exe ve parametreleri; magaza uygulamasinda bostur.
pub fn shell_link(target: &str) -> Link {
    use windows::Win32::Storage::EnhancedStorage::{PKEY_Link_Arguments, PKEY_Link_TargetParsingPath};
    unsafe {
        let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(target), None) else { return Link::default() };
        let get = |k| i.GetString(k).map(take).unwrap_or_default();
        Link { path: get(&PKEY_Link_TargetParsingPath), args: get(&PKEY_Link_Arguments), ..Default::default() }
    }
}

pub fn display_name(target: &str) -> Option<String> {
    unsafe {
        let i: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(target), None).ok()?;
        i.GetDisplayName(SIGDN_NORMALDISPLAY).ok().map(take).filter(|s| !s.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simgenin_bos_payi_atilir() {
        let mut p = Pixmap::new(48, 48).unwrap();
        for (n, c) in p.data_mut().chunks_exact_mut(4).enumerate() {
            if (6..42).contains(&(n % 48)) && (10..38).contains(&(n / 48)) {
                c.copy_from_slice(&[9, 9, 9, 255]);
            }
        }
        let t = trimmed(p);
        assert_eq!((t.width(), t.height()), (36, 36));
        let solid = |y: usize| t.data()[(y * 36 + 18) * 4 + 3] == 255;
        assert!(!solid(1) && solid(18) && !solid(34), "yatik simge ortada kalir");
        let full = Pixmap::from_vec(vec![255; 32 * 32 * 4], IntSize::from_wh(32, 32).unwrap()).unwrap();
        assert_eq!(trimmed(full).width(), 32);
    }

    #[test]
    fn cerceveli_simge_taninir() {
        let make = |f: &dyn Fn(u32, u32) -> [u8; 4]| {
            let mut p = Pixmap::new(64, 64).unwrap();
            for (n, c) in p.data_mut().chunks_exact_mut(4).enumerate() {
                c.copy_from_slice(&f(n as u32 % 64, n as u32 / 64));
            }
            p
        };
        let small = |x: u32, y: u32| (16..48).contains(&x) && (16..48).contains(&y);
        let ring = |x: u32, y: u32| x == 0 || y == 0 || x == 63 || y == 63;
        assert!(framed(&make(&|x, y| if ring(x, y) { [32, 32, 32, 51] } else if small(x, y) { [9, 9, 9, 255] } else { [0; 4] })));
        // Kendi zemini olan, bos kenarli ve kenari dolu simgeler oldugu gibi kalir.
        assert!(!framed(&make(&|_, _| [40, 40, 40, 255])));
        assert!(!framed(&make(&|x, y| if small(x, y) { [9, 9, 9, 255] } else { [0; 4] })));
        assert!(!framed(&make(&|x, y| if ring(x, y) { [3, 2, 1, 4] } else { [40, 40, 40, 255] })));
    }
}
