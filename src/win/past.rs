//! Kullanim gecmisi: dakikada bir islemci, RAM, ekran karti ve uygulamalarin ne kadar calistigi yazilir.
//! Dakikalar bir gun, saatler ve gunler 30 gun saklanir (`gecmis.txt`, yalnizca bu bilgisayarda). Ag
//! kullanimini Windows zaten 30 gun tutar; o buradan yazilmaz, sorulunca Windows'tan okunur.

use super::perf;
use super::sampler::{self, Raw};
use super::util::*;
use crate::state::{Hist, HistApp, Span};
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use windows::Foundation::DateTime;
use windows::Networking::Connectivity::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime, GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MINUTES: usize = 24 * 60;
const HOURS: usize = 30 * 24;
/// Bir saatte ya da gunde saklanan uygulama sayisi
const APPS: usize = 60;
const SAVE: Duration = Duration::from_secs(600);

/// Yuzdeler: islemci, RAM, ekran karti; 255 = bilinmiyor
type Loads = [u8; 3];

#[derive(Clone, Debug, Default, PartialEq)]
struct App {
    key: String,
    name: String,
    path: String,
    /// Islemcide gecen sure, saniye
    cpu: f32,
    /// Acik kaldigi dakikalarin RAM toplami, MB
    mem: f32,
    minutes: u32,
    /// Penceresi goruldu mu?
    open: bool,
}

/// Zaman hep yerel saate gore 1970'ten beri dakikadir; gunler gece yarisinda baslar.
#[derive(Default)]
struct Past {
    minutes: VecDeque<(u32, Loads)>,
    hours: VecDeque<(u32, Loads)>,
    /// Icinde bulunulan saatin toplami ve dakika sayisi
    sum: (u32, [f32; 3], [u32; 3]),
    by_hour: VecDeque<(u32, Vec<App>)>,
    by_day: VecDeque<(u32, Vec<App>)>,
}

static PAST: Mutex<Option<Past>> = Mutex::new(None);

fn unix() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Yerel saatin evrensel saatten farki, saniye
fn offset() -> i64 {
    let (a, b) = unsafe { (GetLocalTime(), GetSystemTime()) };
    let s = |t: &windows::Win32::Foundation::SYSTEMTIME| t.wDay as i64 * 86400 + t.wHour as i64 * 3600 + t.wMinute as i64 * 60;
    let d = s(&a) - s(&b);
    // Ay donumunde gun numarasi basa sarar.
    let d = if d > 2 * 86400 { d - (d as f64 / 86400.0).round() as i64 * 86400 } else if d < -2 * 86400 { d + (-d as f64 / 86400.0).round() as i64 * 86400 } else { d };
    (d as f64 / 900.0).round() as i64 * 900
}

fn now() -> u32 {
    ((unix() as i64 + offset()) / 60) as u32
}

fn add(all: &mut VecDeque<(u32, Vec<App>)>, at: u32, keep: usize, new: &[App]) {
    if all.back().is_none_or(|b| b.0 != at) {
        if let Some(b) = all.back_mut() {
            // Biten dilimde yalnizca en cok kullananlar kalir.
            b.1.sort_by(|a, b| (b.cpu + b.mem / 2000.0).total_cmp(&(a.cpu + a.mem / 2000.0)));
            b.1.truncate(APPS);
        }
        all.push_back((at, Vec::new()));
    }
    while all.len() > keep {
        all.pop_front();
    }
    let Some(b) = all.back_mut() else { return };
    for n in new {
        match b.1.iter_mut().find(|a| a.key == n.key) {
            Some(a) => {
                (a.cpu, a.mem, a.minutes, a.open) = (a.cpu + n.cpu, a.mem + n.mem, a.minutes + n.minutes, a.open | n.open);
            }
            None => b.1.push(n.clone()),
        }
    }
}

