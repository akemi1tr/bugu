//! Acik pencereler ve dock'taki uygulamalar.

use super::image::{display_name, read_link};
use super::util::*;
use crate::config::Pin;
use crate::state::App;
use std::collections::HashMap;
use tiny_skia::Pixmap;
use std::sync::Arc;
use windows::core::{Interface, BOOL, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone)]
struct Info {
    pid: u32,
    key: String,
    name: String,
    target: String,
}

#[derive(Default)]
pub struct Tracker {
    known: HashMap<isize, Info>,
    order: Vec<String>,
    pub icons: HashMap<String, Arc<Pixmap>>,
    flashing: Vec<isize>,
}

pub fn class(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn pid(h: HWND) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut p)) };
    p
}

fn is_app_window(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return false;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let forced = ex & WS_EX_APPWINDOW.0 != 0;
        if ex & WS_EX_TOOLWINDOW.0 != 0 && !forced || ex & WS_EX_NOACTIVATE.0 != 0 && !forced {
            return false;
        }
        if !forced && GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
            return false;
        }
        // "Pelerinli" pencere: baska sanal masaustunde ya da arka planda uyuyan uygulama.
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        if cloaked != 0 {
            return false;
        }
        let mut t = [0u16; 4];
        if GetWindowTextW(h, &mut t) == 0 {
            return false;
        }
        !matches!(class(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow")
    }
}

/// Ustten alta dogru butun uygulama pencereleri.
pub fn windows() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let v = &mut *(l.0 as *mut Vec<HWND>);
        if is_app_window(h) {
            v.push(h);
        }
        true.into()
    }
    let mut v = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    let me = std::process::id();
    v.retain(|h| pid(*h) != me);
    v
}

fn window_app_id(h: HWND) -> Option<String> {
    unsafe {
        let s: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        Some(s.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string()).filter(|s| !s.is_empty())
    }
}

fn package_id(p: &Process) -> Option<String> {
    let mut b = [0u16; 256];
    let mut n = b.len() as u32;
    let r = unsafe { GetApplicationUserModelId(p.0, &mut n, Some(PWSTR(b.as_mut_ptr()))) };
    (r.0 == 0).then(|| from_buf(&b))
}

pub fn store_target(id: &str) -> String {
    format!("shell:AppsFolder\\{id}")
}

fn identify(h: HWND, pid: u32) -> Option<Info> {
    let process = Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION);
    let path = process.as_ref().and_then(|p| p.path()).unwrap_or_default();
    let exe = file_name(&path);
    let id = window_app_id(h);
    // Magaza uygulamalari ortak bir cerceve isleminin icinde durur; kimlikle ayirt edilir.
    if exe == "applicationframehost.exe" {
        let id = id?;
        let target = store_target(&id);
        let name = display_name(&target).unwrap_or_else(|| id.clone());
        return Some(Info { pid, key: id.to_lowercase(), name, target });
    }
    // Tarayicidan kurulan web uygulamalari kendi simgesiyle dursun.
    if let Some(id) = id.filter(|i| i.to_lowercase().contains("_crx_")) {
        let target = store_target(&id);
        if let Some(name) = display_name(&target) {
            return Some(Info { pid, key: id.to_lowercase(), name, target });
        }
    }
    if exe.is_empty() {
        return None;
    }
    // Paketli uygulamalar yalnizca bu klasorlerde durur; digerlerine bosuna sormayalim.
    let low = path.to_lowercase();
    let packaged = low.contains("\\windowsapps\\") || low.contains("\\systemapps\\");
    if let Some(id) = process.as_ref().filter(|_| packaged).and_then(package_id) {
        let target = store_target(&id);
        let name = display_name(&target).unwrap_or_else(|| pretty_name(&path));
        return Some(Info { pid, key: exe, name, target });
    }
    Some(Info { pid, name: pretty_name(&path), key: exe, target: path })
}

impl Tracker {
    fn info(&mut self, h: HWND) -> Option<Info> {
        let (k, p) = (h.0 as isize, pid(h));
        if let Some(i) = self.known.get(&k) {
            if i.pid == p {
                return Some(i.clone());
            }
        }
        let i = identify(h, p)?;
        self.known.insert(k, i.clone());
        Some(i)
    }

    pub fn flash(&mut self, h: isize) {
        if !self.flashing.contains(&h) {
            self.flashing.push(h);
        }
    }

