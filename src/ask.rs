//! Yapay zekaya sorma: servisler, giden istek ve gelen cevap. Baglanti `win/ask.rs` icinde.
//! Hepsi ayni istek bicimini anlar; yeni servis eklemek `ALL`a bir satirdir. Kullanicinin kendi
//! anahtari olmadan ve o "yolla" demeden hicbir sey gitmez.

use crate::json::Json;
use std::sync::Arc;
use tiny_skia::Pixmap;

pub struct Service {
    /// Ayar dosyasindaki adi
    pub key: &'static str,
    pub name: &'static str,
    /// "kendi" icin bos; adres ayardan gelir
    pub url: &'static str,
    pub model: &'static str,
    /// Anahtarin alindigi sayfa
    pub site: &'static str,
    pub note: &'static str,
}

pub const ALL: [Service; 6] = [
    Service { key: "gemini", name: "Gemini", url: "https://generativelanguage.googleapis.com/v1beta/openai", model: "gemini-flash-latest", site: "https://aistudio.google.com/apikey", note: "Google hesabınla ücretsiz anahtar alırsın" },
    Service { key: "openrouter", name: "OpenRouter", url: "https://openrouter.ai/api/v1", model: "openrouter/free", site: "https://openrouter.ai/keys", note: "Ücretsiz modeller; sorduklarını model sahipleri kaydedebilir" },
    Service { key: "groq", name: "Groq", url: "https://api.groq.com/openai/v1", model: "qwen/qwen3.8-27b", site: "https://console.groq.com/keys", note: "Çok hızlı, ücretsiz kotası var" },
    Service { key: "mistral", name: "Mistral", url: "https://api.mistral.ai/v1", model: "mistral-small-latest", site: "https://console.mistral.ai/api-keys", note: "Ücretsiz deneme kotası var" },
    Service { key: "chatgpt", name: "ChatGPT", url: "https://api.openai.com/v1", model: "gpt-5.4-mini", site: "https://platform.openai.com/api-keys", note: "Ücretli; ChatGPT aboneliğinden ayrı ödenir" },
    Service { key: "kendi", name: "Kendi", url: "", model: "", site: "https://ollama.com", note: "Ollama gibi: bilgisayarında çalışır, dışarı bir şey gitmez" },
];

pub fn service(key: &str) -> &'static Service {
    ALL.iter().find(|s| s.key == key).unwrap_or(&ALL[0])
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub me: bool,
    pub text: String,
}

#[derive(Clone, Default)]
pub struct Talk {
    pub turns: Vec<Turn>,
    /// Soruyla gidecek ekran parcasi
    pub shot: Option<Arc<Pixmap>>,
    pub busy: bool,
    pub fail: Option<String>,
    /// Secili servisin anahtari kayitli mi?
    pub has_key: bool,
}

/// Bir istekte en cok bu kadar eski soz gider.
const PAST: usize = 12;
const RULE: &str = "Kullanıcının masaüstündeki küçük bir penceresinden cevap veriyorsun. Sorunun dilinde, kısa ve net yaz. Tablo ve başlık kullanma.";

#[cfg_attr(not(windows), allow(dead_code))]
pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    s
}

fn quote(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            '\n' => o += "\\n",
            c if (c as u32) < 0x20 => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Gidecek istek. Resim son soruya eklenir.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn body(model: &str, turns: &[Turn], jpeg: Option<&[u8]>) -> String {
    let mut m = vec![format!("{{\"role\":\"system\",\"content\":{}}}", quote(RULE))];
    let from = turns.len().saturating_sub(PAST);
    for (n, t) in turns.iter().enumerate().skip(from) {
        let role = if t.me { "user" } else { "assistant" };
        let text = quote(&t.text);
        m.push(match jpeg.filter(|_| n + 1 == turns.len() && t.me) {
            Some(j) => format!(
                "{{\"role\":\"user\",\"content\":[{{\"type\":\"text\",\"text\":{text}}},{{\"type\":\"image_url\",\"image_url\":{{\"url\":\"data:image/jpeg;base64,{}\"}}}}]}}",
                base64(j)
            ),
            None => format!("{{\"role\":\"{role}\",\"content\":{text}}}"),
        });
    }
    format!("{{\"model\":{},\"messages\":[{}]}}", quote(model), m.join(","))
}

/// Cevabi ya da kullaniciya soylenecek hatayi okur.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn read(code: u32, src: &str) -> Result<String, String> {
    let j = Json::parse(src).unwrap_or(Json::Null);
    if code == 200 {
        let c = j.get("choices").list().first().map_or(&Json::Null, |c| c.get("message").get("content"));
        let t = match c.text() {
            Some(t) => t.to_string(),
            // Bazi servisler cevabi parca parca verir.
            None => c.list().iter().filter_map(|p| p.get("text").text()).collect(),
        };
        let t = plain(&t);
        return if t.is_empty() { Err("Boş cevap geldi, bir daha dene".into()) } else { Ok(t) };
    }
    // Hata nesnesi bazen liste icinde gelir.
    let e = if j.list().is_empty() { &j } else { &j.list()[0] };
    let said = e.get("error").get("message").text().or(e.get("message").text()).or(e.get("error").text()).unwrap_or("").to_string();
    let low = said.to_lowercase();
    Err(match code {
        401 | 403 => "Anahtar geçersiz görünüyor, dişliden yenisini gir".into(),
        _ if low.contains("api key") => "Anahtar geçersiz görünüyor, dişliden yenisini gir".into(),
        429 => "Kotan doldu ya da çok hızlı sordun, biraz bekle".into(),
        404 => "Bu model artık yok. Ayar dosyasında yapay_zeka_modeli satırına yenisini yaz".into(),
        413 => "Seçtiğin alan çok büyük, daha küçük bir yer seç".into(),
        500.. => "Servis şu an cevap veremiyor, birazdan dene".into(),
        _ if !said.is_empty() => said.chars().take(220).collect(),
        _ => format!("Servis soruyu kabul etmedi ({code})"),
    })
}

