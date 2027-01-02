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
/// Okunan alanin boyu bunun katidir; cam biraz oynayinca goruntunun boyu degismesin
const STEP: i32 = 64;
/// Buyutecin boyu bu basamaklarla buyur. Yan yana duran camlar ayni buyutecten kesilir. Buyutec bir yerde
/// sabit durur: gezdirilirse Windows bir sure onceki yerin goruntusunu verir ve cam titrer.
const GROW: i32 = 256;
/// Tek okumada alinan kusagin en cok yuksekligi
const BAND: i32 = 360;
/// Buyutec birinci ekrandan genis olunca kutuphane coker; okumalar bu eni gecmez.
fn widest() -> i32 {
    unsafe { GetSystemMetrics(SM_CXSCREEN) }.clamp(640, 1920) & !1
}

/// Duvar kagidinin tek okumada alinacak dikey dilimi, piksel
pub fn slice() -> i32 {
    widest() - 2 * MORE - 2 * STEP
}

/// Buyutec yer degistirince bu kadar goruntu atilir.
const STALE: u32 = 3;
/// Cikarma istegi en gec bu arayla yenilenir: Windows daha cizilmemis pencereyi listeden sessizce dusurur.
/// Liste yeni degistiyse daha erken.
const RENEW: Duration = Duration::from_millis(1500);
const RENEW_SOON: Duration = Duration::from_millis(120);
/// Kutuphanenin goruntuden cikarabildigi pencere sayisi
const MOST: usize = 24;
/// Gereginden cok buyuk kalan buyutec bu kadar sure sonra kuculur.
const SHRINK: Duration = Duration::from_secs(20);
/// Cam bu kadar sure gorunmezse okuyucu butunuyle kapanir; gerekince yeniden acilir.
const REST: Duration = Duration::from_secs(8);
/// Kutuphane actigi her pencerede biraz bellek unutur: bu kadar pencereden sonra okuyucu tazelenir.
const MANY: usize = 60;
/// Hareketli duvar kagidi bu arayla okunur.
const CALM: Duration = Duration::from_millis(200);
/// Arkada durmadan bir sey oynuyorsa (video) bu kadar suren ilk tepkiden sonra otuz kare yeter.
const RUSH: Duration = Duration::from_millis(1200);
const STEADY: Duration = Duration::from_millis(33);
const SLOW: Duration = Duration::from_millis(50);
/// Kullanici bu suredir bir seye dokunmadiysa cam seyrek yenilenir; dokundugu an hizlanir.
const HANDS: u32 = 1500;
/// Dokunulmadan oynayan video
const WATCH: Duration = Duration::from_millis(83);
/// Ne dokunan ne kipirdayan var
const STILL: Duration = Duration::from_millis(300);

/// Bir sonraki okumaya kadar ne beklensin? `moving`: arka kac suredir araliksiz degisiyor, None = degismedi.
/// `touched`: kullanici az once bir seye dokundu. `was`: onceki bekleme.
fn pace(moving: Option<Duration>, touched: bool, was: Duration, battery: bool) -> Duration {
    let most = match (battery, touched) {
        (true, true) => SLOW_BATTERY,
        (false, true) => SLOW,
        _ => STILL,
    };
    match moving {
        Some(t) if t <= RUSH => FAST,
        Some(_) if touched => STEADY,
        Some(_) => WATCH,
        None => (was * 5 / 4).min(most),
    }
}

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
    /// Arkasinda yalnizca duvar kagidi var: seyrek okumak yeter.
    pub slow: bool,
}

/// Ana programdan okuyucuya giden istek
#[derive(Clone, Default, PartialEq)]
struct Order {
    want: Vec<Want>,
    /// Goruntude olmayacak pencereler
    ours: Vec<isize>,
    /// Artinca cikarma istegi bastan verilir.
    again: u32,
}

