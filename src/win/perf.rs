//! Ekran karti ve disk yuku: Windows'un sayaclarindan (PDH), yalnizca gorev yoneticisi acikken.

use crate::state::Card;
use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Win32::System::Performance::*;

pub struct Counters {
    query: PDH_HQUERY,
    gpu: PDH_HCOUNTER,
    memory: PDH_HCOUNTER,
    disk: PDH_HCOUNTER,
    cards: Vec<(String, Card)>,
}

#[derive(Default, Clone, Debug)]
pub struct Load {
    /// En guclu kartin yuzdesi
    pub gpu: Option<f32>,
    pub cards: Vec<Card>,
    /// Saniyede okunan ve yazilan bayt
    pub disk: u64,
    pub by_pid: HashMap<u32, f32>,
}

/// "pid_1234_luid_0x0_0x1_phys_0_eng_3_engtype_3D" -> (1234, motor)
fn engine(name: &str) -> Option<(u32, &str)> {
    let (pid, rest) = name.strip_prefix("pid_")?.split_once('_')?;
    Some((pid.parse().ok()?, rest))
}

/// Sayaclardaki "luid_0x00000000_0x0000D1B2" adi
fn luid(name: &str) -> Option<String> {
    let at = name.find("luid_")?;
    Some(name[at..].split('_').take(3).collect::<Vec<_>>().join("_").to_lowercase())
}

/// Takili ekran kartlari, en cok bellegi olan basta: islemcinin icindeki kart asil kartin onune gecmesin.
fn cards() -> Vec<(String, Card)> {
    use windows::Win32::Graphics::Dxgi::*;
    let mut v = Vec::new();
    unsafe {
        let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() else { return v };
        let mut i = 0;
        while let Ok(a) = f.EnumAdapters1(i) {
            i += 1;
            let Ok(d) = a.GetDesc1() else { continue };
            // Ekran karti olmayan yazilim cizeri
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let id = format!("luid_0x{:08x}_0x{:08x}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart);
            if v.iter().any(|c: &(String, Card)| c.0 == id) {
                continue;
            }
            let name = super::util::from_buf(&d.Description).replace("NVIDIA GeForce ", "").replace("(TM)", "").replace(" Graphics", "");
            v.push((id, Card { name: name.trim().to_string(), total: d.DedicatedVideoMemory as u64, ..Default::default() }));
        }
    }
    v.sort_by_key(|c| std::cmp::Reverse(c.1.total));
    v
}

impl Counters {
    /// `all` degilse yalnizca ekran karti yuku okunur.
    pub fn new(all: bool) -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let add = |p: PCWSTR, want: bool| {
                let mut c = PDH_HCOUNTER::default();
                if want {
                    PdhAddEnglishCounterW(query, p, 0, &mut c);
                }
                c
            };
            let s = Self {
                query,
                gpu: add(w!("\\GPU Engine(*)\\Utilization Percentage"), true),
                memory: add(w!("\\GPU Adapter Memory(*)\\Dedicated Usage"), all),
                disk: add(w!("\\PhysicalDisk(_Total)\\Disk Bytes/sec"), all),
                cards: cards(),
            };
            // Yuzdeler iki okumanin farkidir.
            PdhCollectQueryData(query);
            Some(s)
        }
    }

    fn all(c: PDH_HCOUNTER) -> Vec<(String, f64)> {
        unsafe {
            let (mut size, mut n) = (0, 0);
            if c.is_invalid() || PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, None) != PDH_MORE_DATA || size == 0 {
                return Vec::new();
            }
            // Dizinin arkasinda adlar durur; hizali olsun diye 8 baytlik parcalar.
            let mut b = vec![0u64; (size as usize).div_ceil(8)];
            let p = b.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, Some(p)) != 0 {
                return Vec::new();
            }
            std::slice::from_raw_parts(p, n as usize)
                .iter()
                .filter(|i| i.FmtValue.CStatus == 0)
                .map(|i| (i.szName.to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue))
                .collect()
        }
    }

    pub fn read(&self) -> Load {
        unsafe { PdhCollectQueryData(self.query) };
        let mut l = Load::default();
        let mut engines: HashMap<String, f64> = HashMap::new();
        let all = Self::all(self.gpu);
        for (name, v) in &all {
            if let Some((pid, e)) = engine(name) {
                *engines.entry(e.to_string()).or_default() += v;
                // Uygulamanin en cok kullandigi motor sayilir, Windows'un yoneticisindeki gibi.
                let p = l.by_pid.entry(pid).or_default();
                *p = p.max(*v as f32);
            }
        }
        let memory = Self::all(self.memory);
        l.cards = self.cards.iter().map(|(id, c)| {
            let mine = |n: &str| luid(n).as_ref() == Some(id);
            // Kartin en yogun motoru kartin yukudur, Windows'un yoneticisindeki gibi.
            let load = engines.iter().filter(|e| mine(e.0)).map(|e| *e.1).fold(0.0, f64::max).clamp(0.0, 100.0) as f32;
            Card { load, used: memory.iter().filter(|m| mine(&m.0)).map(|m| m.1 as u64).sum(), ..c.clone() }
        }).collect();
        l.gpu = l.cards.first().filter(|_| !all.is_empty()).map(|c| c.load);
        l.disk = Self::all(self.disk).first().map_or(0, |v| v.1.max(0.0) as u64);
        l
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motor_adi_okunur() {
        assert_eq!(luid("pid_12_luid_0x00000000_0x0000D1B2_phys_0_eng_1_engtype_3D").as_deref(), Some("luid_0x00000000_0x0000d1b2"));
        assert_eq!(engine("pid_1234_luid_0x0_phys_0_eng_3_engtype_3D"), Some((1234, "luid_0x0_phys_0_eng_3_engtype_3D")));
        assert_eq!(engine("baska"), None);
    }

    #[test]
    #[ignore]
    fn gercek_yuk() {
        let t = std::time::Instant::now();
        let c = Counters::new(true).unwrap();
        let open = t.elapsed();
        std::thread::sleep(std::time::Duration::from_millis(600));
        let t = std::time::Instant::now();
        let l = c.read();
        println!("yuk: gpu {:?} kartlar {:?} disk {} KB/s, {} uygulama, acma {open:?} okuma {:?}", l.gpu, l.cards.iter().map(|c| (&c.name, c.load, c.used >> 20, c.total >> 20)).collect::<Vec<_>>(), l.disk >> 10, l.by_pid.len(), t.elapsed());
    }
}