impl Past {
    fn note(&mut self, at: u32, v: Loads, apps: &[App]) {
        self.minutes.push_back((at, v));
        while self.minutes.len() > MINUTES || self.minutes.front().is_some_and(|m| at.saturating_sub(m.0) >= MINUTES as u32) {
            self.minutes.pop_front();
        }
        let h = at / 60;
        if self.sum.0 != h {
            self.sum = (h, [0.0; 3], [0; 3]);
        }
        for (i, x) in v.iter().enumerate().filter(|x| *x.1 != 255) {
            self.sum.1[i] += *x as f32;
            self.sum.2[i] += 1;
        }
        let mean: Loads = std::array::from_fn(|i| if self.sum.2[i] > 0 { (self.sum.1[i] / self.sum.2[i] as f32).round() as u8 } else { 255 });
        match self.hours.back_mut().filter(|b| b.0 == h) {
            Some(b) => b.1 = mean,
            None => self.hours.push_back((h, mean)),
        }
        while self.hours.len() > HOURS || self.hours.front().is_some_and(|x| h.saturating_sub(x.0) >= HOURS as u32) {
            self.hours.pop_front();
        }
        add(&mut self.by_hour, h, 25, apps);
        add(&mut self.by_day, at / 1440, 30, apps);
    }

    fn text(&self) -> String {
        let mut s = String::from("# Buğu: kullanım geçmişi, yalnızca bu bilgisayarda durur\n");
        for (tag, all) in [("d", &self.minutes), ("s", &self.hours)] {
            for (t, v) in all {
                s += &format!("{tag}|{t}|{}|{}|{}\n", v[0], v[1], v[2]);
            }
        }
        for (tag, all) in [("us", &self.by_hour), ("ug", &self.by_day)] {
            for (t, v) in all {
                for a in v {
                    s += &format!("{tag}|{t}|{}|{}|{}|{:.1}|{:.0}|{}|{}\n", a.key, a.name.replace('|', " "), a.path, a.cpu, a.mem, a.minutes, a.open as u8);
                }
            }
        }
        s
    }
    fn read(src: &str) -> Self {
        let mut p = Self::default();
        for l in src.lines() {
            let f: Vec<&str> = l.split('|').collect();
            let Some(t) = f.get(1).and_then(|t| t.parse::<u32>().ok()) else { continue };
            match (f[0], f.len()) {
                ("d" | "s", 5) => {
                    let v = std::array::from_fn(|i| f[2 + i].parse().unwrap_or(255));
                    if f[0] == "d" { p.minutes.push_back((t, v)) } else { p.hours.push_back((t, v)) }
                }
                ("us" | "ug", 8 | 9) => {
                    let n = |i: usize| f[i].parse::<f32>().unwrap_or(0.0);
                    let a = App { key: f[2].into(), name: f[3].into(), path: f[4].into(), cpu: n(5), mem: n(6), minutes: n(7) as u32, open: f.get(8) == Some(&"1") };
                    let all = if f[0] == "us" { &mut p.by_hour } else { &mut p.by_day };
                    match all.back_mut().filter(|b| b.0 == t) {
                        Some(b) => b.1.push(a),
                        None => all.push_back((t, vec![a])),
                    }
                }
                _ => {}
            }
        }
        // Yarim kalan saat devam etsin: onceki ortalama bir dakika gibi degil, gecen sure kadar sayilir.
        if let Some((h, v)) = p.hours.back().copied() {
            let n = p.minutes.iter().filter(|m| m.0 / 60 == h).count().max(1) as u32;
            p.sum = (h, std::array::from_fn(|i| if v[i] == 255 { 0.0 } else { v[i] as f32 * n as f32 }), std::array::from_fn(|i| if v[i] == 255 { 0 } else { n }));
        }
        p
    }
}

fn file() -> std::path::PathBuf {
    data_dir().join("gecmis.txt")
}

pub fn save() {
    let text = PAST.lock().ok().and_then(|p| p.as_ref().map(|p| p.text()));
    if let Some(t) = text {
        let tmp = file().with_extension("yeni");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, file());
        }
    }
}