    /// (dock uygulamalari, etkin uygulamanin anahtari)
    pub fn scan(&mut self, pins: &[Pin]) -> Vec<App> {
        let wins = windows();
        let front = unsafe { GetForegroundWindow() }.0 as isize;
        let alive: Vec<isize> = wins.iter().map(|h| h.0 as isize).collect();
        self.known.retain(|k, _| alive.contains(k));
        self.flashing.retain(|k| *k != front && alive.contains(k));

        let mut apps: Vec<App> = pins
            .iter()
            .map(|p| App {
                key: p.key.clone(),
                name: p.name.clone(),
                target: p.target.clone(),
                icon: self.icons.get(&p.key).cloned(),
                pinned: true,
                windows: Vec::new(),
                active: false,
                attention: false,
            })
            .collect();
        let mut running: Vec<App> = Vec::new();
        for h in wins {
            let Some(i) = self.info(h) else { continue };
            let id = h.0 as isize;
            let app = match apps.iter_mut().chain(running.iter_mut()).find(|a| a.key == i.key) {
                Some(a) => a,
                None => {
                    running.push(App {
                        icon: self.icons.get(&i.key).cloned(),
                        key: i.key,
                        name: i.name,
                        target: i.target,
                        pinned: false,
                        windows: Vec::new(),
                        active: false,
                        attention: false,
                    });
                    running.last_mut().unwrap()
                }
            };
            app.windows.push(id);
            app.active |= id == front;
            app.attention |= self.flashing.contains(&id);
        }
        // Pencereler one arkaya gectikce simgeler yer degistirmesin: ilk gorulme sirasi korunur.
        self.order.retain(|k| running.iter().any(|a| &a.key == k));
        for a in &running {
            if !self.order.contains(&a.key) {
                self.order.push(a.key.clone());
            }
        }
        running.sort_by_key(|a| self.order.iter().position(|k| *k == a.key));
        apps.extend(running);
        apps
    }
}

/// Ilk acilista Windows gorev cubugundaki sabitleri dock'a tasir.
pub fn import_pins() -> Vec<Pin> {
    let mut out: Vec<Pin> = Vec::new();
    let mut add = |name: &str, target: String, key: String| {
        if !key.is_empty() && !out.iter().any(|p| p.key == key) {
            out.push(Pin { name: name.into(), target, key });
        }
    };
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    add("Dosya Gezgini", format!("{win}\\explorer.exe"), "explorer.exe".into());
    if let Some(d) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(d).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar");
        let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            let path = f.to_string_lossy().to_string();
            if !path.to_lowercase().ends_with(".lnk") {
                continue;
            }
            let Some(l) = read_link(&path) else { continue };
            let name = f.file_stem().unwrap_or_default().to_string_lossy().to_string();
            add(&name, path, link_key(&l.path, &l.args, &l.app_id));
        }
    }
    out
}

/// Kisayolun acacagi pencerenin anahtari.
fn link_key(path: &str, args: &str, app_id: &str) -> String {
    // Discord ve benzerleri "Update.exe --processStart Discord.exe" ile acilir.
    if let Some(rest) = args.split("--processStart").nth(1) {
        let exe = rest.trim_start_matches([' ', '=']).split_whitespace().next().unwrap_or("").trim_matches('"');
        if exe.to_lowercase().ends_with(".exe") {
            return file_name(exe);
        }
    }
    if app_id.contains("_crx_") || args.contains("--app-id") && !app_id.is_empty() {
        return app_id.to_lowercase();
    }
    if app_id.eq_ignore_ascii_case("Microsoft.Windows.Explorer") {
        return "explorer.exe".into();
    }
    if path.to_lowercase().ends_with(".exe") {
        return file_name(path);
    }
    if !app_id.is_empty() {
        return app_id.to_lowercase();
    }
    file_name(path)
}

/// Pencereyi one getir. `front` etkinse ve tek pencereyse kucult.
pub fn activate(windows: &[isize]) {
    unsafe {
        let front = GetForegroundWindow().0 as isize;
        let h = match windows {
            [] => return,
            [only] if *only == front => {
                let _ = ShowWindowAsync(HWND(front as *mut _), SW_MINIMIZE);
                return;
            }
            // Zaten bu uygulamadayiz: en alttaki pencereye gec, boylece hepsi sirayla gezilir.
            w if w.contains(&front) => *w.last().unwrap(),
            w => w[0],
        };
        self::front(h);
    }
}

pub fn front(h: isize) {
    let h = HWND(h as *mut _);
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}

// ---- hep ustte ----

/// Bizim ustte tuttugumuz pencereler; program kapanirken eski hallerine doner.
static TOPS: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());

