//! Acik pencereler ve dock'taki uygulamalar.

use super::image::{self, display_name, read_link};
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
    /// Bossa bu pencere tek basina yeniden acilamaz, dock'a da sabitlenmez.
    target: String,
    /// Exe'nin simgesi bu uygulamayi anlatmiyorsa pencerenin kendi simgesi (HICON)
    icon: isize,
    /// Adi ve simgesi pencereye bagli: her taramada yeniden bakilir.
    live: bool,
}

impl Info {
    fn new(pid: u32, key: String, name: String, target: String) -> Self {
        Self { pid, key, name, target, icon: 0, live: false }
    }
}

#[derive(Default)]
pub struct Tracker {
    known: HashMap<isize, Info>,
    order: Vec<String>,
    pub icons: HashMap<String, Arc<Pixmap>>,
    /// Simgesi pencereden alinan uygulamalar ve son istenen simge
    shots: HashMap<String, isize>,
    /// Sabitlenen dosya yerinde duruyor mu diye bir kez bakilan uygulamalar
    checked: Vec<String>,
    /// Guncellenince yeri degisen sabitler: (anahtar, yeni hedef)
    pub moved: Vec<(String, String)>,
    /// Yeni istenecek pencere simgeleri: (anahtar, HICON)
    pub fresh: Vec<(String, isize)>,
    flashing: Vec<isize>,
}

/// Exe adinda bulunamayan bir isaret; yalnizca acik pencereye bagli anahtarlarda gecer.
const LIVE: char = '|';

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

