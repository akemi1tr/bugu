//! Dosya aramasi: Windows'un kendi arama dizinine sorulur, disk taranmaz. Bir is parcacigi arama kutusu
//! acikken bekler; hizli yazarken yalnizca son yazilan sorulur.

use super::util::*;
use super::worker;
use crate::state::FileHit;
use crate::ui::launcher::fold;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use windows::core::{w, Interface, GUID, HSTRING};
use windows::Win32::System::Com::*;
use windows::Win32::System::Search::*;

/// Yazilan, bulunanlar
pub type Found = (String, Vec<FileHit>);

pub struct Finder {
    tx: Sender<String>,
    pub rx: Receiver<Found>,
}

impl Finder {
    pub fn ask(&self, q: &str) {
        let _ = self.tx.send(q.to_string());
    }
}

const SHOW: usize = 12;

pub fn start(ui: Target, msg: u32) -> Finder {
    let (tx, asked) = channel::<String>();
    let (out, rx) = channel();
    let _ = std::thread::Builder::new().name("dosyalar".into()).stack_size(1 << 20).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut db = None;
        let mut kept: Option<String> = None;
        while let Some(mut q) = kept.take().or_else(|| asked.recv().ok()) {
            std::thread::sleep(Duration::from_millis(50));
            while let Ok(next) = asked.try_recv() {
                q = next;
            }
            let all = seek(&mut db, &q, false);
            let few = all.len() < 5;
            if out.send((q.clone(), all)).is_err() {
                return;
            }
            ui.post(msg);
            // Yavas olan ikinci arama ancak yazma durunca yapilir; o sirada yazilan harf beklemesin.
            if !few || q.chars().count() < 3 {
                continue;
            }
            match asked.recv_timeout(Duration::from_millis(350)) {
                Ok(next) => kept = Some(next),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                Err(_) => {
                    let all = seek(&mut db, &q, true);
                    if out.send((q, all)).is_err() {
                        return;
                    }
                    ui.post(msg);
                }
            }
        }
    });
    Finder { tx, rx }
}

/// Sorguya giren kelimeler: yalnizca harf ve rakam kalir, tirnak gibi isaretler SQL'e hic ulasmaz.
fn words(q: &str) -> Vec<String> {
    q.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).take(6).map(str::to_string).collect()
}