/// Kucuk pencerede isaretler okunmaz: kalin, baslik ve kod isaretlerini temizler.
pub fn plain(s: &str) -> String {
    let mut out = Vec::new();
    for l in s.trim().lines() {
        let t = l.trim_end();
        if t.trim_start().starts_with("```") {
            continue;
        }
        let pad = &t[..t.len() - t.trim_start().len()];
        let mut k = t.trim_start().trim_start_matches('#').trim_start().to_string();
        if let Some(r) = k.strip_prefix("* ").or(k.strip_prefix("- ")) {
            k = format!("•  {r}");
        }
        out.push(format!("{pad}{}", k.replace("**", "").replace('`', "")));
    }
    // Ust uste bos satir birakma.
    out.dedup_by(|a, b| a.trim().is_empty() && b.trim().is_empty());
    out.join("\n").trim().to_string()
}

/// "http://localhost:11434/v1" -> (guvenli mi, makine, kapi, yol)
#[cfg_attr(not(windows), allow(dead_code))]
pub fn split(url: &str) -> Option<(bool, String, u16, String)> {
    let (safe, rest) = match url.split_once("://")? {
        ("https", r) => (true, r),
        ("http", r) => (false, r),
        _ => return None,
    };
    let (host, path) = rest.split_once('/').map_or((rest, String::new()), |(h, p)| (h, format!("/{}", p.trim_end_matches('/'))));
    let (host, port) = match host.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (host, if safe { 443 } else { 80 }),
    };
    (!host.is_empty()).then(|| (safe, host.to_string(), port, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn istek_dogru_kurulur() {
        assert_eq!((base64(b"Man"), base64(b"Ma"), base64(b"M"), base64(b"")), ("TWFu".into(), "TWE=".into(), "TQ==".into(), "".into()));
        let t = [Turn { me: true, text: "ilk \"soru\"\n".into() }, Turn { me: false, text: "cevap".into() }, Turn { me: true, text: "bu ne?".into() }];
        let j = Json::parse(&body("m", &t, Some(b"Man"))).expect("gecerli JSON");
        let m = j.get("messages").list();
        assert_eq!(m.len(), 4);
        assert_eq!(m[1].get("content").text(), Some("ilk \"soru\"\n"));
        assert_eq!(m[2].get("role").text(), Some("assistant"));
        let parts = m[3].get("content").list();
        assert_eq!(parts[1].get("image_url").get("url").text(), Some("data:image/jpeg;base64,TWFu"));
        assert!(!body("m", &t, None).contains("image_url"));
    }

    #[test]
    fn cevap_ve_hatalar_okunur() {
        let ok = r#"{"choices":[{"message":{"role":"assistant","content":"**Ay** resmi\n\n\n- `krater`\n"}}]}"#;
        assert_eq!(read(200, ok).unwrap(), "Ay resmi\n\n•  krater");
        let parts = r#"{"choices":[{"message":{"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}]}}]}"#;
        assert_eq!(read(200, parts).unwrap(), "ab");
        assert!(read(200, "{}").is_err() && read(200, "bozuk").is_err());
        assert!(read(400, r#"[{"error":{"code":400,"message":"API key not valid."}}]"#).unwrap_err().contains("Anahtar"));
        assert!(read(429, "").unwrap_err().contains("Kotan"));
        assert_eq!(read(400, r#"{"error":{"message":"too long"}}"#).unwrap_err(), "too long");
    }

    #[test]
    fn adres_bolunur() {
        assert_eq!(split("http://localhost:11434/v1/"), Some((false, "localhost".into(), 11434, "/v1".into())));
        for s in ALL.iter().filter(|s| !s.url.is_empty()) {
            let (safe, host, port, _) = split(s.url).unwrap();
            assert!(safe && port == 443 && host.contains('.'), "{}: anahtar yalnizca sifreli gider", s.name);
        }
        assert_eq!((split("ftp://a"), split("localhost")), (None, None));
    }
}
