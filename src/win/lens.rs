//! Camin arkasinda o an ne varsa canli okur. Windows'un buyutec altyapisi ekrani Buğu'nun kendi
//! pencereleri olmadan verir; boylece Buğu ekran goruntulerinde ve paylasimda gorunmeye devam eder.
//! `bugu.exe --mercek pid` olarak ayri bir islemde calisir: buyutec kutuphanesi cokerse Buğu
//! etkilenmez, okuyucu yeniden acilir. Istekler stdin'den satir satir, goruntuler stdout'tan gelir. Arkada bir sey kimildamiyorsa seyrekleser, cam yoksa uyur.

use super::util::*;
use crate::gfx::Backdrop;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;
use windows::core::{w, BOOL};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::HRGN;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Magnification::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Bulaniklik ve kirilma camin disindan da renk alir, piksel.
const MORE: i32 = 48;
/// En sik ve en seyrek okuma araligi
const FAST: Duration = Duration::from_millis(12);
/// Okumaya ayrilan sure toplamin en cok bu kadarda biri
const SHARE: u32 = 2;
/// Buyutec pencerelerinin boyu bunun katidir; kaplam biraz oynayinca yenisi acilmasin
const STEP: i32 = 64;
/// Ayni anda acik duran buyutec; her biri ~20 MB tutar. Fazlasinin en eskisi kapanir.
const KEEP: usize = 2;
/// Cam bu kadar sure gorunmezse okuyucu butunuyle kapanir; gerekince yeniden acilir.
const REST: Duration = Duration::from_secs(8);
/// Kutuphane actigi her pencerede biraz bellek unutur: bu kadar pencereden sonra okuyucu tazelenir.
const MANY: usize = 60;
const SLOW: Duration = Duration::from_millis(50);
/// Pildeyken
const SLOW_BATTERY: Duration = Duration::from_millis(150);

/// Bir okuyucu bu kadar kez cokerse vazgecilir; cam acildigi andaki goruntuyle kalir.
pub const TRIES: u8 = 3;

/// Okuyucu tazelenmek icin kendisi cikti; cokme sayilmaz.
const FRESH: i32 = 7;

/// Arkasi okunacak cam: pencere, camin ekrandaki yeri ve durdugu ekran
#[derive(Clone, Copy, PartialEq)]
pub struct Want {
    pub id: isize,
    pub rect: RECT,
    pub screen: RECT,
}

/// Ana programdan okuyucuya giden istek
#[derive(Clone, Default, PartialEq)]
struct Order {
    want: Vec<Want>,
    /// Goruntude olmayacak pencereler
    ours: Vec<isize>,
}

impl Order {
    fn line(&self) -> String {
        let ours: Vec<String> = self.ours.iter().map(|h| h.to_string()).collect();
        let mut s = ours.join(" ");
        for w in &self.want {
            s += &format!("|{}", w.id);
            for r in [w.rect, w.screen] {
                s += &format!(" {} {} {} {}", r.left, r.top, r.right, r.bottom);
            }
        }
        s + "\n"
    }
    fn read(line: &str) -> Self {
        let mut p = line.trim().split('|');
        let ours = p.next().unwrap_or("").split(' ').filter_map(|v| v.parse().ok()).collect();
        let want = p.filter_map(|w| {
            let v: Vec<isize> = w.split(' ').filter_map(|v| v.parse().ok()).collect();
            let r = |n: usize| RECT { left: v[n] as i32, top: v[n + 1] as i32, right: v[n + 2] as i32, bottom: v[n + 3] as i32 };
            (v.len() == 9).then(|| Want { id: v[0], rect: r(1), screen: r(5) })
        });
        Self { want: want.collect(), ours }
    }
}

/// Goruntu, kac kat kucultuldugu ve ekrandaki kosesi
type Shot = (Pixmap, u32, (f32, f32));

pub struct Lens {
    child: Child,
    pipe: Option<ChildStdin>,
    order: Order,
    /// Okunup henuz alinmayan goruntuler
    out: Arc<Mutex<HashMap<isize, Shot>>>,
}