impl Order {
    fn line(&self) -> String {
        let ours: Vec<String> = self.ours.iter().map(|h| h.to_string()).collect();
        let mut s = format!("{} {}", self.again, ours.join(" "));
        for w in &self.want {
            s += &format!("|{} {}", w.id, w.slow as u8);
            for r in [w.rect, w.screen] {
                s += &format!(" {} {} {} {}", r.left, r.top, r.right, r.bottom);
            }
        }
        s + "\n"
    }
    fn read(line: &str) -> Self {
        let mut p = line.trim().split('|');
        let (again, ours) = p.next().unwrap_or("").split_once(' ').unwrap_or_default();
        let ours = ours.split(' ').filter_map(|v| v.parse().ok()).collect();
        let want = p.filter_map(|w| {
            let v: Vec<isize> = w.split(' ').filter_map(|v| v.parse().ok()).collect();
            let r = |n: usize| RECT { left: v[n] as i32, top: v[n + 1] as i32, right: v[n + 2] as i32, bottom: v[n + 3] as i32 };
            (v.len() == 10).then(|| Want { id: v[0], slow: v[1] != 0, rect: r(2), screen: r(6) })
        });
        Self { want: want.collect(), ours, again: again.parse().unwrap_or(0) }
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
        self.send(Order { want, ours, again: self.order.again });
    }

    /// Bir pencere kendi goruntusunu aldi: cikarma istegi yenilensin.
    pub fn again(&mut self) {
        let o = Order { again: self.order.again.wrapping_add(1), ..self.order.clone() };
        self.send(o);
    }

    fn send(&mut self, o: Order) {
        if o != self.order {
            if let Some(p) = &mut self.pipe {
                let _ = p.write_all(o.line().as_bytes());
            }
            self.order = o;
        }
    }

    /// Yeni pencere daha ekrana cikmadan goruntuden cikarilir; yoksa dock ve ust bar onu bir an caminda yakalar.
    pub fn hide(&mut self, ours: Vec<isize>) {
        let want = self.order.want.clone();
        self.watch(want, ours);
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
    static SHOT: RefCell<Vec<Option<Pixmap>>> = const { RefCell::new(Vec::new()) };
    /// Buyutecin goruntusunden kesilecek yerler: sol, ust, en, boy
    static CUT: RefCell<Vec<[usize; 4]>> = const { RefCell::new(Vec::new()) };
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
        let one = |[x, y, cw, ch]: &[usize; 4]| {
            (x + cw <= w && y + ch <= h).then(|| shrink(&px[y * stride + x * 4..], *cw, *ch, stride, Backdrop::cell_for(*cw as i32, *ch as i32) as usize)).flatten()
        };
        SHOT.set(CUT.with_borrow(|c| c.iter().map(one).collect()));
    }
    true.into()
}

/// Denetlenen ust seridin yuksekligi, piksel
const STRIP: i32 = 6;

/// Iki goruntu arasinda gozle secilen bir fark yok mu?
fn alike(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.chunks(256).zip(b.chunks(256)).all(|(a, b)| a.iter().zip(b).fold(0, |m, (a, b)| m.max(a.abs_diff(*b))) <= 3)
}

