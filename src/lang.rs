//! Arayuzun dili. Kodda butun yazilar Turkcedir; baska dil secilince cizilmeden once `assets/az.txt`
//! sozlugunden cevrilir. Kullanicinin kendi yazilari (notlar, sarki ve dosya adlari) cevrilmez:
//! onlar `Canvas::own` icinde cizilir.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::OnceLock;

/// (ayar dosyasindaki ad, gorunen ad)
pub const LANGS: [(&str, &str); 2] = [("turkce", "Türkçe"), ("azerice", "Azərbaycanca")];
pub const AZ: usize = 1;

static NOW: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static MADE: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::new());
}

#[cfg(not(test))]
pub fn set(n: usize) {
    NOW.store(n.min(LANGS.len() - 1), Relaxed);
}

#[cfg(not(test))]
pub fn az() -> bool {
    NOW.load(Relaxed) == AZ
}

// Testler ayni anda calisir; biri dili degistirince otekiler etkilenmesin.
#[cfg(test)]
thread_local! {
    static MINE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
pub fn set(n: usize) {
    let _ = &NOW;
    let _ = Relaxed;
    MINE.set(n);
}
#[cfg(test)]
pub fn az() -> bool {
    MINE.get() == AZ
}

struct Shape {
    /// `{}`lerin arasindaki sabit parcalar
    from: Vec<&'static str>,
    to: Vec<&'static str>,
}

struct Table {
    exact: HashMap<&'static str, String>,
    shapes: Vec<Shape>,
}

fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../assets/az.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.trim_end_matches('\r').split_once(" => "))
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table { exact: HashMap::new(), shapes: Vec::new() };
        for (a, b) in rows() {
            if a.contains("{}") {
                t.shapes.push(Shape { from: a.split("{}").collect(), to: b.split("{}").collect() });
            } else {
                t.exact.insert(a, b.replace("\\n", "\n"));
            }
        }
        // Once en cok sabit yazisi olan: "{} dk önce", "{} dk"dan once denenir.
        t.shapes.sort_by_key(|s| std::cmp::Reverse(s.from.iter().map(|p| p.len()).sum::<usize>()));
        t
    })
}

/// Kalip tutuyorsa `{}` yerindekiler
fn holes<'a>(from: &[&str], s: &'a str) -> Option<Vec<&'a str>> {
    let (first, last) = (from[0].replace("\\n", "\n"), from[from.len() - 1].replace("\\n", "\n"));
    let mut rest = s.strip_prefix(first.as_str())?.strip_suffix(last.as_str())?;
    let mut out = Vec::new();
    for p in &from[1..from.len() - 1] {
        let (a, b) = rest.split_once(p)?;
        out.push(a);
        rest = b;
    }
    out.push(rest);
    out.iter().all(|h| !h.is_empty()).then_some(out)
}

fn find(s: &str, deep: u32) -> Option<String> {
    let t = table();
    if let Some(v) = t.exact.get(s) {
        return Some(v.clone());
    }
    if deep > 3 {
        return None;
    }
    t.shapes.iter().find_map(|k| {
        let h = holes(&k.from, s)?;
        let mut out = k.to[0].replace("\\n", "\n");
        for (h, p) in h.iter().zip(&k.to[1..]) {
            out += &find(h, deep + 1).unwrap_or_else(|| h.to_string());
            out += p;
        }
        Some(out)
    })
}