pub fn is_app_window(h: HWND) -> bool {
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

/// Baska programlarin arayuzunu de gosterebilen tarayicilar.
pub fn browser(exe: &str) -> bool {
    matches!(exe, "firefox.exe" | "msedge.exe" | "chrome.exe" | "brave.exe" | "vivaldi.exe" | "opera.exe" | "chromium.exe")
}

/// Tarayici sekmesiz, tek sayfalik bir uygulama penceresi olarak mi acilmis?
fn app_mode(command: &str) -> bool {
    command.contains(" --app=") || command.contains(" \"--app=")
}

/// Pencere kimligi: uygulama penceresinde "MSEdge.127.0.0.1_/.Default", siradan pencerede
/// "MSEdge.Default". Ayni surec ikisini de acabilir.
fn app_page(id: &str) -> bool {
    id.contains("_/")
}

/// Baskasinin programini calistiranlar: kendi simgeleri o programi anlatmaz.
fn runner(exe: &str) -> bool {
    ["java", "python", "pyw", "autohotkey", "electron"].iter().any(|r| exe.starts_with(r))
}

/// Yalnizca kapi acanlar: tarayiciyi bunlar baslattiysa uygulamanin kim oldugu anlasilmaz.
fn doorman(exe: &str) -> bool {
    exe.ends_with("_proxy.exe")
        || runner(exe)
        || matches!(
            exe,
            "bugu.exe" | "explorer.exe" | "cmd.exe" | "powershell.exe" | "pwsh.exe" | "conhost.exe" | "openconsole.exe"
                | "windowsterminal.exe" | "wscript.exe" | "cscript.exe" | "mshta.exe" | "rundll32.exe" | "node.exe" | "bash.exe"
                | "svchost.exe" | "sihost.exe" | "taskhostw.exe" | "runtimebroker.exe" | "searchhost.exe"
                | "startmenuexperiencehost.exe" | "userinit.exe" | "services.exe"
        )
}

/// Tarayiciyi kendi penceresi olarak acan programin yolu.
fn opener(p: &Process, exe: &str) -> Option<String> {
    let (mut born, mut id) = (p.born()?, p.parent()?);
    for _ in 0..4 {
        let q = Process::open(id, PROCESS_QUERY_LIMITED_INFORMATION)?;
        let b = q.born()?;
        // Ebeveyn cocugundan genc olamaz: asil program kapanmis, numarasi baskasina verilmis.
        if b > born {
            return None;
        }
        let path = q.path()?;
        let name = file_name(&path);
        if name != exe {
            return (!doorman(&name) && !browser(&name)).then_some(path);
        }
        (born, id) = (b, q.parent()?);
    }
    None
}

/// Penceresini ayri bir yardimci programa actiranlar ("steamwebhelper.exe"): pencere,
/// klasorunun icinde bulundugu asil programindir.
fn boss(p: &Process, path: &str, exe: &str) -> Option<String> {
    if !exe.contains("helper") {
        return None;
    }
    let up = Process::open(p.parent()?, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let main = up.path().filter(|_| up.born() <= p.born())?;
    inside(path, &main).then_some(main)
}

/// `path`, `main` programinin klasorunun icinde bir yerde mi?
fn inside(path: &str, main: &str) -> bool {
    let (path, main) = (path.to_lowercase(), main.to_lowercase());
    let dir = &main[..main.rfind('\\').map_or(0, |n| n + 1)];
    dir.len() > 3 && path != main && path.starts_with(dir) && !doorman(&file_name(&main))
}

/// Pencerenin gorev cubugu icin verdigi simge; takilmis pencere beklenmez.
fn window_icon(h: HWND) -> isize {
    if unsafe { IsHungAppWindow(h) }.as_bool() {
        return 0;
    }
    [ICON_BIG, ICON_SMALL2]
        .into_iter()
        .find_map(|k| {
            let mut r = 0usize;
            let ok = unsafe { SendMessageTimeoutW(h, WM_GETICON, WPARAM(k as usize), LPARAM(0), SMTO_ABORTIFHUNG, 60, Some(&mut r)) };
            (ok.0 != 0 && r != 0).then_some(r as isize)
        })
        .unwrap_or(0)
}

/// Tarayicidan kurulan web uygulamasinin kimligi mi?
fn web_app(exe: &str, id: &str) -> bool {
    // Firefox kimlik olarak yalin bir GUID verir.
    let guid = || id.len() == 36 && id.bytes().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == b'-' } else { c.is_ascii_hexdigit() });
    id.to_lowercase().contains("_crx_") || exe == "firefox.exe" && guid()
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
        return Some(Info::new(pid, id.to_lowercase(), name, target));
    }
    // Tarayicidan kurulan web uygulamalari kendi simgesiyle dursun.
    if let Some(id) = id.as_ref().filter(|i| web_app(&exe, i)) {
        let target = store_target(id);
        if let Some(name) = display_name(&target) {
            return Some(Info::new(pid, id.to_lowercase(), name, target));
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
        return Some(Info::new(pid, exe, name, target));
    }
    if let Some(main) = process.as_ref().and_then(|p| boss(p, &path, &exe)) {
        return Some(Info::new(pid, file_name(&main), pretty_name(&main), main));
    }
    let page = browser(&exe) && id.as_deref().is_some_and(app_page);
    if page {
        // Arayuzunu Edge ya da Chrome ile gosteren program: pencere onundur. Tarayici zaten
        // aciksa sayfa onun surecine gecer; o sureci baslatan programin bununla ilgisi yoktur.
        let own = process.as_ref().filter(|p| p.command().is_some_and(|c| app_mode(&c)));
        if let Some(path) = own.and_then(|p| opener(p, &exe)) {
            return Some(Info::new(pid, file_name(&path), pretty_name(&path), path));
        }
    }
    if page || runner(&exe) {
        let icon = window_icon(h);
        if icon != 0 {
            let key = format!("{exe}{LIVE}{}", id.unwrap_or_else(|| pid.to_string())).to_lowercase();
            return Some(Info { icon, live: true, ..Info::new(pid, key, title(h.0 as isize), String::new()) });
        }
        // Simge pencere acildiktan sonra gelebilir.
        return Some(Info { live: true, ..Info::new(pid, exe, pretty_name(&path), path) });
    }
    // Exe'nin simgesi yoksa bos bir kagit cikardi.
    let bare = !image::has_icon(&path);
    let icon = if bare { window_icon(h) } else { 0 };
    Some(Info { icon, live: bare && icon == 0, ..Info::new(pid, exe, pretty_name(&path), path) })
}