impl Lens {
    /// Izlenecek camlar. Degismediyse okuyucu rahatsiz edilmez.
    pub fn watch(&mut self, want: Vec<Want>, ours: Vec<isize>) {
        let o = Order { want, ours };
        if o != self.order {
            if let Some(p) = &mut self.pipe {
                let _ = p.write_all(o.line().as_bytes());
            }
            self.order = o;
        }
    }

    pub fn take(&self) -> Vec<(isize, Shot)> {
        self.out.lock().unwrap().drain().collect()
    }

    /// Izlenecek cam yok mu?
    pub fn idle(&self) -> bool {
        self.order.want.is_empty()
    }

    /// Kapandiysa Some; true = coktu, false = tazelenmek icin cikti.
    pub fn ended(&mut self) -> Option<bool> {
        self.child.try_wait().ok()?.map(|s| s.code() != Some(FRESH))
    }
}

impl Drop for Lens {
    fn drop(&mut self) {
        // Istek yolu kapaninca okuyucu kendisi cikar; takildiysa beklenmez.
        self.pipe = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_shot(r: &mut impl Read) -> Option<(isize, Shot)> {
    let mut h = [0u8; 28];
    r.read_exact(&mut h).ok()?;
    let n = |i: usize| i32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
    let id = i64::from_le_bytes(h[..8].try_into().ok()?) as isize;
    let mut m = Pixmap::new(n(8).clamp(0, 8192) as u32, n(12).clamp(0, 8192) as u32)?;
    r.read_exact(m.data_mut()).ok()?;
    Some((id, (m, n(24).clamp(1, 8) as u32, (n(16) as f32, n(20) as f32))))
}

fn write_shot(w: &mut impl Write, id: isize, (m, cell, at): &Shot) -> std::io::Result<()> {
    w.write_all(&(id as i64).to_le_bytes())?;
    for v in [m.width() as i32, m.height() as i32, at.0 as i32, at.1 as i32, *cell as i32] {
        w.write_all(&v.to_le_bytes())?;
    }
    w.write_all(m.data())?;
    w.flush()
}

/// Goruntu gelince `msg` yollanir; okuyucu kapaninca da bir kez yollanir.
pub fn start(ui: Target, msg: u32) -> Option<Lens> {
    use std::os::windows::process::CommandExt;
    use windows::Win32::System::Threading::CREATE_NO_WINDOW;
    let mut child = Command::new(std::env::current_exe().ok()?)
        .args(["--mercek"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .ok()?;
    let (pipe, mut from) = (child.stdin.take(), child.stdout.take()?);
    let out: Arc<Mutex<HashMap<isize, Shot>>> = Default::default();
    let to = out.clone();
    let read = move || {
        while let Some((id, m)) = read_shot(&mut from) {
            let mut s = to.lock().unwrap();
            let idle = s.is_empty();
            s.insert(id, m);
            drop(s);
            if idle {
                ui.post(msg);
            }
        }
        ui.post(msg);
    };
    std::thread::Builder::new().name("mercek".into()).stack_size(256 << 10).spawn(read).ok()?;
    Some(Lens { child, pipe, order: Order::default(), out })
}

// ---- okuyucu islem ----

#[derive(Default)]
struct Shared {
    order: Order,
}

type Link = Arc<(Mutex<Shared>, Condvar)>;

pub fn main() {
    use windows::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX};
    unsafe {
        // Kutuphane cokerse hata penceresi cikmasin; ana program yeniden acar.
        SetErrorMode(SEM_NOGPFAULTERRORBOX | SEM_FAILCRITICALERRORS);
    }
    let link: Link = Default::default();
    let own = link.clone();
    std::thread::spawn(move || {
        for l in std::io::stdin().lines().map_while(Result::ok) {
            own.0.lock().unwrap().order = Order::read(&l);
            own.1.notify_one();
        }
        // Buğu kapandi.
        std::process::exit(0);
    });
    let _ = run(&link);
}

thread_local! {
    /// Buyutecin son verdigi goruntu
    static SHOT: RefCell<Option<Pixmap>> = const { RefCell::new(None) };
}

/// BGRX satirlarini `k` kat kucultur (1 ya da 2); her piksel altindakilerin ortalamasidir.
fn shrink(src: &[u8], w: usize, h: usize, stride: usize, k: usize) -> Option<Pixmap> {
    let mut m = Pixmap::new((w / k) as u32, (h / k) as u32)?;
    let row = m.width() as usize * 4;
    for (y, out) in m.data_mut().chunks_exact_mut(row).enumerate() {
        let a = &src[y * k * stride..];
        let b = &src[(y * k + k - 1) * stride..];
        if k == 1 {
            out.copy_from_slice(&a[..row]);
            out.chunks_exact_mut(4).for_each(|o| o[3] = 255);
            continue;
        }
        for (x, o) in out.chunks_exact_mut(4).enumerate() {
            let i = x * k * 4;
            for c in 0..3 {
                o[c] = ((a[i + c] as u32 + a[i + 4 + c] as u32 + b[i + c] as u32 + b[i + 4 + c] as u32 + 2) / 4) as u8;
            }
            o[3] = 255;
        }
    }
    Some(m)
}

unsafe extern "system" fn came(
    _: HWND, src: *mut core::ffi::c_void, s: MAGIMAGEHEADER, _: *mut core::ffi::c_void, _: MAGIMAGEHEADER, _: RECT, _: RECT, _: HRGN,
) -> BOOL {
    let (w, h, stride) = (s.width as usize, s.height as usize, s.stride as usize);
    if !src.is_null() && stride >= w * 4 && s.cbSize >= stride * h {
        let px = std::slice::from_raw_parts(src as *const u8, stride * h);
        SHOT.set(shrink(px, w, h, stride, Backdrop::cell_for(w as i32, h as i32) as usize));
    }
    true.into()
}

/// Denetlenen ust seridin yuksekligi, piksel
const STRIP: i32 = 6;

/// Goruntunun cogu tam siyah mi?
fn hollow(px: &[u8]) -> bool {
    let all = px.len() / 4;
    let black = px.chunks_exact(4).filter(|p| p[0] | p[1] | p[2] == 0).count();
    black * 2 > all
}

/// Alanin ust seridi ekranda gercekten siyah mi? Serit camin disinda kalan paydadir; baska yoldan
/// (GDI) okunur. Okunamiyorsa siyah sayilmaz: goruntu suphelidir.
fn dark_screen(x: i32, y: i32, w: i32) -> bool {
    use windows::Win32::Graphics::Gdi::*;
    const H: i32 = STRIP;
    unsafe {
        let from = GetDC(None);
        let dc = CreateCompatibleDC(Some(from));
        let bmp = CreateCompatibleBitmap(from, w, H);
        let old = SelectObject(dc, bmp.into());
        let ok = BitBlt(dc, 0, 0, w, H, Some(from), x, y, SRCCOPY).is_ok();
        let mut px = vec![0u8; (w * H * 4) as usize];
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -H, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        SelectObject(dc, old);
        let got = ok && GetDIBits(dc, bmp, 0, H as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS) > 0;
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, from);
        got && hollow(&px)
    }
}

/// Okunacak yerin ekrana gore kosesi ve boyu.
fn size(w: &Want) -> ((i32, i32), (i32, i32)) {
    let s = w.screen;
    // Cift sayiya yuvarlanir: yari boydaki pikseller her okumada ayni yere denk gelsin.
    let left = ((w.rect.left - MORE).max(s.left) - s.left) & !1;
    let top = ((w.rect.top - MORE).max(s.top) - s.top) & !1;
    let right = ((w.rect.right + MORE).min(s.right) - s.left) & !1;
    let low = ((w.rect.bottom + MORE).min(s.bottom) - s.top) & !1;
    let whole = |n: i32, max: i32| ((n + STEP - 1) / STEP * STEP).min(max & !1);
    let (w, h) = (whole(right - left, s.right - s.left), whole(low - top, s.bottom - s.top));
    // Buyuyen alan ekrandan tasmasin.
    ((left.min((s.right - s.left - w) & !1), top.min((s.bottom - s.top - h) & !1)), (w, h))
}

/// Bir cam icin buyutec penceresi; hic gorunmez. Boyu degismez, baska boy icin yenisi acilir.
struct Glass {
    hwnd: HWND,
    ours: Vec<isize>,
    used: Instant,
}

impl Glass {
    fn new(host: HWND, size: (i32, i32)) -> Option<Self> {
        unsafe {
            let inst = GetModuleHandleW(None).ok()?.into();
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), WC_MAGNIFIERW, w!(""), WS_CHILD | WS_VISIBLE, 0, 0, size.0, size.1, Some(host), None, Some(inst), None).ok()?;
            let g = Self { hwnd, ours: Vec::new(), used: Instant::now() };
            MagSetImageScalingCallback(hwnd, Some(came)).as_bool().then_some(g)
        }
    }

