//! Arka plan degistirme: Buğu'nun sahneleri, kullanicinin resmi ya da videosunun ilk karesi.
//! Ilk degisiklikte eski arka plan saklanir, istenince geri gelir. Isler kendi is parcaciginda yapilir.

use super::{image, net};
use crate::gallery::{self, Query, Shot};
use super::util::{data_dir, take, Target};
use crate::scene::{Scene, Tone};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use tiny_skia::Pixmap;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Out {
    /// Panel icin kucuk resimler
    Previews(Vec<Pixmap>),
    /// Arka plan degisti: sahnenin adi (yoksa bos); `true` = ustunde video oynamaya devam etsin
    Set(String, bool),
    /// Galeri sayfasi: aranan, sayfa, resimler, devami var mi; None = ulasilamadi
    Online(Query, usize, Option<(Vec<(Shot, Pixmap)>, bool)>),
    /// Kullanici bir video secti
    Video(String),
    Fail(&'static str),
}

/// En buyuk eski resim yedegi
const KEEP: u64 = 60 << 20;

fn run(ui: Target, msg: u32, tx: Sender<Out>, f: impl FnOnce() -> Option<Out> + Send + 'static) {
    let _ = std::thread::Builder::new().name("arkaplan".into()).stack_size(1 << 20).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        if let Some(o) = f() {
            if tx.send(o).is_ok() {
                ui.post(msg);
            }
        }
    });
}

fn desk() -> Option<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ok() }
}

/// Yalnizca bu ekran; None = hepsi
pub type Only = Option<RECT>;

/// Bagli ekranlar: (kimlik, boy)
fn monitors(d: &IDesktopWallpaper, only: Only) -> Vec<(HSTRING, (u32, u32))> {
    let mut v = Vec::new();
    unsafe {
        for i in 0..d.GetMonitorDevicePathCount().unwrap_or(0) {
            let Ok(id) = d.GetMonitorDevicePathAt(i) else { continue };
            let id = HSTRING::from(take(id));
            // Cikarilmis ekranlar da listede durur ama yeri okunmaz.
            if let Ok(r) = d.GetMonitorRECT(&id) {
                if r.right > r.left && r.bottom > r.top && only.is_none_or(|o| o == r) {
                    v.push((id, ((r.right - r.left) as u32, (r.bottom - r.top) as u32)));
                }
            }
        }
    }
    v
}

fn old_file() -> PathBuf {
    data_dir().join("eski_arkaplan.txt")
}

pub fn has_old() -> bool {
    old_file().exists()
}

/// Bizden onceki arka plani bir kez saklar. Resmin kendisi de kopyalanir; asli silinmis olabilir.
fn remember(d: &IDesktopWallpaper) {
    if has_old() {
        return;
    }
    let mut s = format!("konum\t{}\n", unsafe { d.GetPosition() }.map_or(DWPOS_FILL.0, |p| p.0));
    for (n, (id, _)) in monitors(d, None).into_iter().enumerate() {
        let path = unsafe { d.GetWallpaper(&id) }.map(take).unwrap_or_default();
        let ext = Path::new(&path).extension().map_or("jpg".into(), |e| e.to_string_lossy().into_owned());
        let copy = data_dir().join(format!("eski_arkaplan_{n}.{ext}"));
        let small = std::fs::metadata(&path).is_ok_and(|m| m.len() < KEEP);
        let kept = small && std::fs::copy(&path, &copy).is_ok();
        s += &format!("{}\t{path}\t{}\n", id.to_string_lossy(), if kept { copy.to_string_lossy() } else { "".into() });
    }
    let _ = std::fs::write(old_file(), s);
}

/// Saklanan arka plani geri koyar.
pub fn restore(ui: Target, msg: u32, tx: Sender<Out>) {
    run(ui, msg, tx, || {
        let s = std::fs::read_to_string(old_file()).ok()?;
        let d = desk()?;
        for l in s.lines() {
            let p: Vec<&str> = l.split('\t').collect();
            match p.as_slice() {
                ["konum", n] => drop(unsafe { d.SetPosition(DESKTOP_WALLPAPER_POSITION(n.parse().unwrap_or(DWPOS_FILL.0))) }),
                [id, path, copy] => {
                    let file = [path, copy].into_iter().find(|f| !f.is_empty() && Path::new(f).exists());
                    unsafe {
                        let _ = match file {
                            Some(f) => d.SetWallpaper(&HSTRING::from(*id), &HSTRING::from(*f)),
                            // Eskiden duz renkti
                            None => d.SetWallpaper(&HSTRING::from(*id), w!("")),
                        };
                    }
                }
                _ => {}
            }
        }
        // Yeni bir degisiklikte o anki arka plan yeniden saklansin.
        let _ = std::fs::remove_file(old_file());
        Some(Out::Set(String::new(), false))
    });
}