impl Tracker {
    fn info(&mut self, h: HWND) -> Option<Info> {
        let (k, p) = (h.0 as isize, pid(h));
        if let Some(i) = self.known.get(&k) {
            if i.pid == p && !i.live {
                return Some(i.clone());
            }
        }
        let i = identify(h, p)?;
        self.known.insert(k, i.clone());
        Some(i)
    }

    /// Sabit olmayan uygulamayi baskasinin onune alir; None = sona.
    pub fn put(&mut self, key: &str, next: Option<&str>) {
        self.order.retain(|k| k != key);
        let at = next.and_then(|n| self.order.iter().position(|k| k == n)).unwrap_or(self.order.len());
        self.order.insert(at, key.to_string());
    }

    /// Bu pencerenin basligi ya da simgesi degisince dock da degisir mi?
    /// Taninmayan pencere yeni baslik almis olabilir: dock'a simdi girer.
    pub fn live(&self, h: isize) -> bool {
        self.known.get(&h).map_or_else(|| topable(HWND(h as *mut _)), |i| i.live)
    }

    /// Simgesi pencereden mi geliyor? Oyleyse exe'ninki istenmez.
    pub fn shot(&self, key: &str) -> bool {
        self.shots.contains_key(key)
    }

    /// Simgeler baska boyda yeniden istensin.
    pub fn forget_icons(&mut self) {
        self.icons.clear();
        self.shots.clear();
    }

    /// Pencere simgelerinden hangileri istenecek? Bir uygulamanin iki penceresi ayri simge
    /// tasisa da alinan simge gecerli kaldikca yenisi istenmez.
    fn ask(&mut self, seen: &[(String, isize)]) {
        for (k, i) in seen {
            if !self.shots.get(k).is_some_and(|old| seen.iter().any(|(a, b)| a == k && b == old)) {
                self.shots.insert(k.clone(), *i);
                self.fresh.push((k.clone(), *i));
            }
        }
        // Kapanan pencereye bagli simgeler birikmesin.
        let keep = |k: &String| !k.contains(LIVE) || seen.iter().any(|(a, _)| a == k);
        self.shots.retain(|k, _| keep(k));
        self.icons.retain(|k, _| keep(k));
    }

    pub fn flash(&mut self, h: isize) {
        if !self.flashing.contains(&h) {
            self.flashing.push(h);
        }
    }

    /// (dock uygulamalari, etkin uygulamanin anahtari)
    pub fn scan(&mut self, pins: &[Pin]) -> Vec<App> {
        let wins = windows();
        // "Farklı kaydet" gibi kutular asil pencerenin sayilir.
        let front = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) }.0 as isize;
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
        let mut seen = Vec::new();
        for h in wins {
            let Some(i) = self.info(h) else { continue };
            if i.icon != 0 {
                seen.push((i.key.clone(), i.icon));
            }
            let id = h.0 as isize;
            let app = match apps.iter_mut().chain(running.iter_mut()).find(|a| same(a, &i)) {
                Some(a) => {
                    // Guncellenen programin klasoru degisir, kaldirilan kisayol silinir.
                    if a.pinned && a.target != i.target && !i.target.is_empty() && !self.checked.contains(&a.key) {
                        self.checked.push(a.key.clone());
                        if !a.target.starts_with("shell:") && !std::path::Path::new(&a.target).exists() {
                            a.target = i.target.clone();
                            self.moved.push((a.key.clone(), i.target.clone()));
                        }
                    }
                    a
                }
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
        self.ask(&seen);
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

/// Bu pencere bu uygulamanin mi? Magaza kisayolu kimlikle, penceresi exe adiyla gelebilir.
fn same(a: &App, i: &Info) -> bool {
    a.key == i.key || i.target.strip_prefix("shell:AppsFolder\\").is_some_and(|t| t.eq_ignore_ascii_case(&a.key))
}

/// Windows'un gorev cubugu klasorundeki kisayollar, oradan sabit kaldirilinca silinir: kendi
/// kopyamiza gecilir. Degisen olduysa true.
pub fn keep_pins(pins: &mut [Pin]) -> bool {
    let mut any = false;
    for p in pins.iter_mut().filter(|p| p.target.to_lowercase().contains("\\user pinned\\taskbar\\")) {
        if let Some(n) = pin_file(&p.target).filter(|n| n.target != p.target) {
            (p.target, any) = (n.target, true);
        }
    }
    any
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
            if let Some(p) = pin_file(&path) {
                add(&p.name, p.target, p.key);
            }
        }
    }
    out
}

