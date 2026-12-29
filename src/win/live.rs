//! Hareketli arka plan. `bugu.exe --video dosya pid` olarak ayri bir islemde calisir: video acikken bile
//! Buğu'nun kendisi hafif kalir, video cokerse Buğu etkilenmez. Goruntuyu Windows'un kendi oynaticisi
//! ekran kartiyla cozer. Ustu kapali ekranda durur; Buğu kapaninca bu islem de kapanir.

use super::util::Process;
use std::cell::RefCell;
use windows::core::{implement, w, BSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{INFINITE, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Buğu'dan gelen: hangi ekranlar oynasin (bit bit, ekranin sol ust kosesine gore siralanmaz; sira Windows'undur)
const M_PLAY: u32 = WM_APP + 1;
/// Oynaticidan: w = olay, l = ekran sirasi
const M_EVENT: u32 = WM_APP + 2;
const CLASS: windows::core::PCWSTR = w!("BuguVideo");
const NAME: windows::core::PCWSTR = w!("BuguVideoMerkez");

struct Screen {
    hwnd: HWND,
    rect: RECT,
    engine: Option<IMFMediaEngine>,
    ready: bool,
}

thread_local! {
    static ALL: RefCell<(Vec<Screen>, usize)> = const { RefCell::new((Vec::new(), usize::MAX)) };
}

#[implement(IMFMediaEngineNotify)]
struct Notify {
    core: isize,
    n: usize,
}

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> windows::core::Result<()> {
        unsafe {
            let _ = PostMessageW(Some(HWND(self.core as *mut _)), M_EVENT, WPARAM(event as usize), LPARAM(self.n as isize));
        }
        Ok(())
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        M_PLAY => {
            ALL.with_borrow_mut(|a| a.1 = wp.0);
            update();
            LRESULT(0)
        }
        M_EVENT => {
            event(wp.0 as i32, lp.0 as usize);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_CLOSE if GetWindowTextLengthW(h) > 0 => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

/// Istenen ekranlari oynatir, digerlerini durdurur. Duran video islemci kullanmaz.
fn update() {
    ALL.with_borrow(|(v, on)| {
        for (n, s) in v.iter().enumerate() {
            let Some(e) = s.engine.as_ref().filter(|_| s.ready) else { continue };
            unsafe {
                let _ = if on >> n & 1 == 1 { e.Play() } else { e.Pause() };
            }
        }
    });
}

fn event(e: i32, n: usize) {
    if e == MF_MEDIA_ENGINE_EVENT_ERROR.0 {
        // Okunamayan video: Buğu soylesin.
        unsafe { PostQuitMessage(3) };
    }
    if e == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 {
        ALL.with_borrow(|(v, _)| v.get(n).map(cover));
    }
    if e == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 {
        ALL.with_borrow_mut(|(v, _)| {
            if let Some(s) = v.get_mut(n).filter(|s| !s.ready) {
                s.ready = true;
                unsafe {
                    let _ = ShowWindow(s.hwnd, SW_SHOWNOACTIVATE);
                }
            }
        });
        update();
    }
}

/// Video ekrani kenarda bosluk kalmadan doldursun; tasan kismi kesilir.
fn cover(s: &Screen) {
    use windows::core::Interface;
    let Some(e) = &s.engine else { return };
    let (mut w, mut h) = (0, 0);
    unsafe {
        let _ = e.GetNativeVideoSize(Some(&mut w), Some(&mut h));
        let Ok(x) = e.cast::<IMFMediaEngineEx>() else { return };
        let (sw, sh) = ((s.rect.right - s.rect.left) as f32, (s.rect.bottom - s.rect.top) as f32);
        if w == 0 || h == 0 {
            return;
        }
        let (video, screen) = (w as f32 / h as f32, sw / sh);
        let (cx, cy) = if video > screen { (screen / video, 1.0) } else { (1.0, video / screen) };
        let src = MFVideoNormalizedRect { left: (1.0 - cx) / 2.0, top: (1.0 - cy) / 2.0, right: (1.0 + cx) / 2.0, bottom: (1.0 + cy) / 2.0 };
        let dst = RECT { left: 0, top: 0, right: sw as i32, bottom: sh as i32 };
        let _ = x.UpdateVideoStream(Some(&src), Some(&dst), None);
    }
}

/// Masaustu simgeleriyle duvar kagidi arasindaki yer: (ana pencere, hemen altina girilecek pencere).
/// Windows 11 24H2'den beri simgeler ve duvar kagidi Progman'in icindedir.
fn host() -> Option<(HWND, Option<HWND>)> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None).ok()?;
        // Explorer'dan duvar kagidini ayri pencereye almasini ister.
        let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, None);
        if let Ok(icons) = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None) {
            if FindWindowExW(Some(progman), None, w!("WorkerW"), None).is_ok() {
                return Some((progman, Some(icons)));
            }
        }
        let mut last = None;
        while let Ok(p) = FindWindowExW(None, last, w!("WorkerW"), None) {
            if FindWindowExW(Some(p), None, w!("SHELLDLL_DefView"), None).is_ok() {
                // Simgelerin arkasindaki bos pencere bir sonrakidir.
                return FindWindowExW(None, Some(p), w!("WorkerW"), None).ok().map(|h| (h, None));
            }
            last = Some(p);
        }
        Some((progman, None))
    }
}

unsafe extern "system" fn each(_: HMONITOR, _: HDC, r: *mut RECT, data: LPARAM) -> windows::core::BOOL {
    (*(data.0 as *mut Vec<RECT>)).push(*r);
    true.into()
}