/// Kaydi baslatir; donen kanal birakilinca durur.
pub fn start() -> Sender<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    if let Ok(mut p) = PAST.lock() {
        p.get_or_insert_with(|| Past::read(&std::fs::read_to_string(file()).unwrap_or_default()));
    }
    let _ = std::thread::Builder::new().name("gecmis".into()).stack_size(512 << 10).spawn(move || {
        let Some(query) = sampler::query() else { return };
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let mut buf = Vec::new();
        let mut names: HashMap<String, (String, String)> = HashMap::new();
        let mut last: HashMap<u32, i64> = sampler::snapshot(query, &mut buf).iter().map(|r| (r.pid, r.time)).collect();
        buf = Vec::new();
        let (mut at, mut saved) = (Instant::now(), Instant::now());
        let perf = perf::Counters::new(false);
        // Ilk kayit cabuk gelsin; sonra dakikada bir.
        let mut wait = Duration::from_secs(20);
        while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(wait) {
            wait = Duration::from_secs(60);
            let secs = at.elapsed().as_secs_f64();
            at = Instant::now();
            let raw = sampler::snapshot(query, &mut buf);
            // Uykudan sonra gecen sure bir dakikaya sayilmaz.
            let slept = secs > 150.0;
            let apps = if slept { Vec::new() } else { sum(&raw, &last, &mut names) };
            let busy: f64 = raw.iter().map(|r| last.get(&r.pid).map_or(0, |t| (r.time - t).max(0)) as f64 / 1e7).sum();
            last = raw.iter().map(|r| (r.pid, r.time)).collect();
            drop(raw);
            buf = Vec::new();
            let gpu = perf.as_ref().and_then(|p| p.read().gpu);
            if slept {
                continue;
            }
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
            let v = [(busy / secs / cores * 100.0).round().clamp(0.0, 100.0) as u8, m.dwMemoryLoad.min(100) as u8, gpu.map_or(255, |g| g.round().clamp(0.0, 100.0) as u8)];
            if let Some(p) = PAST.lock().ok().as_mut().and_then(|p| p.as_mut()) {
                p.note(now(), v, &apps);
            }
            if saved.elapsed() > SAVE {
                saved = Instant::now();
                save();
            }
        }
        save();
    });
    tx
}

/// Son dakikada her uygulama ne kadar calisti?
fn sum(raw: &[Raw], last: &HashMap<u32, i64>, names: &mut HashMap<String, (String, String)>) -> Vec<App> {
    let open: std::collections::HashSet<u32> = super::apps::windows().into_iter().map(super::apps::pid).collect();
    let mut all: HashMap<String, (App, u32)> = HashMap::new();
    for r in raw.iter().filter(|r| !r.name.is_empty()) {
        let key = r.name.to_lowercase();
        let e = all.entry(key.clone()).or_insert_with(|| (App { key, minutes: 1, ..Default::default() }, r.pid));
        e.0.cpu += last.get(&r.pid).map_or(0, |t| (r.time - t).max(0)) as f32 / 1e7;
        e.0.mem += r.mem as f32 / 1048576.0;
        e.0.open |= open.contains(&r.pid);
    }
    // Neredeyse hic calismayan yuzlerce hizmet yazilmaz.
    all.into_values()
        .filter(|(a, _)| a.cpu > 0.15 || a.mem > 60.0)
        .map(|(mut a, pid)| {
            let (name, path) = names.entry(a.key.clone()).or_insert_with(|| match process_path(pid) {
                Some(p) => (pretty_name(&p), p),
                None => (a.key.trim_end_matches(".exe").to_string(), String::new()),
            });
            (a.name, a.path) = (name.clone(), path.clone());
            a
        })
        .collect()
}

/// Dilim sayisi ve bir dilimin dakikasi
fn cut(s: Span) -> (usize, u32) {
    match s {
        Span::Live | Span::Hour => (60, 1),
        Span::Day => (96, 15),
        Span::Week => (84, 120),
        Span::Month => (30, 1440),
    }
}