/// Dock'a birakilan program ya da kisayol. Kisayolun bir kopyasi alinir ki asli silinince
/// dock'taki bozulmasin.
pub fn pin_file(path: &str) -> Option<Pin> {
    let p = std::path::Path::new(path);
    let name = p.file_stem()?.to_string_lossy().to_string();
    if path.to_lowercase().ends_with(".exe") {
        return Some(Pin { name: pretty_name(path), target: path.into(), key: file_name(path) });
    }
    let key = match read_link(path) {
        Some(l) => link_key(&l.path, &l.args, &l.app_id),
        None => file_name(path),
    };
    let dir = super::util::data_dir().join("sabit");
    let copy = dir.join(p.file_name()?);
    let ok = std::fs::create_dir_all(&dir).is_ok() && std::fs::copy(p, &copy).is_ok();
    let target = if ok { copy.to_string_lossy().to_string() } else { path.to_string() };
    Some(Pin { name, target, key }).filter(|p| !p.key.is_empty())
}

/// Baslat menusundeki ya da aramadaki uygulama.
pub fn pin_entry(name: &str, target: &str) -> Option<Pin> {
    let Some(id) = target.strip_prefix("shell:AppsFolder\\") else { return pin_file(target) };
    let l = image::shell_link(target);
    let key = link_key(&l.path, &l.args, id);
    Some(Pin { name: name.into(), target: target.into(), key })
}

