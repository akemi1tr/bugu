//! Kendiliginden guncelleme. Releases'taki yeni exe indirilir, GitHub'in verdigi SHA-256 ozetiyle
//! karsilastirilir ve calisan programa dokunmadan yanina konur. Gecis, program yeniden acilirken olur:
//! yan islemler (`--mercek` gibi) hicbir zaman baska surumden acilmaz.

use super::net;
use super::util::Target;
use crate::json::Json;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use windows::Win32::Security::Cryptography::*;

pub const NOW: &str = env!("CARGO_PKG_VERSION");
pub const PAGE: &str = "https://github.com/akemi1tr/bugu/releases/latest";
const HOST: &str = "github.com";
const FILES: &str = "/akemi1tr/bugu/releases/download/";
/// Kurulum dosyasi ile program ayni exe'dir; adi degisince Buğu olur.
const NAMES: [&str; 2] = ["Bugu-Setup.exe", "bugu.exe"];
const LIMIT: usize = 60 << 20;

type Version = (u32, u32, u32);

#[derive(Debug, PartialEq)]
pub enum Out {
    /// Indi, yerine konmayi bekliyor
    Ready(String),
    /// Yeni surum var ama klasore yazilamiyor; elle indirilmeli
    Manual(String),
    /// Yeni surum yok
    None,
    /// Ulasilamadi ya da inen dosya bozuk; birazdan yeniden
    Failed,
}

fn version(s: &str) -> Option<Version> {
    let mut p = s.trim().trim_start_matches('v').split('.').map(|n| n.parse().ok());
    let v = (p.next()??, p.next()??, p.next()??);
    p.next().is_none().then_some(v)
}

fn newer(s: &str, than: &str) -> bool {
    version(s).zip(version(than)).is_some_and(|(a, b)| a > b)
}

/// Yayimdaki exe
#[derive(Debug, PartialEq)]
struct Found {
    version: String,
    path: String,
    sum: String,
}

/// GitHub'in cevabi. Adres bizim depomuz degilse ya da ozeti yoksa alinmaz.
fn read(src: &str) -> Option<Found> {
    let j = Json::parse(src)?;
    let version = j.get("tag_name").text()?.trim_start_matches('v').to_string();
    self::version(&version)?;
    let a = NAMES.iter().find_map(|n| j.get("assets").list().iter().find(|a| a.get("name").text() == Some(n)))?;
    let path = a.get("browser_download_url").text()?.strip_prefix("https://")?.strip_prefix(HOST)?;
    let sum = a.get("digest").text()?.strip_prefix("sha256:")?.to_lowercase();
    (path.starts_with(FILES) && !path.contains("..") && sum.len() == 64).then(|| Found { version, path: path.into(), sum })
}

fn sha256(data: &[u8]) -> Option<String> {
    let mut out = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) }.is_ok().then(|| out.iter().map(|b| format!("{b:02x}")).collect())
}

/// Indirilen surumun bekledigi dosya; surumu adinda yazar.
fn staged(exe: &Path, version: &str) -> PathBuf {
    exe.with_file_name(format!("bugu-{version}.yeni.exe"))
}

fn old(exe: &Path) -> PathBuf {
    exe.with_file_name("bugu.eski.exe")
}

/// Bekleyen dosyalar: surum ve yer
fn waiting(exe: &Path) -> Vec<(String, PathBuf)> {
    let Some(d) = exe.parent().and_then(|d| std::fs::read_dir(d).ok()) else { return Vec::new() };
    d.flatten()
        .filter_map(|f| Some((f.file_name().to_str()?.strip_prefix("bugu-")?.strip_suffix(".yeni.exe")?.to_string(), f.path())))
        .filter(|f| version(&f.0).is_some())
        .collect()
}

fn check(exe: &Path, now: &str) -> Out {
    let Some(f) = net::get("desktop-widget", "api.github.com", "/repos/akemi1tr/bugu/releases/latest").ok().and_then(|s| read(&s)) else { return Out::Failed };
    if !newer(&f.version, now) {
        return Out::None;
    }
    let to = staged(exe, &f.version);
    if to.exists() {
        return Out::Ready(f.version);
    }
    let Some(data) = net::fetch(HOST, &f.path, LIMIT) else { return Out::Failed };
    if !data.starts_with(b"MZ") || sha256(&data).as_deref() != Some(&f.sum) {
        return Out::Failed;
    }
    // Yarim yazilan dosya hazir sayilmasin: once yan ada yazilir, diske inince adi degisir.
    let half = exe.with_file_name("bugu.inen");
    let ok = std::fs::File::create(&half).and_then(|mut f| std::io::Write::write_all(&mut f, &data).and_then(|_| f.sync_all())).is_ok();
    if ok && std::fs::rename(&half, &to).is_ok() {
        waiting(exe).into_iter().filter(|w| w.0 != f.version).for_each(|w| drop(std::fs::remove_file(w.1)));
        return Out::Ready(f.version);
    }
    let _ = std::fs::remove_file(&half);
    Out::Manual(f.version)
}