/// Windows'un ag kaydi: dilim basina (inen, cikan) ve uygulama basina toplam.
fn network(span: Span, from: u32, step: u32, n: usize) -> (Vec<(u64, u64)>, HashMap<String, (u64, u64)>) {
    let shift = offset();
    let at = |local: u32| DateTime { universal_time: ((local as i64 * 60 - shift) + 11_644_473_600) * 10_000_000 };
    let any = NetworkUsageStates { Roaming: TriStates::DoNotCare, Shared: TriStates::DoNotCare };
    let (kind, unit) = match span {
        Span::Live | Span::Hour => (DataUsageGranularity::PerMinute, 1),
        Span::Day | Span::Week => (DataUsageGranularity::PerHour, 60),
        Span::Month => (DataUsageGranularity::PerDay, 1440),
    };
    let (mut out, mut apps) = (vec![(0, 0); n], HashMap::new());
    let end = from + step * n as u32;
    let Ok(all) = NetworkInformation::GetConnectionProfiles() else { return (out, apps) };
    for p in all {
        if let Ok(v) = p.GetNetworkUsageAsync(at(from), at(end), kind, any).and_then(|a| a.join()) {
            for (i, u) in v.into_iter().enumerate() {
                let (down, up) = (u.BytesReceived().unwrap_or(0), u.BytesSent().unwrap_or(0));
                // Windows'un dilimi bizimkinden uzunsa icine esit dagitilir.
                let (a, b) = (i as u32 * unit / step, ((i as u32 + 1) * unit).div_ceil(step).max(i as u32 * unit / step + 1));
                for k in a..b.min(n as u32) {
                    let o = &mut out[k as usize];
                    (o.0, o.1) = (o.0 + down / (b - a) as u64, o.1 + up / (b - a) as u64);
                }
            }
        }
        if let Ok(v) = p.GetAttributedNetworkUsageAsync(at(from), at(end), any).and_then(|a| a.join()) {
            for u in v {
                let id = u.AttributionId().unwrap_or_default().to_string_lossy();
                let key = id.rsplit('\\').next().unwrap_or("").to_lowercase();
                let e: &mut (u64, u64) = apps.entry(key).or_default();
                (e.0, e.1) = (e.0 + u.BytesReceived().unwrap_or(0), e.1 + u.BytesSent().unwrap_or(0));
            }
        }
    }
    (out, apps)
}