/// Goruntude pencerenin kendi cizimi mi duruyor? `own`: pencerenin pikselleri (en, boy), `off`: pencerenin
/// kosesi goruntunun kosesine gore, piksel. Cizimdeki keskin gecislerin cogu ayni yerde ayni yone ise odur.
pub fn mirrored(own: &[u8], (w, h): (usize, usize), shot: &Pixmap, cell: u32, off: (i32, i32)) -> bool {
    const GAP: usize = 4;
    let (c, sw, sh) = (cell as i32, shot.width() as i32, shot.height() as i32);
    let px = shot.data();
    let sum = |d: &[u8], i: usize| d[i] as i32 + d[i + 1] as i32 + d[i + 2] as i32;
    let (mut all, mut same) = (0u32, 0u32);
    for y in (1..h).step_by(5) {
        for x in (0..w.saturating_sub(GAP)).step_by(3) {
            let i = (y * w + x) * 4;
            if own[i + 3] < 250 || own[i + GAP * 4 + 3] < 250 {
                continue;
            }
            let edge = sum(own, i + GAP * 4) - sum(own, i);
            if edge.abs() < 200 {
                continue;
            }
            let (a, b, t) = ((x as i32 + off.0).div_euclid(c), ((x + GAP) as i32 + off.0).div_euclid(c), (y as i32 + off.1).div_euclid(c));
            if a < 0 || b >= sw || t < 0 || t >= sh {
                continue;
            }
            let at = |x: i32| ((t * sw + x) * 4) as usize;
            let seen = sum(px, at(b)) - sum(px, at(a));
            all += 1;
            same += (seen.signum() == edge.signum() && seen.abs() * 3 > edge.abs()) as u32;
        }
    }
    all >= 40 && same * 2 > all
}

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

/// Bir ekranin buyutec penceresi; hic gorunmez. Boyu degismez, daha buyugu gerekince yenisi acilir.
struct Glass {
    hwnd: HWND,
    size: (i32, i32),
    /// Son okunan yer
    at: Option<(i32, i32)>,
    /// Atilacak goruntu sayisi
    skip: u32,
    ours: Vec<isize>,
    /// Liste ne zaman degisti, istek en son ne zaman verildi ve kacinci `again` icin?
    fresh: Instant,
    told: Instant,
    again: u32,
    /// Son okuma
    done: Option<Instant>,
    /// Bu boya en son ne zaman gerek vardi?
    used: Instant,
}