/// Ayni ada yazilan dosyayi Windows eski sanip okumayabilir; her seferinde yeni ad verilir.
fn fresh(n: usize) -> PathBuf {
    let dir = data_dir().join("arkaplan");
    let _ = std::fs::create_dir_all(&dir);
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    dir.join(format!("{t}_{n}.jpg"))
}

/// Hicbir ekranda kullanilmayan resimlerimizi siler.
fn sweep(keep: &[PathBuf]) {
    let mut keep = keep.to_vec();
    if let Some(d) = desk() {
        // Tek ekrana konan arka plan otekinin resmini goturmesin.
        keep.extend(monitors(&d, None).iter().filter_map(|(id, _)| Some(PathBuf::from(take(unsafe { d.GetWallpaper(id) }.ok()?)))));
    }
    for f in std::fs::read_dir(data_dir().join("arkaplan")).into_iter().flatten().flatten() {
        if !keep.contains(&f.path()) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// Eski usul: butun ekranlara tek resim. Yeni arabirim yoksa kullanilir.
fn plain(file: &Path) -> bool {
    let mut name: Vec<u16> = file.to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(name.as_mut_ptr() as *mut _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE).is_ok() }
}

/// Her ekran icin kendi boyunda resim hazirlayip koyar.
fn apply(only: Only, make: impl Fn((u32, u32)) -> Option<Vec<u8>>) -> bool {
    let Some(d) = desk() else {
        let size = unsafe { (GetSystemMetrics(SM_CXSCREEN) as u32, GetSystemMetrics(SM_CYSCREEN) as u32) };
        let f = fresh(0);
        let ok = make(size).is_some_and(|j| std::fs::write(&f, j).is_ok()) && plain(&f);
        if ok {
            sweep(&[f]);
        }
        return ok;
    };
    remember(&d);
    let (mut done, mut ok): (Vec<((u32, u32), PathBuf)>, bool) = (Vec::new(), false);
    for (n, (id, size)) in monitors(&d, only).into_iter().enumerate() {
        let file = match done.iter().find(|x| x.0 == size) {
            Some(x) => x.1.clone(),
            None => {
                let f = fresh(n);
                let Some(jpg) = make(size) else { continue };
                if std::fs::write(&f, jpg).is_err() {
                    continue;
                }
                done.push((size, f.clone()));
                f
            }
        };
        ok |= unsafe { d.SetWallpaper(&id, &HSTRING::from(file.as_os_str())) }.is_ok();
    }
    if ok {
        let _ = unsafe { d.SetPosition(DWPOS_FILL) };
        sweep(&done.into_iter().map(|x| x.1).collect::<Vec<_>>());
    }
    ok
}

pub fn scene(ui: Target, msg: u32, tx: Sender<Out>, n: usize, tone: Tone, only: Only) {
    let Some((s, name)) = Scene::ALL.get(n).copied() else { return };
    run(ui, msg, tx, move || {
        let ok = apply(only, |(w, h)| image::jpeg(&s.render(w, h, &tone), w, h, 0.95));
        Some(if ok { Out::Set(name.into(), false) } else { Out::Fail("Arka plan değiştirilemedi") })
    });
}

pub fn previews(ui: Target, msg: u32, tx: Sender<Out>, size: (u32, u32), tone: Tone) {
    run(ui, msg, tx, move || {
        let one = |s: Scene| {
            // Iki kat cizip kucultmek: ince cizgiler titremesin.
            let big = image::pixmap(s.render(size.0 * 2, size.1 * 2, &tone), size.0 * 2, size.1 * 2)?;
            let mut out = Pixmap::new(size.0, size.1)?;
            let q = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
            out.draw_pixmap(0, 0, big.as_ref(), &q, tiny_skia::Transform::from_scale(0.5, 0.5), None);
            Some(out)
        };
        Some(Out::Previews(Scene::ALL.iter().filter_map(|s| one(s.0)).collect()))
    });
}

/// Windows'un dosya secme penceresi; Buğu bu sirada calismaya devam eder.
pub fn pick(ui: Target, msg: u32, tx: Sender<Out>, video: bool, only: Only) {
    run(ui, msg, tx, move || {
        let path = choose(video)?;
        if video {
            return Some(Out::Video(path));
        }
        let ok = desk().is_some_and(|d| {
            remember(&d);
            let ok = set(&d, only, &HSTRING::from(&path));
            if ok {
                let _ = unsafe { d.SetPosition(DWPOS_FILL) };
                sweep(&[]);
            }
            ok
        });
        Some(if ok { Out::Set(String::new(), false) } else { Out::Fail("Bu resim kullanılamadı") })
    });
}

fn choose(video: bool) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let kind = if video {
            COMDLG_FILTERSPEC { pszName: w!("Videolar"), pszSpec: w!("*.mp4;*.m4v;*.mov;*.webm;*.mkv;*.wmv;*.avi") }
        } else {
            COMDLG_FILTERSPEC { pszName: w!("Resimler"), pszSpec: w!("*.jpg;*.jpeg;*.png;*.bmp;*.webp;*.heic;*.avif;*.jfif") }
        };
        d.SetFileTypes(&[kind]).ok()?;
        let _ = d.SetTitle(&HSTRING::from(&*crate::lang::tr(if video { "Arka plan videosu seç" } else { "Arka plan resmi seç" })));
        d.SetOptions(FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST).ok()?;
        d.Show(None).ok()?;
        Some(take(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?))
    }
}