fn build(span: Span) -> Hist {
    let (n, step) = cut(span);
    let end = (now() / step + 1) * step;
    let from = end - step * n as u32;
    let mut h = Hist { span, from: from as u64 * 60, step: step * 60, loads: vec![[None; 3]; n], ..Default::default() };
    let mut apps: HashMap<String, HistApp> = HashMap::new();
    if let Some(p) = PAST.lock().ok().as_ref().and_then(|p| p.as_ref()) {
        let long = step >= 60;
        let mut sums = vec![[(0.0f32, 0u32); 3]; n];
        let src = if long { &p.hours } else { &p.minutes };
        for (t, v) in src {
            let t = if long { t * 60 } else { *t };
            if t < from || t >= end {
                continue;
            }
            for (i, x) in v.iter().enumerate().filter(|x| *x.1 != 255) {
                let s = &mut sums[((t - from) / step) as usize][i];
                (s.0, s.1) = (s.0 + *x as f32, s.1 + 1);
            }
        }
        h.loads = sums.iter().map(|s| std::array::from_fn(|i| (s[i].1 > 0).then(|| s[i].0 / s[i].1 as f32))).collect();
        h.since = p.hours.front().map(|x| x.0 as u64 * 3600);
        let (unit, all) = if matches!(span, Span::Week | Span::Month) { (1440, &p.by_day) } else { (60, &p.by_hour) };
        for a in all.iter().filter(|x| x.0 * unit + unit > from).flat_map(|x| &x.1) {
            let e = apps.entry(a.key.clone()).or_insert_with(|| HistApp { key: a.key.clone(), name: a.name.clone(), path: a.path.clone(), ..Default::default() });
            (e.cpu, e.mem, e.minutes) = (e.cpu + a.cpu, e.mem + a.mem, e.minutes + a.minutes);
            e.open |= a.open;
        }
        apps.values_mut().for_each(|a| a.mem /= a.minutes.max(1) as f32);
    }
    let (net, by) = network(span, from, step, n);
    h.net = net;
    for (key, (down, up)) in by.into_iter().filter(|v| v.1 .0 + v.1 .1 > 100_000) {
        let e = apps.entry(key.clone()).or_insert_with(|| {
            let name = match key.strip_suffix(".exe") {
                Some(n) => { let mut c = n.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
                None if key.is_empty() || key == "system" => "Windows".into(),
                // Magaza uygulamasi: "5319275a.whatsappdesktop_cv1g1gvanyjgm"
                None => key.split('_').next().unwrap_or("").rsplit('.').next().unwrap_or("").to_string(),
            };
            HistApp { key, name, ..Default::default() }
        });
        (e.down, e.up) = (e.down + down, e.up + up);
    }
    h.apps = apps.into_values().collect();
    h
}

/// Istenen araligi ayri is parcaciginda hazirlar.
pub fn ask(span: Span, tx: Sender<Hist>, ui: Target, msg: u32) {
    let _ = std::thread::Builder::new().name("gecmis2".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut h = build(span);
        // Simgesi olanlar: en cok kullanan ilk kirk uygulama yeter.
        h.apps.sort_by(|a, b| (b.cpu as f64 + (b.down + b.up) as f64 / 1e7).total_cmp(&(a.cpu as f64 + (a.down + a.up) as f64 / 1e7)));
        h.apps.truncate(150);
        for a in h.apps.iter_mut().take(60).filter(|a| !a.path.is_empty()) {
            a.icon = super::image::icon(&a.path, 40).map(Arc::new);
        }
        if tx.send(h).is_ok() {
            ui.post(msg);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(k: &str, cpu: f32, mem: f32) -> App {
        App { key: k.into(), name: k.into(), path: String::new(), cpu, mem, minutes: 1, open: true }
    }

    #[test]
    fn yazilir_okunur_eskir() {
        let mut p = Past::default();
        let start = 29_000_000 / 60 * 60;
        for i in 0..200 {
            p.note(start + i, [if i % 2 == 0 { 10 } else { 30 }, 50, 255], &[app("a.exe", 2.0, 100.0)]);
        }
        assert_eq!(p.hours.iter().map(|h| h.1).collect::<Vec<_>>(), [[20, 50, 255]; 4]);
        assert_eq!((p.by_hour.len(), p.by_hour[0].1[0].minutes, p.by_hour[0].1[0].cpu), (4, 60, 120.0));
        let q = Past::read(&p.text());
        assert!(q.minutes == p.minutes && q.hours == p.hours && q.by_hour == p.by_hour && q.by_day == p.by_day);
        // Yeniden acilinca ayni saatin ortalamasi bastan baslamaz.
        let mut q = q;
        q.note(start + 200, [80, 50, 40], &[]);
        assert_eq!(q.hours.back().unwrap().1[0], 23);
        // Kirk gun sonra eskiler silinir.
        q.note(start + 40 * 1440, [1, 2, 3], &[app("b.exe", 1.0, 1.0)]);
        assert_eq!((q.minutes.len(), q.hours.len()), (1, 1));
        assert!(Past::read("bozuk\nd|x|1\nus|5|a").hours.is_empty());
    }

    #[test]
    #[ignore]
    fn gercek_gecmis() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        for s in [Span::Hour, Span::Day, Span::Week, Span::Month] {
            let t = Instant::now();
            let h = build(s);
            println!("gecmis {s:?}: dilim {} dolu {} toplam {} MB uygulama {} {:?}", h.net.len(), h.net.iter().filter(|v| v.0 > 0).count(), h.net.iter().map(|v| v.0 + v.1).sum::<u64>() >> 20, h.apps.len(), t.elapsed());
        }
        println!("saat farki {} sn", offset());
    }
}