    /// `last`: bu camin onceki goruntusu. Ondan farkliysa yenisi doner.
    fn read(&mut self, w: &Want, ours: &[isize], last: &mut (Vec<u8>, (i32, i32))) -> Option<Shot> {
        let (s, ((left, top), (wide, high))) = (w.screen, size(w));
        if wide < 4 || high < 4 {
            return None;
        }
        unsafe {
            if ours != self.ours {
                self.ours = ours.to_vec();
                let mut v: Vec<HWND> = ours.iter().map(|h| HWND(*h as *mut _)).collect();
                if !MagSetWindowFilterList(self.hwnd, MW_FILTERMODE_EXCLUDE, v.len() as i32, v.as_mut_ptr()).as_bool() {
                    // Kendi camimizi kendi icinde gostermektense hic okuma.
                    self.ours.clear();
                    return None;
                }
            }
            SHOT.set(None);
            let r = RECT { left: s.left + left, top: s.top + top, right: s.left + left + wide, bottom: s.top + top + high };
            let _ = MagSetWindowSource(self.hwnd, r);
        }
        let m = SHOT.take()?;
        // Ayni ust serit iki yoldan okunur. Gercekten siyah bir sayfada ikisi de siyahtir.
        let strip = (STRIP / Backdrop::cell_for(wide, high) as i32) as usize * m.width() as usize * 4;
        if hollow(&m.data()[..strip.min(m.data().len())]) && !dark_screen(s.left + left, s.top + top, wide) {
            // Kutuphane arada bos (simsiyah) goruntu verir: cam eski goruntusuyle kalsin.
            return None;
        }
        if last.1 == (left, top) && last.0 == m.data() {
            return None;
        }
        last.1 = (left, top);
        last.0.clear();
        last.0.extend_from_slice(m.data());
        Some((m, Backdrop::cell_for(wide, high), (left as f32, top as f32)))
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn run(link: &Link) -> Option<()> {
    unsafe {
        MagInitialize().ok().ok()?;
        let inst = GetModuleHandleW(None).ok()?.into();
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
        let host = CreateWindowExW(ex, w!("STATIC"), w!(""), WS_POPUP, 0, 0, 8, 8, None, None, Some(inst), None).ok()?;
        let _ = SetLayeredWindowAttributes(host, COLORREF(0), 255, LWA_ALPHA);
        // Ayni ekranda ayni boydaki camlar ayni buyuteci sirayla kullanir. Ekran degistiren buyutec
        // ilk seferde siyah verir.
        let mut all: HashMap<((i32, i32), (i32, i32)), Glass> = HashMap::new();
        let mut last: HashMap<isize, (Vec<u8>, (i32, i32))> = HashMap::new();
        let (mut wait, mut made) = (FAST, 0);
        let (mut battery, mut checked) = (super::status::battery().is_some_and(|b| !b.charging), Instant::now());
        let mut to = std::io::stdout().lock();
        loop {
            let o = {
                let mut s = link.0.lock().unwrap();
                while s.order.want.is_empty() {
                    last.clear();
                    let (now, late) = link.1.wait_timeout(s, REST).unwrap();
                    s = now;
                    if late.timed_out() && s.order.want.is_empty() {
                        std::process::exit(FRESH);
                    }
                }
                s.order.clone()
            };
            let start = Instant::now();
            if checked.elapsed() > Duration::from_secs(10) {
                (battery, checked) = (super::status::battery().is_some_and(|b| !b.charging), start);
            }
            last.retain(|k, _| o.want.iter().any(|w| w.id == *k));
            let mut any = false;
            for w in &o.want {
                let boy = size(w).1;
                let key = (boy, (w.screen.left, w.screen.top));
                if !all.contains_key(&key) {
                    made += 1;
                    if made > MANY {
                        std::process::exit(FRESH);
                    }
                    // Su an okunanlara dokunulmaz.
                    let busy: Vec<_> = o.want.iter().map(|w| (size(w).1, (w.screen.left, w.screen.top))).collect();
                    while all.len() >= KEEP.max(busy.len()) {
                        let Some(k) = all.iter().filter(|(k, _)| !busy.contains(k)).min_by_key(|(_, g)| g.used).map(|(k, _)| *k) else { break };
                        all.remove(&k);
                    }
                    all.insert(key, Glass::new(host, boy)?);
                }
                if let Some(m) = all.get_mut(&key).and_then(|g| {
                    g.used = start;
                    g.read(w, &o.ours, last.entry(w.id).or_default())
                }) {
                    any = true;
                    write_shot(&mut to, w.id, &m).ok()?;
                }
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
            // Hareket yoksa giderek seyrekles; okumak uzun suruyorsa bilgisayari yorma.
            wait = if any { FAST } else { (wait * 5 / 4).min(if battery { SLOW_BATTERY } else { SLOW }) };
            let left = wait.max(start.elapsed() * SHARE).saturating_sub(start.elapsed());
            let s = link.0.lock().unwrap();
            if s.order == o {
                let (s, late) = link.1.wait_timeout(s, left).unwrap();
                drop(s);
                if !late.timed_out() {
                    wait = FAST;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bos_goruntu_taninir() {
        let px = |black: usize| -> Vec<u8> { (0..100).flat_map(|n| if n < black { [0, 0, 0, 255] } else { [15, 15, 15, 255] }).collect() };
        assert!(hollow(&px(100)) && hollow(&px(60)) && !hollow(&px(40)) && !hollow(&px(0)), "koyu sayfa (15,15,15) bos degildir");
    }

    #[test]
    fn istek_ve_goruntu_yolda_bozulmaz() {
        let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d };
        let w = Want { id: 77, rect: r(-1500, 20, -900, 70), screen: r(-2560, -551, 0, 889) };
        let o = Order { want: vec![w, Want { id: 5, ..w }], ours: vec![1, 77] };
        assert!(Order::read(&o.line()) == o && Order::read(&Order::default().line()) == Order::default());
        assert_eq!(size(&w), ((1012, 522), (704, 192)), "ekrana gore, basamakli boy");
        let mut m = Pixmap::new(3, 2).unwrap();
        m.data_mut().iter_mut().enumerate().for_each(|(n, v)| *v = n as u8);
        let mut buf = Vec::new();
        write_shot(&mut buf, 77, &(m.clone(), 2, (-4.0, 10.0))).unwrap();
        let (id, (n, cell, at)) = read_shot(&mut &buf[..]).unwrap();
        assert!(id == 77 && cell == 2 && at == (-4.0, 10.0) && n.data() == m.data());
        assert!(read_shot(&mut &buf[..10]).is_none(), "yarim kalan goruntu alinmaz");
    }

    #[test]
    fn yari_boya_iner() {
        // 4x2 piksel, satir sonunda 8 bayt dolgu
        let mut v = vec![0u8; 24 * 2];
        for y in 0..2 {
            for x in 0..4 {
                v[y * 24 + x * 4] = if x < 2 { 100 } else { 200 };
            }
        }
        let m = shrink(&v, 4, 2, 24, 2).unwrap();
        assert_eq!((m.width(), m.height()), (2, 1));
        let full = shrink(&v, 4, 2, 24, 1).unwrap();
        assert!(full.width() == 4 && full.data()[8..12] == [200, 0, 0, 255], "tam boy oldugu gibi kalir");
        assert_eq!((&m.data()[..4], &m.data()[4..]), (&[100, 0, 0, 255][..], &[200, 0, 0, 255][..]));
    }
}
