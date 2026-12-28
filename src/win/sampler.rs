//! Sistem paneli olcumu. Yalnizca panel acikken yasayan bir is parcacigi;
//! saniyede bir tek bir sistem cagrisiyla butun islemleri okur.

use super::image;
use super::util::*;
use crate::state::{Proc, Sys, HISTORY};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;
use windows::core::{s, w};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

/// Windows'un ayakta kalmasi icin gerekli islemler.
const SYSTEM: &[&str] = &[
    "explorer.exe", "dwm.exe", "csrss.exe", "winlogon.exe", "wininit.exe", "sihost.exe", "fontdrvhost.exe",
    "ctfmon.exe", "taskhostw.exe", "runtimebroker.exe", "svchost.exe", "startmenuexperiencehost.exe",
    "shellexperiencehost.exe", "searchhost.exe", "textinputhost.exe", "applicationframehost.exe", "shellhost.exe",
    "lockapp.exe", "logonui.exe", "dllhost.exe", "conhost.exe", "lsass.exe", "services.exe", "smss.exe",
    "system", "registry", "memory compression", "secure system", "bugu.exe",
];

pub struct Sampler {
    _stop: Sender<()>,
    pub out: Arc<Mutex<Sys>>,
}

struct Raw {
    pid: u32,
    session: u32,
    name: String,
    /// 100 ns birimiyle toplam islemci suresi
    time: i64,
    mem: u64,
}

type Query = unsafe extern "system" fn(u32, *mut u8, u32, *mut u32) -> i32;

/// SYSTEM_PROCESS_INFORMATION listesini okur (x64 yerlesimi).
fn parse(buf: &[u8]) -> Vec<Raw> {
    let mut out = Vec::new();
    let mut at = 0usize;
    let u32_at = |o: usize| buf.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let u64_at = |o: usize| buf.get(o..o + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()));
    let base = buf.as_ptr() as u64;
    loop {
        let row = (|| {
            let len = u32_at(at + 56)? as usize & 0xffff;
            let ptr = u64_at(at + 64)?;
            let start = ptr.wrapping_sub(base) as usize;
            let name = match buf.get(start..start.checked_add(len)?) {
                Some(b) if ptr != 0 => {
                    let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    String::from_utf16_lossy(&w)
                }
                _ => String::new(),
            };
            Some(Raw {
                pid: u64_at(at + 80)? as u32,
                session: u32_at(at + 100)?,
                name,
                time: (u64_at(at + 40)? + u64_at(at + 48)?) as i64,
                // Ozel bellek bildirilmiyorsa toplam calisma kumesi kullanilir.
                mem: match u64_at(at + 8)? {
                    0 => u64_at(at + 144)?,
                    m => m,
                },
            })
        })();
        let Some(row) = row else { break };
        // pid 0 = "bosta gecen sure"
        if row.pid != 0 {
            out.push(row);
        }
        match u32_at(at) {
            Some(n) if n > 0 => at += n as usize,
            _ => break,
        }
    }
    out
}

fn snapshot(query: Query, buf: &mut Vec<u8>) -> Vec<Raw> {
    if buf.is_empty() {
        buf.resize(256 << 10, 0);
    }
    for _ in 0..6 {
        let mut need = 0;
        let r = unsafe { query(5, buf.as_mut_ptr(), buf.len() as u32, &mut need) };
        if r >= 0 {
            return parse(buf);
        }
        // STATUS_INFO_LENGTH_MISMATCH: liste buyumus
        let n = (need as usize + (64 << 10)).max(buf.len() * 2);
        buf.resize(n, 0);
    }
    Vec::new()
}