pub fn on_top(h: isize) -> bool {
    unsafe { GetWindowLongPtrW(HWND(h as *mut _), GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

/// Kisayolla ustte tutulabilir mi? Masaustu, bizim pencerelerimiz ve tam ekran oyunlar haric.
pub fn topable(h: HWND) -> bool {
    pid(h) != std::process::id() && is_app_window(h)
}

fn set_top(h: isize, on: bool, edge: u32) -> bool {
    let w = HWND(h as *mut _);
    unsafe {
        let z = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
        if SetWindowPos(w, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS).is_err() {
            return false;
        }
        // Hangi pencerenin ustte oldugu kenar renginden belli olsun (Windows 11).
        let _ = DwmSetWindowAttribute(w, DWMWA_BORDER_COLOR, &edge as *const _ as *const _, 4);
    }
    true
}

const NO_EDGE: u32 = 0xFFFF_FFFF;

/// Hicbiri ustte degilse hepsini ustte tutar, yoksa hepsini birakir. Yeni hali doner; olmadiysa None.
pub fn toggle_top(windows: &[isize], accent: crate::gfx::Rgba) -> Option<bool> {
    let on = !windows.iter().any(|h| on_top(*h));
    let edge = if on { accent.0 as u32 | (accent.1 as u32) << 8 | (accent.2 as u32) << 16 } else { NO_EDGE };
    let ok: Vec<isize> = windows.iter().copied().filter(|h| set_top(*h, on, edge)).collect();
    if let Ok(mut t) = TOPS.lock() {
        t.retain(|h| !windows.contains(h));
        if on {
            t.extend(&ok);
        }
    }
    (!ok.is_empty()).then_some(on)
}

pub fn drop_tops() {
    for h in TOPS.lock().map(|mut t| std::mem::take(&mut *t)).unwrap_or_default() {
        set_top(h, false, NO_EDGE);
    }
}

pub fn title(h: isize) -> String {
    let mut b = [0u16; 200];
    let n = unsafe { GetWindowTextW(HWND(h as *mut _), &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn close(windows: &[isize]) {
    for w in windows {
        unsafe {
            let _ = PostMessageW(Some(HWND(*w as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

/// Ondeki programin exe adi, kucuk harf. Okunamiyorsa None.
pub fn front_exe() -> Option<String> {
    process_path(pid(unsafe { GetForegroundWindow() })).map(|p| file_name(&p))
}

/// Kabuga ya da bize ait pencere: one gelmesi oyundan cikildigi anlamina gelmez.
fn neutral(h: HWND) -> bool {
    h.is_invalid()
        || h == unsafe { GetDesktopWindow() }
        || h == unsafe { GetShellWindow() }
        || pid(h) == std::process::id()
        || matches!(
            class(h).as_str(),
            // Son ikisi magaza kabugunun gorunmez tam ekran pencereleri (Baslat, arama) ve Alt+Tab.
            "#32769" | "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow"
        )
}

/// Bu ekrani kaplayan oyun ya da tam ekran video var mi? `big` onu hatirlar: baska ekrana
/// tiklayinca odak gider ama oyun yerinde durur.
pub fn fullscreen(screen: RECT, m: HMONITOR, big: &mut Option<isize>) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if covers(front, screen) {
        *big = Some(front.0 as isize);
        return true;
    }
    let elsewhere = neutral(front) || unsafe { MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST) } != m;
    *big = big.filter(|h| elsewhere && covers(HWND(*h as *mut _), screen));
    big.is_some()
}

/// Ondeki pencere bir ekrani butunuyle kapliyor mu?
pub fn front_full(list: &[RECT]) -> bool {
    let h = unsafe { GetForegroundWindow() };
    list.iter().any(|r| covers(h, *r))
}

fn covers(h: HWND, screen: RECT) -> bool {
    unsafe {
        if neutral(h) || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return false;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        let mut r = RECT::default();
        if cloaked != 0 || GetWindowRect(h, &mut r).is_err() {
            return false;
        }
        let covers = r.left <= screen.left && r.top <= screen.top && r.right >= screen.right && r.bottom >= screen.bottom;
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        // Kendi basligini cizen uygulamalar WS_CAPTION tasimayabilir ama kenarligi kalir;
        // gercek tam ekranda ikisi de kalkar.
        let framed = style & WS_CAPTION.0 == WS_CAPTION.0 || style & WS_THICKFRAME.0 != 0;
        let maximized = IsZoomed(h).as_bool() && framed;
        covers && !maximized
    }
}

/// Buyutulmemis ama ekranin ustune dayanmis buyuk pencere: elle bu boya getirilmis ya da
/// yarim ekrana yaslanmis. Ust bar onun basligini ve sekmelerini orterdi.
fn tall(r: RECT, screen: RECT) -> bool {
    let (w, h) = (screen.right - screen.left, screen.bottom - screen.top);
    let wide = r.right.min(screen.right) - r.left.max(screen.left);
    let high = r.bottom.min(screen.bottom) - r.top.max(screen.top);
    r.top <= screen.top + h / 90 && wide * 100 >= w * 45 && high * 100 >= h * 70
}

/// Her ekran icin: ustunu kaplayan buyuk uygulama var mi? Onunde kucuk pencere olsa da sayilir.
pub fn maximized(list: &[(RECT, HMONITOR)]) -> Vec<bool> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        // Once ucuz sorular: pencerelerin neredeyse hepsi burada elenir. Kenarligi olmayanlar
        // (ekran ustu gostergeler) uygulama penceresi degildir.
        let sized = || GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0 && !IsIconic(h).as_bool();
        if IsWindowVisible(h).as_bool() && (IsZoomed(h).as_bool() || sized()) && is_app_window(h) {
            (*(l.0 as *mut Vec<HWND>)).push(h);
        }
        true.into()
    }
    let mut v: Vec<HWND> = Vec::new();
    let mut out = vec![false; list.len()];
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
        for h in v.into_iter().filter(|h| pid(*h) != std::process::id()) {
            let m = MonitorFromWindow(h, MONITOR_DEFAULTTONULL);
            let mut r = RECT::default();
            if let Some(n) = list.iter().position(|s| s.1 == m) {
                out[n] |= GetWindowRect(h, &mut r).is_ok()
                    && if IsZoomed(h).as_bool() { r.top <= list[n].0.top } else { tall(r, list[n].0) };
            }
        }
    }
    out
}

/// Bagli ekranlar: once ana ekran, sonra soldan saga.
pub fn monitors() -> Vec<(RECT, HMONITOR)> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        (*(l.0 as *mut Vec<HMONITOR>)).push(m);
        true.into()
    }
    let mut v: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    let first = primary().1;
    let mut out: Vec<(RECT, HMONITOR)> =
        v.into_iter().map(|m| (area(m), m)).filter(|(r, _)| r.right > r.left && r.bottom > r.top).collect();
    out.sort_by_key(|(r, m)| (*m != first, r.left, r.top));
    out
}

fn area(m: HMONITOR) -> RECT {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(m, &mut i);
    }
    i.rcMonitor
}

pub fn primary() -> (RECT, HMONITOR) {
    let m = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
    (area(m), m)
}

#[allow(unused_imports)]
use Interface as _;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elle_buyutulen_pencere_buyuk_sayilir() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let (ana, sag) = (r(0, 0, 1920, 1080), r(1920, 129, 3840, 1209));
        assert!(tall(r(30, 0, 1920, 1010), ana));
        // Yarim ekrana yaslanmis
        assert!(tall(r(-7, 0, 967, 1017), ana));
        assert!(tall(r(1950, 129, 3840, 1139), sag));
        // Ortada duran, kucuk ya da ustten uzak pencereler bari kaldirmaz.
        assert!(!tall(r(30, 60, 1920, 1010), ana));
        assert!(!tall(r(200, 0, 900, 500), ana));
        assert!(!tall(r(0, 0, 400, 1010), ana));
        assert!(!tall(r(1950, 200, 3840, 1139), sag));
    }

    #[test]
    fn kisayol_dogru_pencereyle_eslesir() {
        let k = link_key;
        assert_eq!(k(r"C:\U\AppData\Local\Discord\Update.exe", "--processStart Discord.exe", "com.squirrel.Discord.Discord"), "discord.exe");
        assert_eq!(k(r"C:\P\Google\Chrome\Application\chrome.exe", "", "Chrome"), "chrome.exe");
        assert_eq!(k(r"C:\P\Google\Chrome\Application\chrome_proxy.exe", "--profile-directory=Default --app-id=abc", "Chrome._crx_abc"), "chrome._crx_abc");
        assert_eq!(k("", "", "Microsoft.Windows.Explorer"), "explorer.exe");
        assert_eq!(k("", "", "Microsoft.WindowsStore_8wekyb3d8bbwe!App"), "microsoft.windowsstore_8wekyb3d8bbwe!app");
        assert_eq!(k("", "", ""), "");
    }
}