/// Arkada bakar; sonuc `tx`e gelir.
pub fn start(ui: Target, msg: u32, tx: Sender<Out>) {
    let _ = std::thread::Builder::new().name("guncelleme".into()).stack_size(512 << 10).spawn(move || {
        let Ok(exe) = std::env::current_exe() else { return };
        if tx.send(check(&exe, NOW)).is_ok() {
            ui.post(msg);
        }
    });
}

/// Bekleyen yeni surum varsa exe'nin yerine koyar. Calisan exe silinemez ama adi degistirilebilir.
fn swap(exe: &Path, now: &str) -> bool {
    let mut all = waiting(exe);
    all.sort_by_key(|w| version(&w.0));
    let best = all.pop().filter(|w| newer(&w.0, now));
    // Elle daha yenisi konmussa eskiye donulmez.
    all.into_iter().for_each(|w| drop(std::fs::remove_file(w.1)));
    let Some((_, new)) = best else {
        waiting(exe).into_iter().for_each(|w| drop(std::fs::remove_file(w.1)));
        return false;
    };
    let old = old(exe);
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(exe, &old).is_err() {
        return false;
    }
    if std::fs::rename(&new, exe).is_err() {
        let _ = std::fs::rename(&old, exe);
        return false;
    }
    true
}

/// Yeni surume gecer: yerine koyar ve acar. True ise bu surum hemen kapanmalidir.
pub fn renew() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    if !swap(&exe, NOW) {
        return false;
    }
    if std::process::Command::new(&exe).arg("--yeni").spawn().is_ok() {
        return true;
    }
    // Acilamadi: eskisi geri konur.
    let (old, bad) = (old(&exe), exe.with_file_name("bugu.bozuk"));
    let _ = std::fs::rename(&exe, &bad).and_then(|_| std::fs::rename(&old, &exe));
    let _ = std::fs::remove_file(bad);
    false
}

/// Onceki surumun dosyasini siler. Bu surum yeni konduysa true.
pub fn tidy() -> bool {
    std::env::current_exe().is_ok_and(|exe| std::fs::remove_file(old(&exe)).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bugu-deneme-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn surumler_karsilastirilir() {
        assert!(newer("0.1.10", "0.1.9") && newer("v1.0.0", "0.9.9"));
        assert!(!newer("0.1.1", "0.1.1") && !newer("0.1.0", "0.1.1") && !newer("0.2", "0.1.1") && !newer("0.2.0-deneme", "0.1.1"));
        assert!(version(NOW).is_some());
    }

    #[test]
    fn yalnizca_bizim_ozetli_dosya_alinir() {
        let make = |url: &str, sum: &str| format!(r#"{{"tag_name":"v0.3.0","assets":[{{"name":"Bugu.zip"}},{{"name":"bugu.exe","browser_download_url":"{url}","digest":"{sum}"}}]}}"#);
        let (url, sum) = ("https://github.com/akemi1tr/bugu/releases/download/v0.3.0/bugu.exe", format!("sha256:{}", "A".repeat(64)));
        let f = read(&make(url, &sum)).unwrap();
        assert_eq!((f.version.as_str(), f.path.as_str(), f.sum), ("0.3.0", "/akemi1tr/bugu/releases/download/v0.3.0/bugu.exe", "a".repeat(64)));
        for (u, s) in [("https://github.com/baska/bugu/releases/download/v0.3.0/bugu.exe", sum.as_str()), ("https://github.com.kotu.com/akemi1tr/bugu/releases/download/x", &sum), ("http://github.com/akemi1tr/bugu/releases/download/x", &sum), (url, ""), (url, "sha256:12")] {
            assert_eq!(read(&make(u, s)), None, "{u} {s}");
        }
        assert_eq!(read("{}"), None);
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn yeni_surum_yerine_konur() {
        let d = folder("yer");
        let exe = d.join("bugu.exe");
        let put = |p: &Path, s: &str| std::fs::write(p, s).unwrap();
        let get = |p: &Path| std::fs::read_to_string(p).ok();
        put(&exe, "eski");
        assert!(!swap(&exe, "0.1.0") && get(&exe).unwrap() == "eski", "bekleyen yoksa dokunulmaz");
        put(&staged(&exe, "0.1.2"), "iki");
        put(&staged(&exe, "0.1.10"), "on");
        assert!(swap(&exe, "0.1.0"));
        assert_eq!((get(&exe).unwrap().as_str(), get(&old(&exe)).unwrap().as_str(), waiting(&exe).len()), ("on", "eski", 0));
        // Elle daha yenisi konmus: bekleyen eski kalir ve silinir.
        put(&staged(&exe, "0.1.5"), "bes");
        assert!(!swap(&exe, "0.2.0"));
        assert_eq!((get(&exe).unwrap().as_str(), waiting(&exe).len()), ("on", 0));
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Gercek yayimdan indirir: `cargo test guncelleme_iner -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn guncelleme_iner() {
        let d = folder("inen");
        let exe = d.join("bugu.exe");
        let out = check(&exe, "0.0.1");
        println!("{out:?} {:?}", waiting(&exe).iter().map(|w| std::fs::metadata(&w.1).unwrap().len()).collect::<Vec<_>>());
        assert!(matches!(&out, Out::Ready(v) if waiting(&exe)[0].0 == *v));
        assert_eq!(check(&exe, "99.0.0"), Out::None);
        std::fs::remove_dir_all(d).unwrap();
    }
}