impl Glass {
    fn new(host: HWND, size: (i32, i32)) -> Option<Self> {
        unsafe {
            let inst = GetModuleHandleW(None).ok()?.into();
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), WC_MAGNIFIERW, w!(""), WS_CHILD | WS_VISIBLE, 0, 0, size.0, size.1, Some(host), None, Some(inst), None).ok()?;
            let g = Self { hwnd, size, at: None, skip: 0, ours: Vec::new(), fresh: Instant::now(), told: Instant::now(), again: 0, done: None, used: Instant::now() };
            MagSetImageScalingCallback(hwnd, Some(came)).as_bool().then_some(g)
        }
    }

    /// Ayni kusaktaki camlari tek okumada alir; onceki goruntusunden farkli olanlar doner.
    fn read(&mut self, band: &[Want], (ours, again): (&[isize], u32), last: &mut HashMap<isize, (Vec<u8>, (i32, i32))>) -> Vec<(isize, Shot)> {
        let s = band[0].screen;
        let at: Vec<_> = band.iter().map(size).collect();
        // Buyutec camlardan buyuktur; ekrandan tasmayacak sekilde kaydirilir, istenen yerler icinden kesilir.
        let (need, low) = (reach(band), corner(band));
        let holds = |p: (i32, i32)| p.0 <= low.0 && p.1 <= low.1 && low.0 + need.0 <= p.0 + self.size.0 && low.1 + need.1 <= p.1 + self.size.1;
        let (x, y) = match self.at.filter(|p| holds(*p)) {
            Some(p) => p,
            None => {
                // Cam biraz genisleyince yeniden kaymasin diye iki yanda esit pay kalir.
                let mid = |a: i32, n: i32, all: i32, max: i32| ((a - (all - n) / 2) & !1).min(max - all).max(0);
                let p = (mid(low.0, need.0, self.size.0, s.right - s.left), mid(low.1, need.1, self.size.1, s.bottom - s.top));
                // Yeni yerin ilk goruntuleri hala eskisinindir.
                (self.at, self.skip) = (Some(p), STALE);
                p
            }
        };
        CUT.set(at.iter().map(|((l, t), (w, h))| [(l - x) as usize, (t - y) as usize, *w as usize, *h as usize]).collect());
        // Duvar kagidi okunurken butun pencereler goruntuden cikarilir: ustu ortulu widget da dogru arkayi gorur.
        let area = RECT { left: s.left + low.0, top: s.top + low.1, right: s.left + low.0 + need.0, bottom: s.top + low.1 + need.1 };
        let now = || if band[0].slow { others(area) } else { seen(ours) };
        unsafe {
            let ours = now();
            if ours.len() > MOST {
                return Vec::new();
            }
            let new = ours != self.ours || again != self.again;
            let every = if self.fresh.elapsed() < RENEW { RENEW_SOON } else { RENEW };
            if new {
                (self.ours, self.again, self.fresh) = (ours, again, Instant::now());
                // Ilk goruntuler hala eski listeyle gelir: yeni acilan cam bir an kendini gosterirdi.
                self.skip = STALE;
            }
            if new || self.told.elapsed() > every {
                self.told = Instant::now();
                let mut v: Vec<HWND> = self.ours.iter().map(|h| HWND(*h as *mut _)).collect();
                if !MagSetWindowFilterList(self.hwnd, MW_FILTERMODE_EXCLUDE, v.len() as i32, v.as_mut_ptr()).as_bool() {
                    // Kendi camimizi kendi icinde gostermektense hic okuma.
                    self.ours.clear();
                    return Vec::new();
                }
            }
            let r = RECT { left: s.left + x, top: s.top + y, right: s.left + x + self.size.0, bottom: s.top + y + self.size.1 };
            SHOT.set(Vec::new());
            let _ = MagSetWindowSource(self.hwnd, r);
        }
        if self.skip > 0 {
            self.skip -= 1;
            return Vec::new();
        }
        if now() != self.ours {
            // Okurken yeni bir pencere cikti, bu goruntude olabilir. Sonraki okuma onu da cikarir.
            self.skip = STALE;
            return Vec::new();
        }
        let mut out = Vec::new();
        for ((w, m), ((left, top), (wide, high))) in band.iter().zip(SHOT.take()).zip(at) {
            let Some(m) = m.filter(|_| wide >= 4 && high >= 4) else { continue };
            let cell = Backdrop::cell_for(wide, high);
            // Ayni ust serit iki yoldan okunur. Gercekten siyah bir sayfada ikisi de siyahtir.
            let strip = (STRIP / cell as i32) as usize * m.width() as usize * 4;
            if hollow(&m.data()[..strip.min(m.data().len())]) && !dark_screen(s.left + left, s.top + top, wide) {
                // Kutuphane arada bos (simsiyah) goruntu verir: cam eski goruntusuyle kalsin.
                continue;
            }
            let last = last.entry(w.id).or_default();
            // Son yollanana gore goze gorunmeyen kipirti cami bosuna yeniletmesin.
            if last.1 == (left, top) && alike(&last.0, m.data()) {
                continue;
            }
            last.1 = (left, top);
            last.0.clear();
            last.0.extend_from_slice(m.data());
            out.push((w.id, (m, cell, (left as f32, top as f32))));
        }
        out
    }
}

/// Bir ekrandaki camlari yatay kusaklara ayirir: ust bardakiler birlikte, dock ayri. Her kusak tek okumadir.
fn bands(mut v: Vec<Want>, wide: i32) -> Vec<Vec<Want>> {
    v.sort_by_key(|w| size(w).0 .1);
    let mut out: Vec<Vec<Want>> = Vec::new();
    for w in v {
        let ((_, t), (_, h)) = size(&w);
        let joins = |b: &&mut Vec<Want>| t + h - size(&b[0]).0 .1 <= BAND && reach(&[&b[..], &[w]].concat()).0 <= wide;
        match out.iter_mut().find(joins) {
            Some(b) => b.push(w),
            None => out.push(vec![w]),
        }
    }
    out
}

