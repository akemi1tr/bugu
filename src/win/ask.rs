//! Yapay zeka istegi ve anahtarin saklanmasi. Anahtar Windows'un kendi sifrelemesiyle, yalnizca bu
//! kullanicinin acabilecegi bicimde durur; ayar dosyasina yazilmaz.

use super::net;
use super::util::{data_dir, Target};
use crate::ask::{self, Turn};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use tiny_skia::Pixmap;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::*;

fn file(service: &str) -> PathBuf {
    data_dir().join(format!("anahtar_{service}.bin"))
}

fn crypt(data: &[u8], lock: bool) -> Option<Vec<u8>> {
    let from = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut to = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if lock {
            CryptProtectData(&from, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to).ok()?;
        } else {
            CryptUnprotectData(&from, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to).ok()?;
        }
        let v = std::slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(to.pbData as *mut _)));
        Some(v)
    }
}

pub fn has(service: &str) -> bool {
    file(service).exists()
}

/// Bos anahtar kaydi siler.
pub fn save(service: &str, key: &str) -> bool {
    if key.is_empty() {
        let _ = std::fs::remove_file(file(service));
        return true;
    }
    crypt(key.as_bytes(), true).is_some_and(|v| std::fs::write(file(service), v).is_ok())
}

fn load(service: &str) -> Option<String> {
    String::from_utf8(crypt(&std::fs::read(file(service)).ok()?, false)?).ok()
}

/// Buyuk ekran parcasi kucultulur: hem hizli gider hem kotayi az yer.
fn jpeg(p: &Pixmap) -> Option<Vec<u8>> {
    const MOST: f32 = 1568.0;
    let k = MOST / p.width().max(p.height()) as f32;
    if k >= 1.0 {
        return super::image::jpeg(p.data(), p.width(), p.height(), 0.88);
    }
    let mut s = Pixmap::new((p.width() as f32 * k).max(1.0) as u32, (p.height() as f32 * k).max(1.0) as u32)?;
    let q = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
    s.draw_pixmap(0, 0, p.as_ref(), &q, tiny_skia::Transform::from_scale(k, k), None);
    super::image::jpeg(s.data(), s.width(), s.height(), 0.88)
}

pub struct Question {
    pub service: String,
    pub url: String,
    pub model: String,
    pub turns: Vec<Turn>,
    pub shot: Option<Arc<Pixmap>>,
    /// Beklerken konusma silinirse eski cevap atilsin
    pub seq: u32,
}

pub fn send(ui: Target, msg: u32, tx: Sender<(u32, Result<String, String>)>, q: Question) {
    let _ = std::thread::Builder::new().name("soru".into()).stack_size(1 << 20).spawn(move || {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let run = || {
            let Some((safe, host, port, path)) = ask::split(&q.url) else { return Err("yapay_zeka_adresi yanlış yazılmış".into()) };
            let key = load(&q.service);
            if key.is_none() && q.service != "kendi" {
                return Err("Anahtar bulunamadı, dişliden gir".to_string());
            }
            let mut head = "Content-Type: application/json\r\n".to_string();
            if let Some(k) = key.filter(|k| k.chars().all(|c| c.is_ascii_graphic())) {
                head += &format!("Authorization: Bearer {k}\r\n");
            }
            let shot = q.shot.as_ref().and_then(|p| jpeg(p));
            let body = ask::body(&q.model, &q.turns, shot.as_deref());
            match net::post(&host, port, safe, &format!("{path}/chat/completions"), &head, body.as_bytes()) {
                Some((code, s)) => ask::read(code, &s),
                None if q.service == "kendi" => Err("Bilgisayarındaki servise ulaşılamadı, Ollama açık mı?".into()),
                None => Err("Bağlantı kurulamadı, internete bak".into()),
            }
        };
        if tx.send((q.seq, run())).is_ok() {
            ui.post(msg);
        }
    });
}
