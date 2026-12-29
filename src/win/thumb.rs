//! Pencerenin canli kucuk goruntusu. Goruntuyu Windows (DWM) ekran kartinda cizer;
//! bizim yaptigimiz yalnizca ona yer gostermek, bu yuzden islemciye yuku yoktur.

use super::window::create;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Thumb {
    /// Goruntusu alinan pencere
    pub id: isize,
    pub ratio: f32,
    /// Goruntunun asil boyu
    pub size: (i32, i32),
    /// Goruntunun durdugu, fareyi alttaki karta geciren kucuk pencere
    host: HWND,
    link: isize,
    last: Option<(RECT, u8)>,
}

impl Thumb {
    /// Goruntu alinamiyorsa (simge durumundaki bazi pencereler gibi) None; kart simge gosterir.
    pub fn new(id: isize, at: (i32, i32)) -> Option<Self> {
        unsafe {
            let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let mut t = Self { id, ratio: 1.5, size: (0, 0), host: create(ex, at).ok()?, link: 0, last: None };
            // Windows 11'de koseler yuvarlak olsun; Windows 10 bunu yok sayar.
            let (round, none) = (DWMWCP_ROUND, DWMWA_COLOR_NONE);
            let _ = DwmSetWindowAttribute(t.host, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
            let _ = DwmSetWindowAttribute(t.host, DWMWA_BORDER_COLOR, &none as *const _ as *const _, 4);
            t.link = DwmRegisterThumbnail(t.host, HWND(id as *mut _)).ok()?;
            let s = DwmQueryThumbnailSourceSize(t.link).ok()?;
            // Kucultulmus pencere bazen yalnizca baslik cubugu kadar gorunur.
            if s.cx < 100 || s.cy < 60 {
                return None;
            }
            t.size = (s.cx, s.cy);
            t.ratio = s.cx as f32 / s.cy as f32;
            Some(t)
        }
    }

    pub fn place(&mut self, r: RECT, alpha: u8) {
        if self.last == Some((r, alpha)) {
            return;
        }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        unsafe {
            if self.last.is_none_or(|l| (l.0.right - l.0.left, l.0.bottom - l.0.top) != (w, h)) {
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_SOURCECLIENTAREAONLY,
                    rcDestination: RECT { left: 0, top: 0, right: w, bottom: h },
                    fVisible: true.into(),
                    fSourceClientAreaOnly: false.into(),
                    ..Default::default()
                };
                let _ = DwmUpdateThumbnailProperties(self.link, &p);
            }
            if self.last.is_none_or(|l| l.1 != alpha) {
                let _ = SetLayeredWindowAttributes(self.host, COLORREF(0), alpha, LWA_ALPHA);
            }
            let _ = SetWindowPos(self.host, Some(HWND_TOPMOST), r.left, r.top, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        self.last = Some((r, alpha));
    }
}

impl Drop for Thumb {
    fn drop(&mut self) {
        unsafe {
            if self.link != 0 {
                let _ = DwmUnregisterThumbnail(self.link);
            }
            let _ = DestroyWindow(self.host);
        }
    }
}