/// `deep`: kelimenin ortasinda gecenler de; bir saniye surebilir.
fn seek(db: &mut Option<IDBCreateCommand>, q: &str, deep: bool) -> Vec<FileHit> {
    let all = words(q);
    if all.iter().map(|w| w.chars().count()).sum::<usize>() < 2 {
        return Vec::new();
    }
    let mut ask = |test: &str, more: &str, top: u32| -> Vec<(String, String)> {
        let sql = format!("SELECT TOP {top} System.ItemUrl, System.ItemType FROM SystemIndex WHERE SCOPE='file:' AND {test}{more} ORDER BY System.DateModified DESC");
        if db.is_none() {
            *db = open().ok();
        }
        let r = db.as_ref().map(|d| run(d, &sql));
        // Arama hizmeti yeniden baslamis olabilir: bir sonraki soruda yeniden baglanilir.
        r.and_then(|r| r.map_err(|_| *db = None).ok()).unwrap_or_default()
    };
    let start = all.iter().map(|w| format!("CONTAINS(System.FileName,'\"{w}*\"')")).collect::<Vec<_>>().join(" AND ");
    // Programlar ayri sorulur: binlerce derleme dosyasinin arasinda kaybolmasin.
    let mut v = ask(&start, " AND (System.ItemType='.exe' OR System.ItemType='.lnk' OR System.ItemType='Directory')", 150);
    v.extend(ask(&start, "", 200));
    if deep {
        let mid = all.iter().map(|w| format!("System.FileName LIKE '%{w}%'")).collect::<Vec<_>>().join(" AND ");
        v.extend(ask(&mid, "", 60));
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    rank(v, q, &worker::load_uses(), &home)
}

/// Uygulamalarin kendi urettigi, aranan sey olmayan klasorler
const JUNK: [&str; 14] = ["target", "node_modules", "deps", "build", "obj", "debug", "incremental", "appdata", "cache", "__pycache__", "site-packages", "vendor", "$recycle.bin", "temp"];
const DULL: [&str; 20] = ["d", "o", "obj", "exp", "lib", "rlib", "rmeta", "pdb", "ilk", "lock", "tmp", "log", "map", "dll", "sys", "dat", "bin", "cache", "etag", "manifest"];

fn path(url: &str) -> Option<String> {
    let p = url.strip_prefix("file:")?.replace('/', "\\");
    (p.get(1..3) == Some(":\\") || p.starts_with("\\\\")).then_some(p)
}

fn points(name: &str, kind: &str, dirs: &[&str], words: &[String]) -> Option<i32> {
    let n = fold(name);
    if !words.iter().all(|w| n.contains(w.as_str())) {
        return None;
    }
    let (stem, ext) = if kind == "Directory" { (n.as_str(), "") } else { n.rsplit_once('.').unwrap_or((&n, "")) };
    let q = words.join(" ");
    let starts = |w: &String| stem.split(|c: char| !c.is_alphanumeric()).any(|p| p.starts_with(w.as_str()));
    let mut s = if stem == q { 500 } else if stem.starts_with(&words[0]) { 300 } else if words.iter().all(starts) { 200 } else { 60 };
    s += match ext {
        "exe" | "lnk" | "url" | "appref-ms" => 160,
        _ if kind == "Directory" => 90,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "jpg" | "jpeg" | "png" | "webp" | "gif" | "mp4" | "mkv" | "mp3" | "flac" | "wav" | "zip" | "rar" | "7z" | "iso" | "psd" => 60,
        e if DULL.contains(&e) => -250,
        _ => 0,
    };
    if n.starts_with('.') || n.starts_with("~$") {
        s -= 300;
    }
    if dirs.iter().any(|d| JUNK.contains(&d.to_lowercase().as_str()) || d.starts_with('.')) {
        s -= 350;
    }
    Some(s - (stem.chars().count().min(60) as i32) - 6 * dirs.len().min(12) as i32)
}

fn rank(all: Vec<(String, String)>, q: &str, uses: &HashMap<String, u32>, home: &str) -> Vec<FileHit> {
    let words: Vec<String> = words(q).iter().map(|w| fold(w)).collect();
    let mut v: Vec<(i32, FileHit)> = Vec::new();
    for (url, kind) in all {
        let Some(p) = path(&url).filter(|p| !v.iter().any(|h| h.1.path == *p)) else { continue };
        let Some((dir, name)) = p.rsplit_once('\\') else { continue };
        let short = if !home.is_empty() { dir.strip_prefix(home).unwrap_or(dir) } else { dir };
        let dirs: Vec<&str> = short.split('\\').filter(|d| !d.is_empty()).collect();
        let Some(s) = points(name, &kind, &dirs, &words) else { continue };
        let place = if dirs.is_empty() { "Kullanıcı klasörün".into() } else { dirs.join(" › ") };
        let shown = name.strip_suffix(".lnk").unwrap_or(name).to_string();
        let used = uses.get(&p).copied().unwrap_or(0).min(20) as i32 * 25;
        v.push((s + used, FileHit { name: shown, place, path: p }));
    }
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().take(SHOW).map(|h| h.1).collect()
}

const INIT: GUID = GUID::from_u128(0x2206cdb0_19c1_11d1_89e0_00c04fd7a829);
const PLAIN: GUID = GUID::from_u128(0xc8b521fb_5cf3_11ce_ade5_00aa0044773d);

fn open() -> windows::core::Result<IDBCreateCommand> {
    unsafe {
        let init: IDataInitialize = CoCreateInstance(&INIT, None, CLSCTX_INPROC_SERVER)?;
        let mut src = None;
        init.GetDataSource(None, CLSCTX_INPROC_SERVER.0, w!("provider=Search.CollatorDSO;Extended Properties=\"Application=Windows\""), &IDBInitialize::IID, &mut src)?;
        let src = src.ok_or_else(windows::core::Error::empty)?;
        src.cast::<IDBInitialize>()?.Initialize()?;
        src.cast::<IDBCreateSession>()?.CreateSession(None, &IDBCreateCommand::IID)?.cast()
    }
}

/// Bir satirin iki sutunu
#[repr(C)]
struct Row {
    state: [u32; 2],
    url: [u16; 1024],
    kind: [u16; 64],
}

fn run(db: &IDBCreateCommand, sql: &str) -> windows::core::Result<Vec<(String, String)>> {
    const TEXT: u16 = 130;
    unsafe {
        let c: ICommandText = db.CreateCommand(None, &ICommandText::IID)?.cast()?;
        c.SetCommandText(&PLAIN, &HSTRING::from(sql))?;
        let mut set = None;
        c.Execute(None, &IRowset::IID, None, None, Some(&mut set))?;
        let set: IRowset = set.ok_or_else(windows::core::Error::empty)?.cast()?;
        let bind = |n: usize, value: usize, max: usize| DBBINDING {
            iOrdinal: n,
            obValue: value,
            obStatus: std::mem::offset_of!(Row, state) + (n - 1) * 4,
            // Deger ve durum
            dwPart: 1 | 4,
            cbMaxLen: max * 2,
            wType: TEXT,
            ..Default::default()
        };
        let cols = [bind(1, std::mem::offset_of!(Row, url), 1024), bind(2, std::mem::offset_of!(Row, kind), 64)];
        let read: IAccessor = set.cast()?;
        let mut key = HACCESSOR::default();
        read.CreateAccessor(2, cols.len(), cols.as_ptr(), size_of::<Row>(), &mut key, None)?;
        let mut out = Vec::new();
        let mut row: Box<Row> = Box::new(std::mem::zeroed());
        loop {
            const N: usize = 50;
            let mut rows = [0usize; N];
            // Islev tek bir isaretci bekler; istenen satir sayisi dilimin boyundan okunur.
            let mut to = [std::ptr::null_mut::<usize>(); N];
            to[0] = rows.as_mut_ptr();
            let mut n = 0;
            let more = set.GetNextRows(0, 0, &mut n, &mut to);
            for h in &rows[..n.min(N)] {
                (row.url[0], row.kind[0]) = (0, 0);
                if set.GetData(*h, key, &mut *row as *mut Row as *mut _).is_ok() && row.state[0] == 0 {
                    out.push((from_buf(&row.url), if row.state[1] == 0 { from_buf(&row.kind) } else { String::new() }));
                }
            }
            if n > 0 {
                let _ = set.ReleaseRows(n, rows.as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            if more.is_err() || n < N {
                break;
            }
        }
        let _ = read.ReleaseAccessor(key, None);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_copun_onune_gecer() {
        let row = |p: &str, k: &str| (format!("file:C:/Users/x/{p}"), k.to_string());
        let all = vec![
            row("Documents/Vodka-Build/target/release/deps/vodka.exe", ".exe"), row("Documents/VODKA-0.7/app/.vodka-install.lock", ".lock"), row("Documents/VODKA-0.7", "Directory"),
            row("Documents/VODKA-0.7/app/vodka.exe", ".exe"), row("Downloads/vodka-win64.zip", ".zip"), row("Documents/VODKA-0.7/app/vodka.exe", ".exe"), row("Desktop/baska.txt", ".txt"),
        ];
        let v = rank(all.clone(), "Vodka", &HashMap::new(), "C:\\Users\\x");
        assert_eq!((v[0].name.as_str(), v[0].place.as_str()), ("vodka.exe", "Documents › VODKA-0.7 › app"));
        assert_eq!(v[0].path, "C:\\Users\\x\\Documents\\VODKA-0.7\\app\\vodka.exe");
        assert_eq!(v.iter().map(|h| h.name.as_str()).collect::<Vec<_>>()[1..3], ["VODKA-0.7", "vodka-win64.zip"]);
        assert_eq!(v.len(), 5, "ayni dosya bir kez, uymayan hic");
        assert!(v.last().unwrap().name.starts_with(".vodka"));
        let uses = HashMap::from([("C:\\Users\\x\\Downloads\\vodka-win64.zip".to_string(), 20)]);
        assert_eq!(rank(all, "vodka", &uses, "")[0].name, "vodka-win64.zip", "cok acilan one gecer");
    }

    #[test]
    fn sorguya_isaret_girmez() {
        assert_eq!(words("a' OR 1=1; \"DROP\" ışık*"), ["a", "OR", "1", "1", "DROP", "ışık"]);
        assert!(words("'\"%*").is_empty());
        assert_eq!(path("mapi://x"), None);
    }

    /// Gercek dizine sorar: `BUGU_ARA=vodka cargo test dosya_arar -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn dosya_arar() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut db = None;
        for q in std::env::var("BUGU_ARA").unwrap().split(',') {
            let t = std::time::Instant::now();
            let v = seek(&mut db, q, false);
            println!("ARA {q}: {} ms, {} sonuc", t.elapsed().as_millis(), v.len());
            v.iter().take(7).for_each(|h| println!("ARA    {} | {}", h.name, h.place));
        }
    }
}