/// "https://makine/yol" -> (makine, yol)
fn parts(url: &str) -> Option<(&str, &str)> {
    let r = url.strip_prefix("https://")?;
    r.find('/').map(|n| r.split_at(n))
}

/// Galeriden bir sayfa: once liste, sonra yalnizca gorunecek kucuk resimler.
pub fn browse(ui: Target, msg: u32, tx: Sender<Out>, query: Query, liked: Vec<Shot>, view: usize, size: (u32, u32), screen: (u32, u32)) {
    const SHOW: usize = crate::ui::walls::VIEW;
    /// Servisin bir sayfada verdigi resim
    const PER: usize = 24;
    run(ui, msg, tx, move || {
        // Favoriler listeden gelir; yalnizca kucuk resimleri indirilir.
        let page = if query.liked { 0 } else { view * SHOW / PER };
        let got = if query.liked { Some(liked) } else { None };
        let got = got.or_else(|| net::get("desktop-widget", gallery::HOST, &gallery::path(&query, page as u32 + 1, screen)).ok().and_then(|s| gallery::read(&s)));
        let Some(all) = got else { return Some(Out::Online(query, view, None)) };
        let from = view * SHOW - page * PER;
        let more = all.len() > from + SHOW || (!query.liked && all.len() == PER);
        let mine: Vec<Shot> = all.into_iter().skip(from).take(SHOW).collect();
        let shots = std::thread::scope(|s| {
            let jobs: Vec<_> = mine
                .into_iter()
                .map(|shot| {
                    s.spawn(move || {
                        unsafe {
                            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                        }
                        let (host, path) = parts(&shot.thumb)?;
                        let p = image::fitted(&net::fetch(host, path, 4 << 20)?, size.0, size.1)?;
                        Some((shot, p))
                    })
                })
                .collect();
            jobs.into_iter().filter_map(|j| j.join().ok().flatten()).collect()
        });
        Some(Out::Online(query, view, Some((shots, more))))
    });
}

/// Galerideki resmi indirip butun ekranlara koyar.
pub fn download(ui: Target, msg: u32, tx: Sender<Out>, shot: Shot, only: Only) {
    run(ui, msg, tx, move || {
        let ok = parts(&shot.full).and_then(|(h, p)| net::fetch(h, p, 60 << 20)).is_some_and(|b| {
            // Resim oldugundan emin olmadan arka plan yapma.
            image::fitted(&b, 16, 9).is_some() && put(&b, if shot.full.ends_with(".png") { "png" } else { "jpg" }, only)
        });
        Some(if ok { Out::Set(String::new(), false) } else { Out::Fail("Resim indirilemedi") })
    });
}

fn set(d: &IDesktopWallpaper, only: Only, file: &HSTRING) -> bool {
    match only {
        None => unsafe { d.SetWallpaper(PCWSTR::null(), file) }.is_ok(),
        Some(_) => monitors(d, only).iter().any(|(id, _)| unsafe { d.SetWallpaper(id, file) }.is_ok()),
    }
}

fn put(bytes: &[u8], ext: &str, only: Only) -> bool {
    let f = fresh(0).with_extension(ext);
    if std::fs::write(&f, bytes).is_err() {
        return false;
    }
    let ok = match desk() {
        Some(d) => {
            remember(&d);
            let ok = set(&d, only, &HSTRING::from(f.as_os_str()));
            let _ = unsafe { d.SetPosition(DWPOS_FILL) };
            ok
        }
        None => plain(&f),
    };
    if ok {
        sweep(&[f]);
    }
    ok
}

/// Videonun bir karesi asil arka plan olur: camlar rengini oradan alir, video durunca da o gorunur.
pub fn frame_of(ui: Target, msg: u32, tx: Sender<Out>, path: String) {
    run(ui, msg, tx, move || {
        let p = image::picture(&path, 2560)?;
        let jpg = image::jpeg(p.data(), p.width(), p.height(), 0.92)?;
        apply(None, |_| Some(jpg.clone())).then(|| Out::Set(String::new(), true))
    });
}