pub fn start(ui: Target, msg: u32) -> Sampler {
    let (stop, rx) = channel::<()>();
    let out = Arc::new(Mutex::new(Sys::default()));
    let shared = out.clone();
    let _ = std::thread::Builder::new().name("olcum".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let query: Option<Query> = unsafe {
            GetModuleHandleW(w!("ntdll.dll"))
                .ok()
                .and_then(|m| GetProcAddress(m, s!("NtQuerySystemInformation")))
                .map(|f| std::mem::transmute(f))
        };
        let Some(query) = query else { return };
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        // Bekci islemi de dahil, kendi kullandigimiz her sey.
        let me = std::env::current_exe().map(|p| file_name(&p.to_string_lossy())).unwrap_or_default();
        let mut buf = Vec::new();
        let mut names: HashMap<String, (String, Option<Arc<Pixmap>>)> = HashMap::new();
        let mut last: HashMap<u32, i64> = snapshot(query, &mut buf).into_iter().map(|r| (r.pid, r.time)).collect();
        let mut at = Instant::now();
        let mut sys = Sys::default();
        // Islemci yuzdesi iki olcumun farkidir; ilk sonuc cabuk gelsin diye ilk ara kisa.
        let mut wait = Duration::from_millis(250);
        loop {
            match rx.recv_timeout(wait) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => return,
            }
            wait = Duration::from_secs(1);
            let raw = snapshot(query, &mut buf);
            let span = at.elapsed().as_nanos() as f64 / 100.0 * cores;
            at = Instant::now();
            let mut rows: HashMap<String, Proc> = HashMap::new();
            let mut busy = 0.0;
            (sys.own_cpu, sys.own_mem) = (0.0, 0);
            for r in &raw {
                let used = last.get(&r.pid).map_or(0, |t| (r.time - t).max(0));
                let cpu = (used as f64 / span * 100.0) as f32;
                busy += cpu;
                if r.name.eq_ignore_ascii_case(&me) {
                    sys.own_cpu += cpu;
                    sys.own_mem += r.mem;
                }
                let key = if r.name.is_empty() { "system".to_string() } else { r.name.to_lowercase() };
                let p = rows.entry(key.clone()).or_insert_with(|| Proc {
                    system: r.session == 0 || SYSTEM.contains(&key.as_str()),
                    name: r.name.strip_suffix(".exe").unwrap_or(&r.name).to_string(),
                    key,
                    icon: None,
                    cpu: 0.0,
                    mem: 0,
                    count: 0,
                    pids: Vec::new(),
                    asked: false,
                });
                p.cpu += cpu;
                p.mem += r.mem;
                p.count += 1;
                p.pids.push(r.pid);
            }
            last = raw.iter().map(|r| (r.pid, r.time)).collect();

            // Panelde yer bulabilecekler: en cok RAM ve en cok islemci kullanan 20'ser program.
            let all: Vec<Proc> = rows.into_values().collect();
            let mut keep: HashSet<String> = HashSet::new();
            let mut by: Vec<&Proc> = all.iter().collect();
            by.sort_by(|a, b| b.mem.cmp(&a.mem));
            keep.extend(by.iter().take(20).map(|p| p.key.clone()));
            by.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
            keep.extend(by.iter().take(20).map(|p| p.key.clone()));
            // Panelde o an gorunen satirlar listeden dusunce "kapandi" sanilmasin.
            keep.extend(sys.rows.iter().map(|p| p.key.clone()));
            sys.rows = all.into_iter().filter(|p| keep.contains(&p.key)).collect();
            for p in &mut sys.rows {
                let (name, icon) = names.entry(p.key.clone()).or_insert_with(|| {
                    match p.pids.iter().find_map(|i| process_path(*i)) {
                        Some(path) => (pretty_name(&path), image::icon(&path, 40).map(Arc::new)),
                        None => (p.name.clone(), None),
                    }
                });
                p.name = name.clone();
                p.icon = icon.clone();
            }
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            unsafe {
                let _ = GlobalMemoryStatusEx(&mut m);
            }
            sys.cpu = busy.clamp(0.0, 100.0);
            sys.mem_total = m.ullTotalPhys;
            sys.mem_used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys);
            let mem = if m.ullTotalPhys > 0 { sys.mem_used as f32 / m.ullTotalPhys as f32 * 100.0 } else { 0.0 };
            for (h, v) in [(&mut sys.cpu_hist, sys.cpu), (&mut sys.mem_hist, mem)] {
                h.push(v);
                if h.len() > HISTORY {
                    h.remove(0);
                }
            }
            *shared.lock().unwrap() = sys.clone();
            ui.post(msg);
        }
    });
    Sampler { _stop: stop, out }
}

/// Verilen islemleri kapatir. Numara bu arada baska programa gecmis olabilir; ad tekrar kontrol edilir.
pub fn terminate(key: &str, pids: &[u32]) {
    use windows::Win32::System::Threading::*;
    if SYSTEM.contains(&key) {
        return;
    }
    for pid in pids {
        let Some(p) = Process::open(*pid, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) else { continue };
        if p.path().is_some_and(|x| file_name(&x) == key) {
            unsafe {
                let _ = TerminateProcess(p.0, 1);
            }
        }
    }
}