/// Windows, ekrana hic cikmamis pencereyi goruntuden cikarma istegini yok sayar ve sonra da hatirlamaz:
/// pencere kendi caminda gorunur, cam kare kare beyazlardi. Bu yuzden yalnizca gorunenler istenir;
/// yenisi gorununce liste degismis olur ve istek yeniden verilir.
fn seen(ours: &[isize]) -> Vec<isize> {
    ours.iter().copied().filter(|h| unsafe { IsWindowVisible(HWND(*h as *mut _)) }.as_bool()).collect()
}

/// `area` uzerine dusen, masaustu disindaki gorunen pencereler (bizimkiler de). Kutuphane en cok `MOST`
/// pencere cikarabildigi icin gorunmeyenler ve baska yerdekiler verilmez.
fn others(area: RECT) -> Vec<isize> {
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let (a, v) = &mut *(l.0 as *mut (RECT, Vec<isize>));
        let mut r = RECT::default();
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() {
            return true.into();
        }
        if r.right - r.left < 2 || r.bottom - r.top < 2 || r.left >= a.right || r.right <= a.left || r.top >= a.bottom || r.bottom <= a.top {
            return true.into();
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        let mut b = [0u16; 32];
        let n = GetClassNameW(h, &mut b) as usize;
        if cloaked == 0 && !matches!(String::from_utf16_lossy(&b[..n]).as_str(), "Progman" | "WorkerW") {
            v.push(h.0 as isize);
        }
        true.into()
    }
    let mut v: (RECT, Vec<isize>) = (area, Vec::new());
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    // One arkaya gecince liste degismis sayilmasin.
    v.1.sort_unstable();
    v.1
}

/// Kusagin sol ust kosesi
fn corner(b: &[Want]) -> (i32, i32) {
    let at = || b.iter().map(|w| size(w).0);
    (at().map(|a| a.0).min().unwrap_or(0), at().map(|a| a.1).min().unwrap_or(0))
}