/// Secili dildeki karsiligi; yoksa oldugu gibi.
pub fn tr(s: &str) -> Cow<'_, str> {
    if !az() || s.len() < 2 {
        return Cow::Borrowed(s);
    }
    MADE.with_borrow_mut(|m| {
        if let Some(v) = m.get(s) {
            return v.clone().map_or(Cow::Borrowed(s), Cow::Owned);
        }
        if m.len() > 1500 {
            m.clear();
        }
        let v = find(s, 0);
        m.insert(s.to_string(), v.clone());
        v.map_or(Cow::Borrowed(s), Cow::Owned)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kaliplar_ve_ic_ice_yazilar_cevrilir() {
        assert_eq!(tr("Ayarlar dosyası"), "Ayarlar dosyası");
        assert_eq!(tr("Bugün"), "Bugün", "Turkcede dokunulmaz");
        set(AZ);
        for (a, b) in [
            ("Hava durumu", "Hava"), ("5 dk önce", "5 dəq əvvəl"), ("25 dk çalış, 5 dk mola", "25 dəq çalış, 5 dəq fasilə"), ("Süs: Kar", "Bəzək: Qar"),
            ("En yüksek 9°   En düşük 2°   Hissedilen 5°", "Ən yüksək 9°   Ən aşağı 2°   Hiss olunan 5°"),
            ("14:00   6°, Bulutlu, yağış ihtimali %60, rüzgâr 14 km/sa", "14:00   6°, Buludlu, yağıntı ehtimalı %60, külək 14 km/saat"),
            ("Kilitle: emin misin? Bir daha bas.", "Kilidlə: əminsən? Bir də bas."), ("Discord mikrofonunu açtı", "Discord mikrofonunu açdı"),
            ("Ankara", "Ankara"), ("Yeni sürüm kendiliğinden iner. Şu an 0.1.6", "Yeni versiya özü yüklənir. İndi 0.1.6"),
        ] {
            assert_eq!(tr(a), b);
        }
    }

    #[test]
    fn sozluk_tutarli() {
        let mut seen = HashMap::new();
        for (a, b) in rows() {
            assert_eq!(a.matches("{}").count(), b.matches("{}").count(), "{a}");
            assert!(a.matches("{}").count() == 0 || a.split("{}").any(|p| p.chars().any(|c| c.is_alphabetic())), "{a}");
            assert!(seen.insert(a, b).is_none(), "iki kez: {a}");
        }
        let n = include_str!("../assets/az.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count();
        assert_eq!(n, seen.len(), "ok isareti olmayan satir var");
    }

    /// Koddaki her Turkce yazinin karsiligi olmali; yeni yazi ekleyip cevirmeyi unutunca burada gorulur.
    #[test]
    fn cevrilmemis_yazi_kalmadi() {
        fn walk(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for f in std::fs::read_dir(d).unwrap().flatten() {
                let p = f.path();
                if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|e| e == "rs") { out.push(p) }
            }
        }
        // Ekranda gorunmeyen ya da dili baska yoldan secilen yazilar
        const SKIP: [&str; 9] = ["preview.rs", "lang.rs", "config.rs", "remind.rs", "date.rs", "calc.rs", "lyrics.rs", "past.rs", "text.rs"];
        const FINE: [&str; 16] = [
            "Kullanıcının masaüstündeki küçük bir penceresinden cevap veriyorsun. Sorunun dilinde, kısa ve net yaz. Tablo ve başlık kullanma.",
            "kapalı", "{:02}:00   {}, {}{rain}, rüzgâr {} km/sa",
            "Buğu", "Buğu.lnk", "PAZARTESİ", "ÇARŞAMBA", "PERŞEMBE", "CUMARTESİ", "hayır", "boşluk", " Avrcp Aktarımı", "resim ekran görüntüsü fotoğraf {}x{}", "mikrofonunu ve kameranı", "kameranı", "{name} {what} açtı",
        ];
        let mut all = Vec::new();
        walk(std::path::Path::new("src"), &mut all);
        let have: std::collections::HashSet<&str> = rows().map(|r| r.0).collect();
        let mut miss = Vec::new();
        for f in all.iter().filter(|f| !SKIP.contains(&f.file_name().unwrap().to_str().unwrap())) {
            let src = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
            let src = src.split("#[cfg(test)]\nmod tests").next().unwrap();
            for l in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
                // Tirnak icleri; kacisli tirnak yazilarda gecmez.
                for s in l.replace("\\\"", "").split('"').skip(1).step_by(2) {
                    if !s.chars().any(|c| "çğışöüÇĞİŞÖÜ".contains(c)) || FINE.contains(&s) || s.starts_with("Buğu {}\\n") {
                        continue;
                    }
                    let mut k = String::new();
                    let mut deep = false;
                    for c in s.chars() {
                        match c {
                            '{' => { deep = true; k.push('{') }
                            '}' => { deep = false; k.push('}') }
                            c if !deep => k.push(c),
                            _ => {}
                        }
                    }
                    let end = format!("{k}{{}}");
                    let parts = [format!("{{}}{k}"), end.clone()];
                    if !have.contains(k.as_str()) && !parts.iter().any(|p| have.contains(p.as_str())) {
                        miss.push(format!("{}: {s}", f.display()));
                    }
                }
            }
        }
        assert!(miss.is_empty(), "{} yazi cevrilmemis:\n{}", miss.len(), miss.join("\n"));
    }
}
