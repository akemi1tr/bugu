//! Sistem paneli olcumu. Yalnizca panel acikken yasayan bir is parcacigi;
//! saniyede bir tek bir sistem cagrisiyla butun islemleri okur. Ekran karti ve disk `perf.rs`ten gelir.

use super::image;
use super::util::*;
use crate::state::{Proc, Sys, HISTORY};
use std::collections::HashMap;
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

pub struct Raw {
    pub pid: u32,
    session: u32,
    pub name: String,
    /// 100 ns birimiyle toplam islemci suresi
    pub time: i64,
    pub mem: u64,
    threads: u32,
    /// Bugune kadar okunan ve yazilan bayt
    io: u64,
}

pub type Query = unsafe extern "system" fn(u32, *mut u8, u32, *mut u32) -> i32;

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
                threads: u32_at(at + 4)?,
                io: u64_at(at + 232)?.wrapping_add(u64_at(at + 240)?),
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

pub fn snapshot(query: Query, buf: &mut Vec<u8>) -> Vec<Raw> {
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

pub fn query() -> Option<Query> {
    unsafe {
        let m = GetModuleHandleW(w!("ntdll.dll")).ok()?;
        GetProcAddress(m, s!("NtQuerySystemInformation")).map(|f| std::mem::transmute(f))
    }
}

/// Her cekirdegin (bosta, toplam) suresi
fn cores(query: Query) -> Vec<(i64, i64)> {
    // SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION: 48 bayt; ilk ucu bosta, cekirdek ve kullanici suresi
    let mut b = vec![0u8; 48 * 256];
    let mut got = 0;
    if unsafe { query(8, b.as_mut_ptr(), b.len() as u32, &mut got) } < 0 {
        return Vec::new();
    }
    let n = |o: usize| i64::from_le_bytes(b[o..o + 8].try_into().unwrap());
    // Cekirdek suresi bosta geceni de icerir.
    (0..got as usize / 48).map(|i| (n(i * 48), n(i * 48 + 8) + n(i * 48 + 16))).collect()
}

pub fn start(ui: Target, msg: u32) -> Sampler {
    let (stop, rx) = channel::<()>();
    let out = Arc::new(Mutex::new(Sys::default()));
    let shared = out.clone();
    let _ = std::thread::Builder::new().name("olcum".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let Some(query) = query() else { return };
        let cores_n = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        // Bekci islemi de dahil, kendi kullandigimiz her sey.
        let me = std::env::current_exe().map(|p| file_name(&p.to_string_lossy())).unwrap_or_default();
        let mut buf = Vec::new();
        let mut names: HashMap<String, (String, Option<Arc<Pixmap>>, Option<String>)> = HashMap::new();
        let mut last: HashMap<u32, (i64, u64)> = snapshot(query, &mut buf).into_iter().map(|r| (r.pid, (r.time, r.io))).collect();
        let mut core = cores(query);
        let cards = super::vitals::cards();
        let mut net = super::vitals::net(&cards);
        // Sayaclari acmak yavastir; ilk olcum onlari beklemez.
        let mut perf: Option<Option<super::perf::Counters>> = None;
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
            let secs = at.elapsed().as_secs_f64().max(0.05);
            let span = secs * 1e7 * cores_n;
            at = Instant::now();
            let load = perf.as_ref().and_then(|p| p.as_ref()).map(|p| p.read()).unwrap_or_default();
            let mut rows: HashMap<String, Proc> = HashMap::new();
            let mut busy = 0.0;
            (sys.own_cpu, sys.own_mem) = (0.0, 0);
            let open: std::collections::HashSet<u32> = super::apps::windows().into_iter().map(super::apps::pid).collect();
            for r in &raw {
                let used = last.get(&r.pid).map_or(0, |t| (r.time - t.0).max(0));
                let io = last.get(&r.pid).map_or(0, |t| r.io.saturating_sub(t.1));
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
                    ..Default::default()
                });
                p.cpu += cpu;
                p.mem += r.mem;
                p.open |= open.contains(&r.pid);
                p.gpu += load.by_pid.get(&r.pid).copied().unwrap_or(0.0);
                p.io += (io as f64 / secs) as u64;
                p.count += 1;
                p.pids.push(r.pid);
            }
            last = raw.iter().map(|r| (r.pid, (r.time, r.io))).collect();
            (sys.procs, sys.threads) = (raw.len() as u32, raw.iter().map(|r| r.threads).sum());

            // Hepsi listelenir: arama kutusu en az kullanani da bulabilsin.
            sys.rows = rows.into_values().collect();
            sys.rows.iter_mut().for_each(|p| p.gpu = p.gpu.min(100.0));
            for p in &mut sys.rows {
                let (name, icon, path) = names.entry(p.key.clone()).or_insert_with(|| {
                    match p.pids.iter().find_map(|i| process_path(*i)) {
                        Some(path) => (pretty_name(&path), image::icon(&path, 48).map(Arc::new), Some(path)),
                        None => (p.name.clone(), None, None),
                    }
                });
                p.name = name.clone();
                p.icon = icon.clone();
                p.path = path.clone();
            }
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            unsafe {
                let _ = GlobalMemoryStatusEx(&mut m);
            }
            sys.cpu = busy.clamp(0.0, 100.0);
            sys.mem_total = m.ullTotalPhys;
            sys.mem_used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys);
            let mem = if m.ullTotalPhys > 0 { sys.mem_used as f32 / m.ullTotalPhys as f32 * 100.0 } else { 0.0 };
            let now = cores(query);
            sys.cores = now.iter().zip(&core).map(|(a, b)| 100.0 * (1.0 - (a.0 - b.0) as f32 / (a.1 - b.1).max(1) as f32).clamp(0.0, 1.0)).collect();
            core = now;
            let new = super::vitals::net(&cards);
            let rate = |a: u64, b: u64| (a.saturating_sub(b) as f64 / secs) as u64;
            (sys.down, sys.up) = (rate(new.0, net.0), rate(new.1, net.1));
            net = new;
            (sys.gpu, sys.cards, sys.disk) = (load.gpu, load.cards, load.disk);
            sys.uptime = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } / 1000;
            sys.tick += 1;
            let traffic = (sys.down + sys.up) as f32;
            for (h, v) in [(&mut sys.cpu_hist, sys.cpu), (&mut sys.mem_hist, mem), (&mut sys.gpu_hist, sys.gpu.unwrap_or(0.0)), (&mut sys.net_hist, traffic)] {
                h.push(v);
                if h.len() > HISTORY {
                    h.remove(0);
                }
            }
            *shared.lock().unwrap() = sys.clone();
            ui.post(msg);
            if perf.is_none() {
                perf = Some(super::perf::Counters::new(true));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Gercek bilgisayarda hangi uygulamalar "acik" sayiliyor?
    #[test]
    #[ignore]
    fn gercek_bolumler() {
        let open: std::collections::HashSet<u32> = super::super::apps::windows().into_iter().map(super::super::apps::pid).collect();
        let raw = snapshot(query().unwrap(), &mut Vec::new());
        let mut a: Vec<&str> = raw.iter().filter(|r| open.contains(&r.pid)).map(|r| r.name.as_str()).collect();
        a.sort_unstable();
        a.dedup();
        println!("acik: {a:?} / toplam {}", raw.len());
    }
}