/// Acilan programin exe dosyasi; magaza uygulamalarinda yoktur.
pub fn real_path(target: &str) -> Option<String> {
    let low = target.to_lowercase();
    let p = if low.starts_with("shell:") {
        image::shell_link(target).path
    } else if low.ends_with(".lnk") {
        read_link(target)?.path
    } else {
        target.to_string()
    };
    (p.contains('\\') && std::path::Path::new(&p).is_file()).then_some(p)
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
    if app_id.contains("_crx_") || args.contains("-taskbar-tab") && !app_id.is_empty() || args.contains("--app-id") && !app_id.is_empty() {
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

/// Kucultme ve geri getirme. Yonetici olarak acilmis pencere bunu reddedebilir; o zaman false.
fn change(h: HWND, to: SHOW_WINDOW_CMD) -> bool {
    let cmd = if to == SW_MINIMIZE { SC_MINIMIZE } else { SC_RESTORE };
    unsafe {
        ShowWindowAsync(h, to).as_bool() || PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(cmd as usize), LPARAM(0)).is_ok()
    }
}

/// Pencereyi one getir. `front` etkinse ve tek pencereyse kucult. Olmadiysa false.
pub fn activate(windows: &[isize]) -> bool {
    unsafe {
        let front = GetAncestor(GetForegroundWindow(), GA_ROOTOWNER).0 as isize;
        let h = match windows {
            [] => return true,
            [only] if *only == front => return change(HWND(front as *mut _), SW_MINIMIZE),
            // Zaten bu uygulamadayiz: en alttaki pencereye gec, boylece hepsi sirayla gezilir.
            w if w.contains(&front) => *w.last().unwrap(),
            w => w[0],
        };
        self::front(h)
    }
}

pub fn front(h: isize) -> bool {
    let h = HWND(h as *mut _);
    unsafe {
        let ok = !IsIconic(h).as_bool() || change(h, SW_RESTORE);
        // Uzerinde acik bir kutu ("Farklı kaydet") varsa klavye ona gitmeli.
        let top = GetLastActivePopup(h);
        let _ = SetForegroundWindow(if IsWindowVisible(top).as_bool() { top } else { h });
        ok
    }
}

/// Dosya suruklenirken: pencere gorunsun de dosya icine birakilabilsin. Fare o sirada baska
/// programda oldugu icin Windows one getirmeye izin vermeyebilir; o zaman yalnizca uste cikar.
pub fn show(h: isize) {
    let w = HWND(h as *mut _);
    unsafe {
        if IsIconic(w).as_bool() {
            let _ = ShowWindowAsync(w, SW_SHOWNOACTIVATE);
        }
        if !SetForegroundWindow(w).as_bool() && !on_top(h) {
            for z in [HWND_TOPMOST, HWND_NOTOPMOST] {
                let _ = SetWindowPos(w, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            }
        }
    }
}

/// `h` one geldi ama baska bir programin hep ustte tuttugu tam boy pencere onu orter: o pencere
/// siradan hale getirilir. Tam boy pencere ustte kalirsa arkasinda hicbir sey acilamaz. Buğu ile
/// bilerek ustte tutulanlara, oyunlara ve kucuk pencerelere dokunulmaz.
pub fn uncover(h: HWND) {
    if h.is_invalid() || on_top(h.0 as isize) || !is_app_window(h) {
        return;
    }
    let ours = TOPS.lock().map(|t| t.clone()).unwrap_or_default();
    unsafe {
        let m = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        for w in windows() {
            let id = w.0 as isize;
            if w != h && on_top(id) && IsZoomed(w).as_bool() && !ours.contains(&id) && MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST) == m {
                let f = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
                let _ = SetWindowPos(w, Some(HWND_NOTOPMOST), 0, 0, 0, 0, f);
                // Ustten inen pencere digerlerinin en onune gecer; isteneni onun da onune al.
                let _ = SetWindowPos(w, Some(h), 0, 0, 0, 0, f);
            }
        }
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

/// Kibarca kapatir. Hicbirine ulasilamadiysa false.
/// Dosyalari cop kutusuna atar. Oraya sigmayan ya da ag surucusundeki dosyada Windows once sorar:
/// hicbir sey sessizce kalici silinmez.
pub fn recycle(files: &[String]) {
    use windows::Win32::UI::Shell::*;
    let mut from: Vec<u16> = files.iter().flat_map(|f| f.encode_utf16().chain([0])).collect();
    from.push(0);
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: windows::core::PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    unsafe { SHFileOperationW(&mut op) };
}

pub fn minimize(windows: &[isize]) -> bool {
    windows.iter().filter(|h| change(HWND(**h as *mut _), SW_MINIMIZE)).count() > 0
}

/// Pencerelerden biri yanit vermiyor mu?
pub fn hung(windows: &[isize]) -> bool {
    windows.iter().any(|h| unsafe { IsHungAppWindow(HWND(*h as *mut _)) }.as_bool())
}

pub fn close(windows: &[isize]) -> bool {
    let send = |w: isize| unsafe {
        let h = Some(HWND(w as *mut _));
        PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() || PostMessageW(h, WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0)).is_ok()
    };
    windows.iter().filter(|w| send(**w)).count() > 0 || windows.is_empty()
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

/// Ondeki pencerenin yeri ve hali. Degismedikce butun pencerelere bakmaya gerek yok.
pub fn front_shape() -> (isize, [i32; 4], bool) {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        (h.0 as isize, [r.left, r.top, r.right, r.bottom], IsZoomed(h).as_bool())
    }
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
    fn baskasinin_penceresi_taninir() {
        assert!(app_mode(r#""C:\P\msedge.exe" --app=http://127.0.0.1:8765/ --no-first-run"#));
        assert!(app_mode(r#"chrome.exe "--app=http://localhost/a b""#));
        assert!(!app_mode(r#""C:\P\msedge.exe" --no-startup-window --app-id=abc"#));
        // Gercek Edge'den okunan kimlikler
        assert!(app_page("MSEdge._/C:/sayfa.html.profil.Default") && app_page("MSEdge.127.0.0.1_/.Default"));
        assert!(!app_page("MSEdge.profil.Default") && !app_page("MSEdge") && !app_page("Brave"));
        assert!(runner("javaw.exe") && runner("pythonw3.13.exe") && !runner("discord.exe"));
        // Kisayoldan ya da komut satirindan acilan sayfanin sahibi acan program degildir.
        assert!(doorman("explorer.exe") && doorman("bugu.exe") && doorman("python.exe") && doorman("chrome_proxy.exe"));
        assert!(!doorman("panelim.exe"));
        let guid = "01234567-89ab-4cde-8f01-23456789abcd";
        assert!(web_app("firefox.exe", guid) && !web_app("baska.exe", guid) && !web_app("firefox.exe", "308046B0AF4A39CB"));
        assert!(web_app("chrome.exe", "Chrome._crx_abc"));
        assert_eq!(link_key(r"C:\P\firefox.exe", &format!("\"-taskbar-tab\" \"{guid}\""), guid), guid);
    }

    #[test]
    fn yardimcinin_penceresi_asil_programindir() {
        let main = r"C:\P\Steam\steam.exe";
        assert!(inside(r"C:\P\Steam\bin\cef\steamwebhelper.exe", main));
        assert!(!inside(r"C:\P\Baska\webhelper.exe", main) && !inside(main, main));
        assert!(!inside(r"C:\Windows\System32\x\helper.exe", r"C:\Windows\explorer.exe"));
        let a = |key: &str| App { key: key.into(), name: String::new(), target: String::new(), icon: None, pinned: true, windows: vec![], active: false, attention: false };
        let i = Info::new(1, "spotify.exe".into(), String::new(), store_target("Muzik_abc!App"));
        assert!(same(&a("muzik_abc!app"), &i) && same(&a("spotify.exe"), &i) && !same(&a("baska"), &i));
    }

    #[test]
    fn surec_bilgisi_okunur() {
        let me = Process::open(std::process::id(), PROCESS_QUERY_LIMITED_INFORMATION).unwrap();
        assert!(me.command().unwrap().to_lowercase().contains("bugu"));
        let up = Process::open(me.parent().unwrap(), PROCESS_QUERY_LIMITED_INFORMATION).unwrap();
        assert!(up.born().unwrap() <= me.born().unwrap());
    }

    #[test]
    fn pencere_simgesi_bir_kez_istenir() {
        let mut t = Tracker::default();
        let s = |k: &str, i| (k.to_string(), i);
        t.ask(&[s("a.exe|1", 5), s("a.exe|1", 6)]);
        assert_eq!(std::mem::take(&mut t.fresh), [s("a.exe|1", 5)]);
        // Pencereler yer degistirdi: ayni simge hala gecerli.
        t.ask(&[s("a.exe|1", 6), s("a.exe|1", 5)]);
        assert!(t.fresh.is_empty() && t.shot("a.exe|1"));
        t.ask(&[s("a.exe|1", 7)]);
        assert_eq!(std::mem::take(&mut t.fresh), [s("a.exe|1", 7)]);
        t.ask(&[]);
        assert!(!t.shot("a.exe|1"), "pencere kapandi");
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
