//! Exe'nin simgesi ve surum bilgisi. Ek bir arac ya da kutuphane istemez: Windows'un derlenmis
//! kaynak dosyasi (.res) burada yazilir, baglayici onu exe'ye koyar.

fn put(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    let mut h = Vec::new();
    h.extend((data.len() as u32).to_le_bytes());
    h.extend(32u32.to_le_bytes());
    for v in [0xffff, kind, 0xffff, id] {
        h.extend(v.to_le_bytes());
    }
    h.extend([0; 4]); // veri surumu
    h.extend(0x1030u16.to_le_bytes());
    h.extend(0x0409u16.to_le_bytes());
    h.extend([0; 8]);
    out.extend(h);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// VERSIONINFO agacinin bir dugumu
fn node(key: &str, text: bool, value: &[u8], kids: &[Vec<u8>]) -> Vec<u8> {
    let mut v = vec![0u8; 2];
    let len = if text { value.len() / 2 } else { value.len() } as u16;
    v.extend(len.to_le_bytes());
    v.extend((text as u16).to_le_bytes());
    v.extend(wide(key));
    v.resize(v.len().next_multiple_of(4), 0);
    v.extend(value);
    for k in kids {
        v.resize(v.len().next_multiple_of(4), 0);
        v.extend(k);
    }
    let n = (v.len() as u16).to_le_bytes();
    v[..2].copy_from_slice(&n);
    v
}

fn main() {
    println!("cargo:rerun-if-changed=assets/bugu.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let ico = std::fs::read("assets/bugu.ico").expect("assets/bugu.ico");
    let mut out = Vec::new();
    // Dosyanin .res oldugunu soyleyen bos ilk kayit
    out.extend([0, 0, 0, 0, 32, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
    out.extend([0; 16]);
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut group = ico[..6].to_vec();
    for n in 0..count {
        let e = &ico[6 + n as usize * 16..][..16];
        let at = |i: usize| u32::from_le_bytes(e[i..i + 4].try_into().unwrap()) as usize;
        put(&mut out, 3, n + 1, &ico[at(12)..][..at(8)]);
        group.extend(&e[..12]);
        group.extend((n + 1).to_le_bytes());
    }
    put(&mut out, 14, 1, &group);
    let v = var("CARGO_PKG_VERSION");
    let p: Vec<u32> = v.split('.').map(|n| n.parse().unwrap_or(0)).collect();
    let (hi, lo) = (p[0] << 16 | p[1], p[2] << 16);
    let fixed: Vec<u8> = [0xfeef04bd, 0x10000, hi, lo, hi, lo, 0x3f, 0, 0x40004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let text = |k: &str, t: &str| node(k, true, &wide(t), &[]);
    let table = node("041f04b0", true, &[], &[text("FileDescription", "Buğu"), text("ProductName", "Buğu"), text("CompanyName", "akemi1tr"), text("FileVersion", &v), text("ProductVersion", &v), text("OriginalFilename", "bugu.exe")]);
    let lang: Vec<u8> = [0x041fu16, 0x04b0].into_iter().flat_map(u16::to_le_bytes).collect();
    let info = node("VS_VERSION_INFO", false, &fixed, &[node("StringFileInfo", true, &[], &[table]), node("VarFileInfo", true, &[], &[node("Translation", false, &lang, &[])])]);
    put(&mut out, 16, 1, &info);
    let f = std::path::Path::new(&var("OUT_DIR")).join("bugu.res");
    std::fs::write(&f, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", f.display());
}
