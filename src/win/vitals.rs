//! Sistem widget'inin olculeri. Yalnizca widget gorunurken iki saniyede bir okunur; is parcacigi yoktur.

use crate::state::Vitals;
use std::time::Instant;
use windows::core::w;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfEntry2, GetIfTable2, MIB_IF_ROW2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

#[derive(Default)]
pub struct Meter {
    /// Bosta gecen ve toplam islemci suresi
    cpu: Option<(u64, u64)>,
    /// Inen, cikan bayt ve okundugu an
    net: Option<(u64, u64, Instant)>,
    /// Calisan gercek ag kartlari. Butun listeyi (onlarca sanal kart) her seferinde okumak pahali.
    cards: Vec<u32>,
    disk: Option<u64>,
    /// Kart listesi ve disk en son ne zaman okundu
    slow: Option<Instant>,
}

const SLOW: std::time::Duration = std::time::Duration::from_secs(30);

fn cpu() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
    let n = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    // Cekirdek suresi bosta geceni de icerir.
    Some((n(idle), n(kernel) + n(user)))
}

pub fn cards() -> Vec<u32> {
    unsafe {
        let mut t = std::ptr::null_mut();
        if GetIfTable2(&mut t).0 != 0 || t.is_null() {
            return Vec::new();
        }
        let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        // Ilk bit: donanim. Sanal ve suzgec kartlari ayni trafigi ikinci kez sayar.
        let real = rows.iter().filter(|r| r.InterfaceAndOperStatusFlags._bitfield & 1 == 1 && r.OperStatus == IfOperStatusUp);
        let v = real.map(|r| r.InterfaceIndex).collect();
        FreeMibTable(t as *const _);
        v
    }
}

/// Bu kartlardan gecen toplam bayt.
pub fn net(cards: &[u32]) -> (u64, u64) {
    let mut sum = (0, 0);
    for i in cards {
        let mut r = MIB_IF_ROW2 { InterfaceIndex: *i, ..Default::default() };
        if unsafe { GetIfEntry2(&mut r) }.0 == 0 {
            sum = (sum.0 + r.InOctets, sum.1 + r.OutOctets);
        }
    }
    sum
}

fn disk() -> Option<u64> {
    let mut free = 0u64;
    unsafe { GetDiskFreeSpaceExW(w!("C:\\"), Some(&mut free), None, None).ok()? };
    Some(free >> 30)
}

impl Meter {
    pub fn read(&mut self) -> Vitals {
        if self.slow.is_none_or(|t| t.elapsed() > SLOW) {
            let new = cards();
            if new != self.cards {
                // Baska kartin sayaci eskisiyle karsilastirilmasin.
                (self.cards, self.net) = (new, None);
            }
            (self.slow, self.disk) = (Some(Instant::now()), disk());
        }
        let mut v = Vitals { disk: self.disk, ..Default::default() };
        if let Some(new) = cpu() {
            if let Some(old) = self.cpu.replace(new) {
                let (idle, all) = (new.0.saturating_sub(old.0), new.1.saturating_sub(old.1));
                v.cpu = if all > 0 { 1.0 - (idle as f32 / all as f32).min(1.0) } else { 0.0 };
            }
        }
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if unsafe { GlobalMemoryStatusEx(&mut m).is_ok() } {
            v.mem = m.dwMemoryLoad as f32 / 100.0;
        }
        {
            let ((down, up), now) = (net(&self.cards), Instant::now());
            if let Some((d, u, at)) = self.net.replace((down, up, now)) {
                let s = now.duration_since(at).as_secs_f64().max(0.1);
                let rate = |a: u64, b: u64| (a.saturating_sub(b) as f64 / s) as u64;
                (v.down, v.up) = (rate(down, d), rate(up, u));
            }
        }
        // Yuzde bir oynadi diye yeniden cizmeye degmez.
        v.cpu = (v.cpu * 100.0).round() / 100.0;
        v
    }
}