fn window(r: RECT, place: Option<(HWND, Option<HWND>)>) -> Option<HWND> {
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | if place.is_some() { WS_EX_LAYERED } else { WINDOW_EX_STYLE(0) };
        let h = CreateWindowExW(ex, CLASS, None, WS_POPUP, r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(inst.into()), None).ok()?;
        let flags = SWP_NOACTIVATE;
        match place {
            Some((parent, below)) => {
                let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
                let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
                SetWindowLongPtrW(h, GWL_STYLE, ((style & !WS_POPUP.0) | WS_CHILD.0) as isize);
                let _ = SetParent(h, Some(parent));
                // Artik yer, ana pencereye goredir.
                let mut p = [POINT { x: r.left, y: r.top }];
                MapWindowPoints(None, Some(parent), &mut p);
                let _ = SetWindowPos(h, Some(below.unwrap_or(HWND_TOP)), p[0].x, p[0].y, r.right - r.left, r.bottom - r.top, flags);
            }
            None => {
                let _ = SetWindowPos(h, Some(HWND_BOTTOM), r.left, r.top, r.right - r.left, r.bottom - r.top, flags);
            }
        }
        Some(h)
    }
}

fn engine(core: HWND, h: HWND, n: usize, path: &str) -> windows::core::Result<IMFMediaEngine> {
    unsafe {
        let f: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
        let mut a = None;
        MFCreateAttributes(&mut a, 2)?;
        let a = a.ok_or_else(windows::core::Error::empty)?;
        let call: IMFMediaEngineNotify = Notify { core: core.0 as isize, n }.into();
        a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &call)?;
        a.SetUINT64(&MF_MEDIA_ENGINE_PLAYBACK_HWND, h.0 as u64)?;
        let e = f.CreateInstance(MF_MEDIA_ENGINE_FORCEMUTE.0 as u32, &a)?;
        e.SetMuted(true)?;
        e.SetLoop(true)?;
        e.SetSource(&BSTR::from(path))?;
        Ok(e)
    }
}

/// `--video` ile acilan islem. 3: video okunamadi.
pub fn main(path: &str, pid: u32) -> i32 {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        close();
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if MFStartup(MF_VERSION, MFSTARTUP_FULL).is_err() {
            return 3;
        }
        let Ok(inst) = GetModuleHandleW(None) else { return 1 };
        let c = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassExW(&c);
        let Ok(core) = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, NAME, WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None) else { return 1 };
        let mut screens: Vec<RECT> = Vec::new();
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut screens as *mut _ as isize));
        let place = host();
        for (n, r) in screens.into_iter().enumerate() {
            let Some(h) = window(r, place) else { continue };
            let e = engine(core, h, n, path);
            if e.is_err() {
                return 3;
            }
            ALL.with_borrow_mut(|a| a.0.push(Screen { hwnd: h, rect: r, engine: e.ok(), ready: false }));
        }
        let boss = Process::open(pid, PROCESS_SYNCHRONIZE);
        let wait: Vec<HANDLE> = boss.iter().map(|p| p.0).collect();
        let mut code = 0;
        'run: loop {
            let r = MsgWaitForMultipleObjectsEx(Some(&wait), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            // Buğu kapandi.
            if !wait.is_empty() && r == WAIT_OBJECT_0 {
                break;
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    code = m.wParam.0 as i32;
                    break 'run;
                }
                DispatchMessageW(&m);
            }
        }
        for s in ALL.with_borrow_mut(|a| std::mem::take(&mut a.0)) {
            if let Some(e) = s.engine {
                let _ = e.Shutdown();
            }
            let _ = DestroyWindow(s.hwnd);
        }
        // Altta kalan duvar kagidi yeniden cizilsin.
        if let Some((h, _)) = place {
            let _ = RedrawWindow(Some(h), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
        }
        let _ = MFShutdown();
        code
    }
}

fn core() -> Option<HWND> {
    unsafe { FindWindowW(CLASS, NAME).ok() }
}

/// Calisan video varsa kapatir.
pub fn close() {
    if let Some(h) = core() {
        unsafe {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

/// Ekranlarin Windows'taki sirasi; `M_PLAY` bitleri buna goredir.
pub fn order() -> Vec<RECT> {
    let mut v: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

pub struct Video {
    child: std::process::Child,
    sent: usize,
    born: std::time::Instant,
}

impl Video {
    pub fn start(path: &str) -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        let child = std::process::Command::new(exe).args(["--video", path, &std::process::id().to_string()]).spawn().ok()?;
        Some(Self { child, sent: usize::MAX, born: std::time::Instant::now() })
    }
    /// `on`: hangi ekranlar oynasin. Pencere henuz acilmadiysa bir sonraki cagrida yeniden denenir.
    pub fn play(&mut self, on: usize) {
        if on == self.sent {
            return;
        }
        if let Some(h) = core() {
            unsafe {
                if PostMessageW(Some(h), M_PLAY, WPARAM(on), LPARAM(0)).is_ok() {
                    self.sent = on;
                }
            }
        }
    }
    /// Komut yerine ulasti ve ilk saniyeler sorunsuz gecti mi?
    pub fn settled(&self) -> bool {
        self.sent != usize::MAX && self.born.elapsed().as_secs() > 6
    }
    /// Kendiliginden kapandiysa cikis kodu
    pub fn ended(&mut self) -> Option<i32> {
        self.child.try_wait().ok().flatten().map(|s| s.code().unwrap_or(1))
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        close();
        for _ in 0..20 {
            if self.ended().is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
