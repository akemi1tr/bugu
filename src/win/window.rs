//! Saydam pencere: icerik bizim bellegimizde cizilir, Windows onu ekran kartinda birlestirir.

use crate::gfx::{Backdrop, Canvas, GlassCache};
use crate::state::{Ctx, Panel};
use crate::text::Text;
use std::time::{Duration, Instant};
use crate::ui::{widgets, Appear, Surface};
use std::cell::RefCell;
use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Pencere yordami is yapmaz, yalnizca olayi siraya koyar. Boylece menu acikken gelen
/// olaylar programin durumuna ic ice giremez.
#[derive(Clone, Copy)]
pub struct Event {
    pub hwnd: HWND,
    pub msg: u32,
    pub w: usize,
    pub l: isize,
}

thread_local! {
    static QUEUE: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

pub fn push(e: Event) {
    QUEUE.with_borrow_mut(|q| {
        // Ust uste binen fare hareketlerinin yalnizca sonuncusu onemli.
        if e.msg == WM_MOUSEMOVE {
            if let Some(l) = q.last_mut() {
                if l.msg == WM_MOUSEMOVE && l.hwnd == e.hwnd {
                    *l = e;
                    return;
                }
            }
        }
        q.push(e);
    });
}

/// Islenmeyi bekleyen olay var mi? Windows bazi olaylari cizim sirasinda da iletebilir.
pub fn pending() -> bool {
    QUEUE.with_borrow(|q| !q.is_empty())
}

pub fn events() -> Vec<Event> {
    QUEUE.with_borrow_mut(std::mem::take)
}

/// Fare dock'un ayracinda: yukari asagi ok gosterilir.
pub static SIZE_CURSOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn size_cursor(on: bool) {
    if SIZE_CURSOR.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        unsafe { SetCursor(LoadCursorW(None, if on { IDC_SIZENS } else { IDC_ARROW }).ok()) };
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ev = Event { hwnd, msg, w: wp.0, l: lp.0 };
    match msg {
        WM_MOUSEACTIVATE => {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            LRESULT(if ex & WS_EX_NOACTIVATE.0 != 0 { MA_NOACTIVATE } else { MA_ACTIVATE } as isize)
        }
        // Oturum kapaniyor: siraya koyacak vakit yok, cubugu hemen geri getir.
        WM_ENDSESSION => {
            if wp.0 != 0 {
                super::taskbar::restore();
                super::game::restore();
                super::pointer::restore();
            }
            LRESULT(0)
        }
        WM_SETCURSOR if SIZE_CURSOR.load(std::sync::atomic::Ordering::Relaxed) => {
            SetCursor(LoadCursorW(None, IDC_SIZENS).ok());
            LRESULT(1)
        }
        WM_CLOSE => {
            push(ev);
            LRESULT(0)
        }
        // Gizli merkez penceresi (saydam degildir) Alt+F4 ile kapanmaz; o tus baska programa niyetlidir.
        WM_SYSKEYDOWN if wp.0 == VK_F4 && GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 == 0 => LRESULT(0),
        WM_SYSCHAR | WM_SYSKEYDOWN if wp.0 != VK_F4 => LRESULT(0),
        _ => {
            if msg != WM_PAINT && msg != WM_NCHITTEST && msg != WM_SETCURSOR {
                push(ev);
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

const VK_F4: usize = 0x73;

pub fn register_class() {
    unsafe {
        let c = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(GetModuleHandleW(None).unwrap_or_default().into()), windows::core::PCWSTR(1 as *const u16)).unwrap_or_default(),
            lpszClassName: w!("BuguPencere"),
            ..Default::default()
        };
        RegisterClassExW(&c);
    }
}

/// `at`: duracagi ekranin kosesi. Baska olcekli ekrandan tasinirsa Windows olcek degisti sanir.
pub fn create(ex: WINDOW_EX_STYLE, at: (i32, i32)) -> windows::core::Result<HWND> {
    unsafe {
        CreateWindowExW(
            ex,
            w!("BuguPencere"),
            w!("Buğu"),
            WS_POPUP,
            at.0,
            at.1,
            0,
            0,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )
    }
}

/// Windows'un dogrudan okuyabildigi piksel tamponu.
pub struct Dib {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    pub bits: *mut u8,
    pub w: u32,
    pub h: u32,
}

impl Dib {
    pub fn new(w: u32, h: u32) -> Option<Self> {
        unsafe {
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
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
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// `all` icinde hep ustte duranlarin en arkadaki. Onun arkasina konan pencere de ustte kalir.
pub fn lowest(all: &[HWND]) -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let (all, last) = &mut *(l.0 as *mut (&[HWND], Option<HWND>));
        if all.contains(&h) && GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 {
            *last = Some(h);
        }
        true.into()
    }
    // Windows pencereleri onden arkaya sayar.
    let mut v: (&[HWND], Option<HWND>) = (all, None);
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v.1
}

/// Alttaki ve ustteki parcalar bu kadar uzaktan suzulur.
const FROM_LOW: f32 = 70.0;
const FROM_TOP: f32 = -50.0;

pub struct Win {
    pub hwnd: HWND,
    pub surf: Box<dyn Surface>,
    pub panel: Option<Panel>,
    /// Durdugu ekranin sirasi; 0 = ana ekran
    pub scr: usize,
    /// Acildigi ekran; oyun yuzunden baska ekrana gecen kutu oyun bitince buraya doner
    pub base: usize,
    /// Ekranin altinda duran parca (dock)
    pub low: bool,
    pub dirty: bool,
    /// Yalnizca camin arkasi degisti
    pub relit: bool,
    /// Widget'in ustunde bir pencere var: canli okumaya degmez, son hali ya da duvar kagidi yeter.
    pub covered: bool,
    /// Tek bir pencere tamamini ortuyor: cizmenin anlami yok.
    pub buried: bool,
    /// Cam en son ne zaman ve ne zamandan beri araliksiz yenileniyor?
    lit: (Instant, Instant),
    /// Not kutusu gibi serbest pencere.
    pub floating: bool,
    /// Dock'un ustundeki pencere onizleme karti.
    pub card: bool,
    /// Sag tik menusu
    pub menu: bool,
    /// Masaustu widget'i; butun pencerelerin altinda durur.
    pub widget: Option<widgets::Kind>,
    /// "Masaustunu goster" sirasinda gecici olarak one alindi
    pub raised: bool,
    on_top: bool,
    /// Acilis ve kapanis hareketi; yeniden cizim gerektirmez, Windows pencereyi kaydirir.
    life: Appear,
    pub tracking: bool,
    pub pressed: bool,
    /// Basilan sey (`Surface::under`); baska yerde birakilirsa tiklama sayilmaz.
    pub held: u64,
    /// Klavyeyle gelinen yer (`Surface::spots` sirasi) ve farenin o anki yeri
    pub focus: Option<usize>,
    pub mouse: (i32, i32),
    /// Dokunmatik yuzey tekerlegi kucuk parcalar halinde yollar; tam adim olana kadar birikir.
    pub wheel: i32,
    /// Emoji iki parca gelir; ilki burada bekler.
    pub high: u32,
    /// Ekrandaki sol ust kose, fiziksel piksel.
    pub pos: (i32, i32),
    /// Panel acilmadan once arkasinda duran ekran; cam onu kirar
    pub behind: Option<Backdrop>,
    dib: Option<Dib>,
    cache: GlassCache,
    shown: bool,
    /// Bilerek gizlendi: geri cagrilana kadar cizilmez, cizim onu ekrana getirmez.
    pub away: bool,
}

impl Win {
    pub fn new(surf: Box<dyn Surface>, panel: Option<Panel>, ctx: &Ctx, at: (i32, i32)) -> windows::core::Result<Self> {
        let floating = surf.floating(ctx);
        let widget = surf.widget();
        let mut ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW;
        if floating != Some(false) && widget.is_none() {
            ex |= WS_EX_TOPMOST;
        }
        let menu = surf.menu();
        if panel.is_none() && floating.is_none() && !menu {
            // Dock'a basmak calistigin pencerenin odagini calmasin.
            ex |= WS_EX_NOACTIVATE;
        }
        if surf.passive() {
            ex |= WS_EX_TRANSPARENT;
        }
        let b = surf.bounds(ctx);
        let life = Appear::new(match panel {
            None if menu => 6.0,
            // Baslat menusu dock'tan yukari cikar.
            Some(Panel::Start) => 20.0,
            Some(_) if ctx.low => 14.0,
            Some(_) => -14.0,
            None if floating.is_some() || widget.is_some() => -14.0,
            // Dock alttan, ust bar ve ada ustten gelir.
            None if b.y > ctx.screen.1 / 2.0 => FROM_LOW,
            None => FROM_TOP,
        });
        let hwnd = create(ex, at)?;
        if let Some(d) = surf.takes_files() {
            super::shelf::accept(hwnd, d);
        }
        Ok(Self {
            life,
            hwnd,
            surf,
            panel,
            scr: 0,
            base: 0,
            low: widget.is_none() && b.y > ctx.screen.1 / 2.0,
            dirty: true,
            relit: false,
            covered: widget.is_some(),
            buried: false,
            lit: (Instant::now(), Instant::now()),
            on_top: floating != Some(false),
            floating: floating.is_some(),
            card: false,
            menu,
            widget,
            raised: false,
            tracking: false,
            pressed: false,
            held: 0,
            focus: None,
            mouse: (i32::MIN, 0),
            wheel: 0,
            high: 0,
            pos: (0, 0),
            behind: None,
            dib: None,
            cache: GlassCache::default(),
            shown: false,
            away: false,
        })
    }

    pub fn card(surf: Box<dyn Surface>, ctx: &Ctx, at: (i32, i32)) -> windows::core::Result<Self> {
        let mut w = Self::new(surf, None, ctx, at)?;
        w.card = true;
        w.life = Appear::new(12.0);
        Ok(w)
    }

    pub fn raised(&self) -> bool {
        self.raised
    }

    /// Ekranin ustunde duran parca mi (serit, bar, uygulama adi)?
    pub fn bare(&self) -> bool {
        !self.low && !self.card && !self.menu && !self.floating && self.panel.is_none() && self.widget.is_none()
    }

    /// Acilis/kapanis hareketinin su anki hali: gorunurluk ve dikey kayma (piksel).
    pub fn pose(&self, ctx: &Ctx) -> (f32, i32) {
        (self.life.alpha(), (self.life.slide() * ctx.scale).round() as i32)
    }

    /// Camin ekranda kapladigi yer: canli goruntusu okunacak alan. Gorunmuyorsa, cam yoksa ya da
    /// baska pencerelerin altinda duruyorsa yoktur.
    pub fn glass(&self) -> Option<RECT> {
        if self.away || !self.shown || self.covered || self.widget.is_none() && !self.on_top || self.life.closing() {
            return None;
        }
        let a = self.cache.area?;
        let (w, h) = self.dib.as_ref().map(|d| (d.w as f32, d.h as f32))?;
        let r = RECT {
            left: self.pos.0 + a[0].clamp(0.0, w) as i32,
            top: self.pos.1 + a[1].clamp(0.0, h) as i32,
            right: self.pos.0 + a[2].clamp(0.0, w).ceil() as i32,
            bottom: self.pos.1 + a[3].clamp(0.0, h).ceil() as i32,
        };
        (r.right - r.left > 8 && r.bottom - r.top > 8).then_some(r)
    }

    /// Arkadan okunan goruntude pencerenin kendisi mi var? `at`: goruntunun ekrandaki kosesi.
    pub fn mirrored(&self, shot: &tiny_skia::Pixmap, cell: u32, at: (i32, i32)) -> bool {
        let Some(d) = self.dib.as_ref().filter(|_| self.shown) else { return false };
        let px = unsafe { std::slice::from_raw_parts(d.bits, (d.w * d.h * 4) as usize) };
        super::lens::mirrored(px, (d.w as usize, d.h as usize), shot, cell, (self.pos.0 - at.0, self.pos.1 - at.1))
    }

    /// Animasyonu ilerletir, gerekiyorsa cizer. Hareket suruyorsa true.
    pub fn frame(&mut self, ctx: &Ctx, screen: (i32, i32), text: &mut Text, dt: f32) -> bool {
        // Gomulu widget'in degisikligi birikir, ustu acilinca cizilir.
        if self.away || self.buried && self.shown {
            return false;
        }
        let mut moving = self.surf.tick(ctx, dt);
        self.dirty |= moving;
        let mut place = self.life.tick(ctx, dt);
        moving |= place;
        let (alpha, dy) = (self.life.alpha(), self.life.slide());
        if self.dirty && self.floating {
            // Kutudaki igneye basildiysa ustte durma ozelligini degistir.
            let top = self.surf.floating(ctx) == Some(true);
            if top != self.on_top {
                self.on_top = top;
                unsafe {
                    let z = if top { HWND_TOPMOST } else { HWND_NOTOPMOST };
                    let _ = SetWindowPos(self.hwnd, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
        }
        if self.relit && !self.dirty && self.lit.0.elapsed() < self.pace() {
            // Arkada video oynuyor: siradaki kareyi bekle, bosuna yeniden kirma.
            moving = true;
        } else if std::mem::take(&mut self.relit) && !self.dirty {
            let now = Instant::now();
            if now - self.lit.0 > Duration::from_millis(200) {
                self.lit.1 = now;
            }
            self.lit.0 = now;
            if self.relight(ctx, text) {
                place = true;
                if self.cache.restless {
                    (self.relit, moving) = (true, true);
                }
            } else {
                self.dirty = true;
            }
        }
        if self.dirty {
            self.dirty = false;
            self.paint(ctx, screen, text);
            place = true;
            // Cizim sirasinda baslayan hareket de (ornegin kutunun boyu) devam etsin.
            moving |= self.surf.tick(ctx, 0.0);
            if self.cache.restless {
                (self.relit, moving) = (true, true);
            }
        }
        if place {
            self.present(alpha, (dy * ctx.scale).round() as i32);
        }
        moving
    }

    /// Cam en sik ne arayla yenilensin? Ilk anda hizli tepki verir, suren harekette saniyede otuz yeter.
    fn pace(&self) -> Duration {
        Duration::from_millis(if self.lit.0 - self.lit.1 > Duration::from_millis(1200) { 31 } else { 12 })
    }

    /// Pencere yerinde ve ayni boydaysa yalnizca cami yeniler.
    fn relight(&mut self, ctx: &Ctx, text: &mut Text) -> bool {
        let b = self.surf.bounds(ctx);
        let (w, h) = ((b.w * ctx.scale).ceil().max(1.0) as u32, (b.h * ctx.scale).ceil().max(1.0) as u32);
        let local = ((b.x * ctx.scale).round(), (b.y * ctx.scale).round());
        // Klavyeyle secili yerin cercevesi de hazir katmandadir.
        let Some(d) = self.dib.as_mut().filter(|d| (d.w, d.h) == (w, h)) else { return false };
        let px = unsafe { std::slice::from_raw_parts_mut(d.bits, (w * h * 4) as usize) };
        Canvas::new(px, w, h, ctx.scale, local, text, &mut self.cache).is_some_and(|c| c.relight(&ctx.back))
    }

    fn paint(&mut self, ctx: &Ctx, screen: (i32, i32), text: &mut Text) {
        let b = self.surf.bounds(ctx);
        let (w, h) = ((b.w * ctx.scale).ceil().max(1.0) as u32, (b.h * ctx.scale).ceil().max(1.0) as u32);
        let local = ((b.x * ctx.scale).round(), (b.y * ctx.scale).round());
        self.pos = (screen.0 + local.0 as i32, screen.1 + local.1 as i32);
        if self.dib.as_ref().is_none_or(|d| (d.w, d.h) != (w, h)) {
            self.dib = Dib::new(w, h);
        }
        self.cache.area = None;
        let Some(d) = &mut self.dib else { return };
        let px = unsafe { std::slice::from_raw_parts_mut(d.bits, (w * h * 4) as usize) };
        if let Some(mut c) = Canvas::new(px, w, h, ctx.scale, local, text, &mut self.cache) {
            self.surf.paint(ctx, &mut c);
            if let Some(s) = self.focus.and_then(|n| self.surf.spots(ctx).get(n).copied()) {
                c.outline(s.at.inset(-1.5), 14.0_f32.min(s.at.h / 2.0 + 1.5), 2.0, ctx.cfg.accent);
            }
        }
    }

    fn present(&mut self, alpha: f32, dy: i32) {
        let Some(d) = &self.dib else { return };
        unsafe {
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: (alpha * 255.0).round() as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
                ..Default::default()
            };
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x: self.pos.0, y: self.pos.1 + dy }),
                Some(&SIZE { cx: d.w as i32, cy: d.h as i32 }),
                Some(d.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            if !self.shown {
                self.shown = true;
                if self.widget.is_some() && !self.raised {
                    // ShowWindow pencereyi one getirebilir: widget en altta acilsin, acik panelin ustune binmesin.
                    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                    let _ = SetWindowPos(self.hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, flags | SWP_SHOWWINDOW);
                    let _ = SetWindowPos(self.hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, flags);
                } else {
                    let _ = ShowWindow(self.hwnd, if self.panel.is_some() || self.menu { SW_SHOW } else { SW_SHOWNOACTIVATE });
                }
            }
        }
    }

    /// "Masaustunu goster" (Win+D) masaustunu pencerelerin onune alir; widget'lar altinda kalmasin.
    /// `after`: bizim ustte duran pencerelerin en alttaki; widget onun da altinda kalir, adayi ortmez.
    pub fn raise(&mut self, on: bool, after: Option<HWND>) {
        if self.widget.is_none() || self.raised == on {
            return;
        }
        self.raised = on;
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            if on {
                let _ = SetWindowPos(self.hwnd, Some(after.unwrap_or(HWND_TOPMOST)), 0, 0, 0, 0, flags);
            } else {
                let _ = SetWindowPos(self.hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
                let _ = SetWindowPos(self.hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, flags);
            }
        }
    }

    pub fn close(&mut self) {
        if !self.life.closing() {
            self.life.close();
        }
    }
    pub fn closing(&self) -> bool {
        self.life.closing()
    }
    pub fn closed(&self) -> bool {
        self.life.closed()
    }

    /// Baska ekrana gecer; orada yeniden suzulerek gelir.
    pub fn go(&mut self, scr: usize) {
        if scr != self.scr {
            self.set_visible(false);
            self.scr = scr;
        }
    }

    /// Durum cubugu ustten alta ya da alttan uste gecti: yeni yerinde suzulerek belirir.
    pub fn resettle(&mut self, low: bool) {
        self.life = Appear::new(if low { FROM_LOW } else { FROM_TOP });
        self.dirty = true;
    }

    /// Degistiyse true.
    pub fn set_visible(&mut self, on: bool) -> bool {
        if self.away != on {
            return false;
        }
        self.away = !on;
        if on {
            // Oyundan donunce parcalar yine suzulerek gelir. Pencereyi ilk cizim gosterir.
            let from = self.life.from();
            self.life = Appear::new(from);
            self.dirty = true;
        } else if std::mem::take(&mut self.shown) {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        true
    }
}

impl Drop for Win {
    fn drop(&mut self) {
        unsafe {
            if self.surf.takes_files().is_some() {
                super::shelf::refuse(self.hwnd);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gorunmeyen pencerelerle: one alinan widget adanin arkasinda, siradan pencerelerin onunde kalir.
    #[test]
    fn one_alinan_widget_adayi_ortmez() {
        register_class();
        let make = |ex| create(ex, (0, 0)).unwrap();
        let (strip, island, widget) = (make(WS_EX_TOPMOST), make(WS_EX_TOPMOST), make(WS_EX_TOOLWINDOW));
        let all = [island, strip, widget];
        assert_eq!(lowest(&[widget]), None);
        let after = lowest(&all).unwrap();
        unsafe {
            SetWindowPos(widget, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE).unwrap();
            assert!(GetWindowLongPtrW(widget, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0, "masaustunun onunde");
            assert_eq!(lowest(&all), Some(widget), "ikisinin de arkasinda");
            all.iter().for_each(|h| drop(DestroyWindow(*h)));
        }
    }
}