/// Kusagi okumak icin gereken boy
fn reach(b: &[Want]) -> (i32, i32) {
    let (l, t) = corner(b);
    let at = || b.iter().map(size);
    (at().map(|a| a.0 .0 + a.1 .0).max().unwrap_or(0) - l, at().map(|a| a.0 .1 + a.1 .1).max().unwrap_or(0) - t)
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
        // Ekranin kosesi, kusagin dikey yeri ve oradaki sirasi. Her kusagin buyuteci kendi yerinde durur.
        let mut all: HashMap<(i32, i32, i32, u8), Glass> = HashMap::new();
        let (mut trimmed, mut slim) = (None::<Instant>, false);
        let mut last: HashMap<isize, (Vec<u8>, (i32, i32))> = HashMap::new();
        let (mut wait, mut made, mut walls) = (FAST, 0, false);
        // Araliksiz degisim ne zaman basladi?
        let mut since: Option<Instant> = None;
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
            // Butun duvar kagidini okumak cok yer tutar; is bitince okuyucu tazelenir, bellek geri verilir.
            let whole = o.want.iter().any(|w| w.id < 0);
            if std::mem::replace(&mut walls, whole) && !whole {
                std::process::exit(FRESH);
            }
            let start = Instant::now();
            if checked.elapsed() > Duration::from_secs(10) {
                (battery, checked) = (super::status::battery().is_some_and(|b| !b.charging), start);
            }
            last.retain(|k, _| o.want.iter().any(|w| w.id == *k));
            let mut any = false;
            let mut screens: Vec<(i32, i32)> = o.want.iter().map(|w| (w.screen.left, w.screen.top)).collect();
            screens.sort_unstable();
            screens.dedup();
            let widest = widest();
            let mut groups: Vec<((i32, i32, i32, u8), Vec<Want>)> = Vec::new();
            for (l, t) in screens {
                let mine = |slow: bool| bands(o.want.iter().filter(|w| (w.screen.left, w.screen.top) == (l, t) && w.slow == slow).copied().collect(), widest);
                for b in mine(false).into_iter().chain(mine(true)) {
                    // Seyrek okunanlarin buyuteci ayridir.
                    let slot = corner(&b).1 / BAND + if b[0].slow { 100 } else { 0 };
                    let n = groups.iter().filter(|g| (g.0 .0, g.0 .1, g.0 .2) == (l, t, slot)).count() as u8;
                    groups.push(((l, t, slot, n), b));
                }
            }
            // Cami kalmayan yerin buyuteci bir sure sonra kapanir; dock gizlenip ciktikca yenisi acilmasin.
            all.retain(|k, g| groups.iter().any(|x| x.0 == *k) || g.used.elapsed() < SHRINK);
            for (key, b) in &groups {
                let (s, need) = (b[0].screen, reach(b));
                // Okunamayacak kadar genis cam duvar kagidiyla kalir.
                if need.0 > widest {
                    continue;
                }
                let fit = |n: i32, max: i32| ((n + 64 + GROW - 1) / GROW * GROW).min(max & !1);
                let boy = (fit(need.0, (s.right - s.left).min(widest)), fit(need.1, s.bottom - s.top));
                let small = all.get(key).is_none_or(|g| g.size.0 < need.0 || g.size.1 < need.1);
                if let Some(g) = all.get_mut(key).filter(|g| g.size.0 * g.size.1 <= boy.0 * boy.1 * 2) {
                    g.used = start;
                }
                if small || all.get(key).is_some_and(|g| g.used.elapsed() > SHRINK) {
                    made += 1;
                    if made > MANY {
                        std::process::exit(FRESH);
                    }
                    // Once eskisi kapanir ki ikisi birden yer tutmasin.
                    all.remove(key);
                    all.insert(*key, Glass::new(host, boy)?);
                    (trimmed, slim) = (None, false);
                }
                let Some(g) = all.get_mut(key) else { continue };
                let slow = b[0].slow;
                if slow && g.skip == 0 && g.done.is_some_and(|t| start - t < CALM) {
                    continue;
                }
                // Bir sure okunmamis buyutec once eski goruntusunu verir.
                if g.done.is_some_and(|t| start - t > Duration::from_millis(400)) {
                    g.skip = STALE;
                }
                g.done = Some(start);
                for (id, m) in g.read(b, (&o.ours, o.again), &mut last) {
                    // Duvar kagidinin kipirtisi oteki camlari hizlandirmaz.
                    any |= !slow;
                    write_shot(&mut to, id, &m).ok()?;
                }
                // Atilan goruntuler varken yavaslama: dogrusu hemen gelsin.
                any |= g.skip > 0;
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
            // Kutuphane acilirken bir suru sayfaya bir kez dokunur; onlar RAM'de beklemesin.
            if trimmed.get_or_insert(start).elapsed() > Duration::from_secs(4) && !std::mem::replace(&mut slim, true) {
                super::util::slim();
            }
            // Hareket yoksa giderek seyrekles; okumak uzun suruyorsa bilgisayari yorma.
            if any {
                since.get_or_insert(start);
            } else if wait > STEADY {
                since = None;
            }
            let touched = super::idle() < HANDS;
            wait = pace(since.filter(|_| any).map(|t| t.elapsed()), touched, wait, battery);
            let until = start + wait.max(start.elapsed() * SHARE);
            // Uzun beklerken arada elin farede olup olmadigina bakilir; bakmak bedavaya yakindir.
            loop {
                let s = link.0.lock().unwrap();
                let left = until.saturating_duration_since(Instant::now());
                if s.order != o || left.is_zero() {
                    break;
                }
                let (s, late) = link.1.wait_timeout(s, left.min(SLOW)).unwrap();
                drop(s);
                if !late.timed_out() {
                    (wait, since) = (FAST, None);
                    break;
                }
                if !touched && super::idle() < HANDS {
                    wait = FAST;
                    break;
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
    fn dokunulmayinca_seyrek_okunur() {
        let ms = Duration::from_millis;
        assert_eq!(pace(Some(ms(100)), false, STILL, false), FAST, "ilk tepki hep hizli");
        assert_eq!((pace(Some(ms(5000)), true, FAST, false), pace(Some(ms(5000)), false, FAST, false)), (STEADY, WATCH));
        let rest = |touched| (0..40).fold(FAST, |w, _| pace(None, touched, w, false));
        assert_eq!((rest(true), rest(false)), (SLOW, STILL));
        // Bundan seyrek okunan buyutec once eski goruntusunu verir.
        assert!(STILL < ms(400));
    }

    #[test]
    fn kucuk_kipirti_sayilmaz() {
        let (a, mut b) = (vec![100u8; 1000], vec![102u8; 1000]);
        assert!(alike(&a, &b) && !alike(&a, &b[1..]));
        b[999] = 110;
        assert!(!alike(&a, &b), "tek bir parlak nokta bile sayilir");
    }

    #[test]
    fn istek_ve_goruntu_yolda_bozulmaz() {
        let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d };
        let w = Want { id: 77, rect: r(-1500, 20, -900, 70), screen: r(-2560, -551, 0, 889), slow: true };
        let o = Order { want: vec![w, Want { id: 5, ..w }], ours: vec![1, 77], again: 9 };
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
    fn kendi_goruntusu_taninir() {
        // Cam ustunde yazi gibi duran dikey cizgiler
        let (w, h) = (300usize, 100usize);
        let own: Vec<u8> = (0..w * h).flat_map(|n| { let v = if n % w / 7 % 2 == 0 { 30 } else { 230 }; [v, v, v, 255] }).collect();
        let shot = |f: &dyn Fn(usize, usize) -> u8| {
            let mut m = Pixmap::new(400, 200).unwrap();
            for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                p.copy_from_slice(&[f(n % 400, n / 400), f(n % 400, n / 400), f(n % 400, n / 400), 255]);
            }
            m
        };
        let is = |m: &Pixmap| mirrored(&own, (w, h), m, 1, (48, 48));
        let me = |x: usize, y: usize| if (48..348).contains(&x) && (48..148).contains(&y) { own[((y - 48) * w + x - 48) * 4] } else { 90 };
        assert!(is(&shot(&me)) && is(&shot(&|x, y| me(x, y) / 2 + 100)), "soluk da olsa kendisi");
        assert!(!is(&shot(&|_, _| 20)) && !is(&shot(&|x, _| (x * 255 / 400) as u8)), "duz arka");
        assert!(!is(&shot(&|x, y| ((x * 31 + y * 17) * 2654435761 >> 7) as u8)), "karisik arka");
    }

    #[test]
    fn gizli_pencere_listeye_girmez() {
        unsafe {
            let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("STATIC"), w!(""), WS_POPUP, -32000, -32000, 1, 1, None, None, None, None).unwrap();
            let id = h.0 as isize;
            assert!(seen(&[id]).is_empty(), "daha gorunmedi");
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            assert_eq!(seen(&[id]), [id], "gorununce liste degisir, istek yeniden verilir");
            let _ = DestroyWindow(h);
            assert!(seen(&[id]).is_empty(), "kapanan da cikar");
        }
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

    #[test]
    fn camlar_kusaklara_ayrilir() {
        let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d };
        let w = |id, rect| Want { id, rect, screen: r(0, 0, 1920, 1080), slow: false };
        let v = || vec![w(3, r(420, 960, 1500, 1070)), w(1, r(12, 4, 120, 36)), w(2, r(1400, 4, 1900, 36))];
        assert_eq!(bands(v(), 1200).len(), 3, "cok genis kusak bolunur");
        let b = bands(v(), 1920);
        let ids: Vec<Vec<isize>> = b.iter().map(|b| b.iter().map(|w| w.id).collect()).collect();
        assert_eq!(ids, [vec![1, 2], vec![3]], "ust bardakiler birlikte, dock ayri");
        let (wide, high) = reach(&b[0]);
        assert!(wide > 1800 && high <= BAND);
    }
}
