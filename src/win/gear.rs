//! Bagli Bluetooth kulaklik ve sarji. Ses aygiti ile Bluetooth aygiti ayni "kap" kimligini tasir;
//! sarj, Bluetooth aygitinin Windows'taki ozelliginden okunur.

use super::util::from_buf;
use crate::state::Headset;
use windows::core::{Result, GUID, HSTRING, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToGUID;
use windows::Win32::System::Com::*;

const CONTAINER: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };
const BATTERY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };

/// Acik ses cikislarinin kimlikleri, varsayilan olan basta.
fn outputs() -> Result<Vec<GUID>> {
    unsafe {
        let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let id = |d: &IMMDevice| -> Result<GUID> { PropVariantToGUID(&d.OpenPropertyStore(STGM_READ)?.GetValue(&CONTAINER)?) };
        let mut v = Vec::new();
        if let Ok(d) = list.GetDefaultAudioEndpoint(eRender, eMultimedia) {
            v.extend(id(&d));
        }
        let all = list.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..all.GetCount()? {
            if let Ok(g) = id(&all.Item(i)?) {
                if !v.contains(&g) {
                    v.push(g);
                }
            }
        }
        Ok(v)
    }
}

fn prop(node: u32, key: &DEVPROPKEY, buf: &mut [u8]) -> Option<usize> {
    let mut kind = DEVPROPTYPE::default();
    let mut n = buf.len() as u32;
    let r = unsafe { CM_Get_DevNode_PropertyW(node, key, &mut kind, Some(buf.as_mut_ptr()), &mut n, 0) };
    (r == CR_SUCCESS && n > 0).then_some(n as usize)
}

/// Bluetooth agacindaki takili dugumler: (kimlik yazisi, dugum)
fn nodes() -> Vec<(String, u32)> {
    let mut v = Vec::new();
    for root in ["BTHENUM", "BTHLE", "BTHLEDEVICE", "BTHHFENUM"] {
        let root = HSTRING::from(root);
        let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
        let mut n = 0;
        unsafe {
            if CM_Get_Device_ID_List_SizeW(&mut n, &root, flags) != CR_SUCCESS || n < 2 {
                continue;
            }
            let mut b = vec![0u16; n as usize + 256];
            if CM_Get_Device_ID_ListW(&root, &mut b, flags) != CR_SUCCESS {
                continue;
            }
            for id in b.split(|c| *c == 0).take_while(|s| !s.is_empty()) {
                let s: Vec<u16> = id.iter().copied().chain([0]).collect();
                let mut node = 0;
                if CM_Locate_DevNodeW(&mut node, PCWSTR(s.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) == CR_SUCCESS {
                    v.push((String::from_utf16_lossy(id).to_uppercase(), node));
                }
            }
        }
    }
    v
}

fn container(node: u32) -> Option<GUID> {
    let mut b = [0u8; 16];
    prop(node, &DEVPKEY_Device_ContainerId, &mut b).filter(|n| *n == 16)?;
    let f = |r: std::ops::Range<usize>| &b[r];
    Some(GUID {
        data1: u32::from_le_bytes(f(0..4).try_into().ok()?),
        data2: u16::from_le_bytes(f(4..6).try_into().ok()?),
        data3: u16::from_le_bytes(f(6..8).try_into().ok()?),
        data4: f(8..16).try_into().ok()?,
    })
}

fn name(node: u32) -> Option<String> {
    let mut b = [0u8; 512];
    let n = prop(node, &DEVPKEY_NAME, &mut b)?;
    let w: Vec<u16> = b[..n].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    Some(clean(&from_buf(&w))).filter(|s| !s.is_empty())
}

fn clean(s: &str) -> String {
    let mut s = s.trim();
    for end in [" Hands-Free AG", " Hands-Free", " Stereo", " Avrcp Transport", " Avrcp Aktarımı"] {
        s = s.strip_suffix(end).unwrap_or(s).trim_end();
    }
    s.into()
}

/// Sarji okunabilen bagli kulaklik ya da hoparlor.
pub fn headset() -> Option<Headset> {
    let outs = outputs().ok().filter(|v| !v.is_empty())?;
    let nodes: Vec<(String, u32, GUID)> = nodes().into_iter().filter_map(|(s, n)| Some((s, n, container(n)?))).collect();
    outs.iter().find_map(|g| {
        let mine: Vec<_> = nodes.iter().filter(|n| n.2 == *g).collect();
        let percent = mine.iter().find_map(|(_, n, _)| {
            let mut b = [0u8; 4];
            prop(*n, &BATTERY, &mut b).map(|_| b[0]).filter(|p| *p <= 100)
        })?;
        // Aygitin kendi dugumu en duz adi tasir; digerleri "... Hands-Free AG" gibidir.
        let own = mine.iter().find(|n| n.0.contains("\\DEV_")).or(mine.first());
        let name = own.and_then(|n| name(n.1)).unwrap_or_else(|| "Kulaklık".into());
        Some(Headset { name, percent })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kulaklik_adi_temizlenir() {
        assert_eq!(clean("WH-1000XM4 Hands-Free AG"), "WH-1000XM4");
        assert_eq!(clean("Galaxy Buds Stereo"), "Galaxy Buds");
        assert_eq!(clean("AirPods"), "AirPods");
    }
}
