//! Yapilacaklardaki saatler: "18:00 kargoyu ver", "yarın 09.30 toplantı", "3 Ocak 10:00 dişçi".
//! Saf hesap; kontrol saatle birlikte dakikada bir yapilir.

use crate::date;
use crate::state::Clock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    /// Gece yarisindan beri dakika
    pub minute: u16,
    /// (gun, ay); None = her gun, tik atilana kadar
    pub date: Option<(u8, u8)>,
    /// "her pazartesi", "hafta içi": haftanin gunleri, bit bit (1 = Pazartesi); 0 = yok
    pub week: u8,
}

const WORKDAYS: u8 = 0b001_1111;
const WEEKEND: u8 = 0b110_0000;

/// Bu birimler gelirse "1.25 kg" saat degil miktardir.
const UNITS: [&str; 27] = [
    "kg", "gr", "g", "lt", "l", "ml", "litre", "kilo", "tl", "lira", "m", "cm", "km", "dolar", "euro", "₺", "$", "€", "%", "metre", "adet",
    "saat", "dk", "dakika", "puan", "gb", "mb",
];

fn is_unit(w: &str) -> bool {
    UNITS.contains(&low(w).trim_end_matches([',', '.', ')', '!', '?', ';', ':']))
}

fn low(s: &str) -> String {
    s.chars().map(|c| match c {
        'I' => 'ı',
        'İ' => 'i',
        c => c.to_lowercase().next().unwrap_or(c),
    }).collect()
}

/// Sozcugun basindaki saat: "18:00", "9.30", "18:00'de". Donen: dakika ve noktayla mi yazildi.
fn time(word: &str) -> Option<(u16, bool)> {
    let n = word.bytes().take_while(u8::is_ascii_digit).count();
    let sep = *word.as_bytes().get(n)?;
    if !(1..=2).contains(&n) || !matches!(sep, b':' | b'.') {
        return None;
    }
    let mm = word.get(n + 1..n + 3)?;
    if !mm.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // "10:15:30", "18:005" ya da "1.250.000" saat degil.
    if word[n + 3..].starts_with(|c: char| c.is_ascii_digit() || matches!(c, ':' | '.') && word.len() > n + 4) {
        return None;
    }
    // "15.50₺", "2.50kg"
    if sep == b'.' && word[n + 3..].starts_with(|c: char| c.is_alphabetic() || matches!(c, '₺' | '$' | '€' | '%')) {
        return None;
    }
    let (h, m): (u16, u16) = (word[..n].parse().ok()?, mm.parse().ok()?);
    (h < 24 && m < 60).then_some((h * 60 + m, sep == b'.'))
}

/// Kesme isaretinden once kalan: "9'da" -> "9".
fn stem(w: &str) -> &str {
    w.split(['\'', '’']).next().unwrap_or("").trim_end_matches([',', '.'])
}

/// "akşam 8:30" 20:30'dur.
fn evening(part: &str, m: u16) -> u16 {
    match part {
        "akşam" | "aksam" | "akşama" | "axşam" if (4 * 60..12 * 60).contains(&m) => m + 720,
        "gece" | "gecə" if (9 * 60..12 * 60).contains(&m) => m + 720,
        "gece" | "gecə" if (720..780).contains(&m) => m - 720,
        "öğlen" | "öğleden" | "ikindi" | "günorta" if (60..6 * 60).contains(&m) => m + 720,
        _ => m,
    }
}

/// Yazinin icindeki saat ve onun yeri: (dakika, bas, son).
fn find_time(text: &str) -> Option<(u16, usize, usize)> {
    find_clock(text).or_else(|| find_bare(text))
}

/// Dakikasiz yazilan saat: "saat 9'da", "akşam 8'de", "saat 9 buçukta". Karismasin diye ya "saat" ister ya ek.
fn find_bare(text: &str) -> Option<(u16, usize, usize)> {
    let w: Vec<&str> = text.split_whitespace().collect();
    let part = |s: &str| matches!(s, "sabah" | "akşam" | "aksam" | "akşama" | "gece" | "öğlen" | "öğleden" | "ikindi");
    let end = |s: &str| s.as_ptr() as usize - text.as_ptr() as usize + s.len();
    (1..w.len()).find_map(|n| {
        let h: u16 = stem(w[n]).parse().ok().filter(|h| *h < 24)?;
        let before: Vec<String> = w[..n].iter().rev().take(3).map(|s| low(s)).collect();
        let day = before.iter().find(|s| part(s)).map_or("", |s| s.as_str());
        let suffix = w[n].contains(['\'', '’']);
        let half = w.get(n + 1).is_some_and(|x| low(x).starts_with("buçu"));
        let said = before[0] == "saat";
        if !said && !(suffix && (part(&before[0]) || before[0] == "sonra")) || w.get(n + 1).is_some_and(|u| is_unit(u)) {
            return None;
        }
        let from = end(w[n]) - w[n].len();
        Some((evening(day, h * 60 + half as u16 * 30), from, end(w[n + half as usize])))
    })
}

fn find_clock(text: &str) -> Option<(u16, usize, usize)> {
    let mut first = true;
    let mut day = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(w) = words.next() {
        let from = w.as_ptr() as usize - text.as_ptr() as usize;
        let open = w.trim_start_matches(['(', '[', '"']);
        let from = from + w.len() - open.len();
        if let Some((min, dot)) = time(open) {
            let unit = words.peek().is_some_and(|n| is_unit(n));
            // Noktali yazim ("18.30") yalnizca basta ya da "saat"ten sonra saattir.
            if !dot || (first && !unit) {
                return Some((evening(&day, min), from, from + open.len()));
            }
        }
        if !matches!(low(w).as_str(), "saat" | "sonra") {
            day = low(w);
        }
        // "saat 18.30", "yarın 9.30", "3 Ocak 9.30" basta sayilir.
        let k = low(w);
        first &= matches!(k.as_str(), "saat" | "yarın" | "yarin" | "bugün" | "bugun" | "her" | "gün" | "hafta" | "içi" | "sonu" | "sabah" | "akşam" | "gece" | "öğlen" | "günleri")
            || month(w).is_some() || day_of(w).is_some() || w.parse::<u8>().is_ok();
    }
    None
}

fn month(w: &str) -> Option<u8> {
    let w = low(w);
    [date::MONTHS, date::MONTHS_AZ].iter().find_map(|t| t.iter().position(|m| low(m) == stem(&w))).map(|n| n as u8 + 1)
}

fn day_of(w: &str) -> Option<u8> {
    let w = low(w);
    date::DAYS.iter().position(|d| low(d) == stem(&w)).map(|n| n as u8)
}

/// Azericede gun adlari iki kelime olabilir ve "sabah" yarin demektir: zaman kelimeleri Turkcesine cevrilir.
/// Geri kalan yaziya dokunulmaz.
fn plain(text: &str) -> String {
    if !crate::lang::az() {
        return text.into();
    }
    let w: Vec<&str> = text.split_whitespace().collect();
    let (mut out, mut n): (Vec<&str>, usize) = (Vec::new(), 0);
    while n < w.len() {
        let (a, b) = (low(w[n]), w.get(n + 1).map(|b| low(b)).unwrap_or_default());
        let two = match (stem(&a), stem(&b)) {
            ("bazar", "ertəsi") => "pazartesi",
            ("çərşənbə", "axşamı") => "salı",
            ("cümə", "axşamı") => "perşembe",
            ("bu", "gün") => "bugün",
            ("həftə", "içi") => "hafta içi",
            ("həftə", "sonu") => "hafta sonu",
            _ => "",
        };
        if !two.is_empty() {
            out.push(two);
            n += 2;
            continue;
        }
        out.push(match stem(&a) {
            "çərşənbə" => "çarşamba",
            "cümə" => "cuma",
            "şənbə" => "cumartesi",
            "bazar" => "pazar",
            "sabah" => "yarın",
            "hər" => "her",
            "axşam" => "akşam",
            "gecə" => "gece",
            "günorta" => "öğlen",
            "dəq" | "dəqiqə" => "dk",
            "yarım" => "yarım",
            _ => w[n],
        });
        n += 1;
    }
    out.join(" ")
}

/// Yinelenen gunler: "her pazartesi", "salı günleri", "hafta içi".
fn week(text: &str) -> u8 {
    let text = &plain(text);
    let w: Vec<String> = text.split_whitespace().map(low).collect();
    let has = |a: &str, b: &[&str]| w.windows(2).any(|p| p[0] == a && b.contains(&stem(&p[1])));
    let named = w.windows(2).any(|p| p[0] == "her" && day_of(&p[1]).is_some()) || w.iter().any(|k| matches!(stem(k), "günleri" | "gunleri"));
    let mut all = 0;
    if has("hafta", &["içi", "ici"]) {
        all |= WORKDAYS;
    }
    if has("hafta", &["sonu", "sonları"]) {
        all |= WEEKEND;
    }
    // "salı ve cuma günleri"
    if named {
        all |= w.iter().filter_map(|k| day_of(k)).fold(0, |a, n| a | 1 << n);
    }
    all
}

fn find_date(text: &str) -> Option<(u8, u8)> {
    let w: Vec<&str> = text.split_whitespace().collect();
    w.windows(2).find_map(|p| {
        let (d, m) = (p[0].parse::<u8>().ok()?, month(p[1])?);
        (1..=date::days_in(2024, m)).contains(&d).then_some((d, m))
    })
}

pub fn find(text: &str) -> Option<When> {
    let (minute, ..) = find_time(text)?;
    let date = find_date(text);
    Some(When { minute, date, week: if date.is_none() { week(text) } else { 0 } })
}

/// Takvimde bu gunun altina nokta konsun mu? Her gunku hatirlatmalar sayilmaz.
pub fn on_day(w: When, y: i32, m: u8, d: u8) -> bool {
    w.date == Some((d, m)) || w.week >> date::weekday(y, m, d) & 1 == 1
}

/// Saat ve tarih cikarilinca kalan yazi: listede ve haberde gorunen ad.
pub fn title(text: &str) -> String {
    let Some((_, a, b)) = find_time(text) else { return text.trim().into() };
    let head = text[..a].trim_end();
    let head = head.strip_suffix("saat").or(head.strip_suffix("Saat")).unwrap_or(head);
    let all = format!("{} {}", head, &text[b..]);
    let w: Vec<&str> = all.split_whitespace().collect();
    let mut out: Vec<&str> = Vec::new();
    let mut n = 0;
    while n < w.len() {
        // "28 Aralık"
        if w[n].parse::<u8>().is_ok() && w.get(n + 1).is_some_and(|m| month(m).is_some()) {
            n += 2;
            continue;
        }
        out.push(w[n]);
        n += 1;
    }
    let s = out.join(" ");
    let s = s.trim_matches([',', '-', ':', ' ']);
    if s.is_empty() { text.trim().into() } else { s.into() }
}

/// 1970'ten beri gecen gun (yerel takvim).
fn days(y: i32, m: u8, d: u8) -> i64 {
    let y = y as i64 - (m <= 2) as i64;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + doy - 719_468
}

/// Yerel saatle dakika sayaci; saat kontrolleri bununla karsilastirilir.
pub fn minutes(c: &Clock) -> i64 {
    days(c.year as i32, c.month.max(1), c.day.max(1)) * 1440 + c.hour as i64 * 60 + c.minute as i64
}

/// `last`tan sonra, `now`a kadar (dahil) vakti geldi mi?
pub fn due(w: When, last: i64, now: i64, year: i32) -> bool {
    let at = (now - w.minute as i64).div_euclid(1440) * 1440 + w.minute as i64;
    if at <= last || at <= now - 1440 {
        return false;
    }
    let today = at.div_euclid(1440);
    if w.week != 0 {
        // 1 Ocak 1970 Persembe idi.
        return w.week >> (today + 3).rem_euclid(7) & 1 == 1;
    }
    let Some((d, m)) = w.date else { return true };
    // Yil yazilmaz; bugune en yakin olan kastedilir.
    let near = (year - 1..=year + 1).map(|y| days(y, m, d.min(date::days_in(y, m)))).min_by_key(|x| (x - today).abs());
    near.is_some_and(|x| (0..30).contains(&(today - x)))
}

/// Kaydederken goreli gunleri tarihe cevirir: "yarın 09:00 toplantı" -> "28 Aralık 09:00 toplantı".
/// Boylece not ertesi gun okundugunda da dogru gunu gosterir. Saat yoksa yaziya dokunulmaz.
pub fn fix_day(own: &str, c: &Clock) -> String {
    let text = plain(own);
    let text = text.as_str();
    if let Some(t) = after(text, c) {
        return t;
    }
    let Some((minute, ..)) = find_time(text) else { return text.into() };
    if find_date(text).is_some() || week(text) != 0 {
        return own.into();
    }
    let today = c.monday() as i64;
    for w in text.split_whitespace() {
        let k = low(w);
        let ahead = match stem(&k) {
            "bugün" | "bugun" => 0,
            "yarın" | "yarin" => 1,
            k => {
                let Some(n) = date::DAYS.iter().position(|d| low(d) == k) else { continue };
                let gap = (n as i64 - today).rem_euclid(7);
                // Bugunun adi ve saati gectiyse haftaya.
                if gap == 0 && minute <= c.hour as u16 * 60 + c.minute as u16 { 7 } else { gap }
            }
        };
        let (d, m) = ahead_of(c, ahead);
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        return format!("{}{} {}{}", &text[..at], d, date::month(m), &text[at + w.len()..]);
    }
    own.into()
}

/// Bugunden `n` gun sonrasi: (gun, ay)
fn ahead_of(c: &Clock, n: i64) -> (i64, u8) {
    let (mut y, mut m, mut d) = (c.year as i32, c.month, c.day as i64 + n);
    while d > date::days_in(y, m) as i64 {
        d -= date::days_in(y, m) as i64;
        (y, m) = date::shift(y, m, 1);
    }
    (d, m)
}

/// "10 dk sonra çayı kapat" -> "18:40 çayı kapat"
fn after(text: &str, c: &Clock) -> Option<String> {
    let w: Vec<&str> = text.split_whitespace().collect();
    let n = (2..w.len()).find(|n| low(w[*n]).trim_end_matches([',', ':']) == "sonra")?;
    let unit = match low(w[n - 1]).as_str() {
        "dk" | "dakika" => 1.0,
        "saat" => 60.0,
        _ => return None,
    };
    let count = match low(w[n - 2]).as_str() {
        "yarım" if unit == 60.0 => 0.5,
        "bir" => 1.0,
        "buçuk" if n > 2 => w[n - 3].parse::<f32>().ok()? + 0.5,
        k => k.replace(',', ".").parse::<f32>().ok()?,
    };
    let half = low(w[n - 2]) == "buçuk";
    let min = (count * unit).round() as i64;
    if !(1..=24 * 60).contains(&min) {
        return None;
    }
    let at = c.hour as i64 * 60 + c.minute as i64 + min;
    let (d, m) = ahead_of(c, at / 1440);
    // Gece yarisini asiyorsa gunu de yazilir.
    let day = if at >= 1440 { format!("{d} {} ", date::month(m)) } else { String::new() };
    let from = n - 2 - half as usize;
    let rest: Vec<&str> = w[..from].iter().chain(&w[n + 1..]).copied().collect();
    Some(format!("{day}{:02}:{:02} {}", at / 60 % 24, at % 60, rest.join(" ")).trim().into())
}

/// Satirin altindaki kucuk yazi: "18:00" ya da "28 Aralık 09:00".
pub fn label(w: When) -> String {
    let t = format!("{:02}:{:02}", w.minute / 60, w.minute % 60);
    match w.date {
        Some((d, m)) => format!("{d} {} {t}", date::month(m)),
        None => match w.week {
            0 => t,
            WORKDAYS => format!("Hafta içi {t}"),
            WEEKEND => format!("Hafta sonu {t}"),
            k if k.count_ones() == 1 => format!("Her {} {t}", date::day(k.trailing_zeros() as usize)),
            k => {
                let v: Vec<&str> = (0..7).filter(|n| k >> n & 1 == 1).map(date::short).collect();
                format!("{} {t}", v.join(", "))
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Clock = Clock { hour: 17, minute: 30, weekday: 0, day: 27, month: 12, year: 2026 }; // Pazar

    fn m(s: &str) -> Option<u16> {
        find(s).map(|w| w.minute)
    }

    #[test]
    fn saati_bulur() {
        assert_eq!(m("18:00 kargoyu ver"), Some(1080));
        assert_eq!(m("9:05 ilaç"), Some(545));
        assert_eq!(m("18.30 toplantı"), Some(1110));
        assert_eq!(m("saat 18.30 toplantı"), Some(1110));
        assert_eq!(m("kargoyu ver 18:00"), Some(1080));
        assert_eq!(m("Saat 18:00'de kargoyu ver"), Some(1080));
        assert_eq!(m("yarın 9.30 dişçi"), Some(570));
        assert_eq!(m("10:00-11:00 ders"), Some(600));
        assert_eq!(m("toplantı (14:15)"), Some(855));
    }

    #[test]
    fn saat_olmayani_saat_sanmaz() {
        for s in ["", "süt al", "1.25 kg kıyma", "1.50 lira", "24:00 x", "12:60 x", "3:2 maç", "16:9 ekran", "1.250.000 lira", "10:15:30", "sürüm 2.10 yükle", "v1.20", "2.5 saat", "192.168.1.10", "15.50 ₺ ekmek", "15.50₺ ekmek", "2.50 metre kumaş", "1.30 saat yürü", "akşam 2 ekmek al", "saat 3 adet al", "9 yumurta"] {
            assert_eq!(m(s), None, "{s}");
        }
    }

    #[test]
    fn gunun_vaktiyle_yazilan_saat() {
        for (s, h, min) in [("akşam 8:30 yemek", 20, 30), ("akşam 8'de yemek", 20, 0), ("saat 9'da ara", 9, 0), ("yarın saat 9 dişçi", 9, 0), ("sabah 7'de kalk", 7, 0), ("akşam saat 8 buçukta film", 20, 30), ("gece 12:00 yat", 0, 0), ("öğleden sonra 3'te toplantı", 15, 0), ("akşam 20:00 maç", 20, 0)] {
            assert_eq!(m(s), Some(h * 60 + min), "{s}");
        }
        assert_eq!(title("saat 9'da ara"), "ara");
        assert_eq!(title("akşam saat 8 buçukta film"), "akşam film");
    }

    #[test]
    fn yinelenen_gunler() {
        let w = find("her pazartesi 09:00 rapor").unwrap();
        assert_eq!((w.week, w.date), (1, None));
        assert_eq!(fix_day("her pazartesi 09:00 rapor", &NOW), "her pazartesi 09:00 rapor");
        assert_eq!(label(w), "Her Pazartesi 09:00");
        let nine = (minutes(&NOW) / 1440) * 1440 + 540;
        assert!(!due(w, nine - 1, nine, 2026), "bugun pazar");
        assert!(due(w, nine + 1439, nine + 1440, 2026));
        assert!(!due(w, nine + 2879, nine + 2880, 2026) && due(w, nine + 8 * 1440 - 1, nine + 8 * 1440, 2026));
        assert_eq!(label(find("hafta içi 07.30 kalk").unwrap()), "Hafta içi 07:30");
        assert_eq!(label(find("salı ve cuma günleri 18:00 spor").unwrap()), "Sal, Cum 18:00");
        assert!(on_day(w, 2026, 12, 28) && !on_day(w, 2026, 12, 29));
    }

    #[test]
    fn kilavuzdaki_ornekler_calisir() {
        for s in ["18:00 kargoyu ver", "yarın 09:00 toplantı", "28 Aralık 14:30 dişçi", "cuma 20:00 maç", "her pazartesi 09:00 rapor",
            "10 dk sonra çayı kapat", "akşam 8'de annemi ara", "hafta içi 07:30 ilaç"] {
            assert!(find(&fix_day(s, &NOW)).is_some(), "{s}");
        }
        assert_eq!(find("akşam 8'de annemi ara").unwrap().minute, 20 * 60);
    }

    #[test]
    fn sure_sonra_saate_doner() {
        let f = |s: &str| fix_day(s, &NOW);
        assert_eq!(f("10 dk sonra çayı kapat"), "17:40 çayı kapat");
        assert_eq!(f("fırını kapat yarım saat sonra"), "18:00 fırını kapat");
        assert_eq!(f("1 buçuk saat sonra ara"), "19:00 ara");
        assert_eq!(f("8 saat sonra ilaç"), "28 Aralık 01:30 ilaç");
        assert_eq!(f("yemekten sonra ilaç"), "yemekten sonra ilaç");
    }

    #[test]
    fn vakti_gelince_bir_kez_haber_verir() {
        let w = find("18:00 kargo").unwrap();
        let now = minutes(&NOW);
        assert!(!due(w, now - 1, now, 2026));
        assert!(due(w, now + 29, now + 30, 2026));
        assert!(!due(w, now + 30, now + 31, 2026), "ikinci kez calmaz");
        // Bilgisayar uyumustu, 18:20'de acildi.
        assert!(due(w, now, now + 50, 2026));
        // Ertesi gun yine hatirlatir.
        assert!(due(w, now + 30 + 1439, now + 30 + 1440, 2026));
        // Uc gun kapali kaldi: yalnizca son gune bakilir, saat henuz gelmediyse dun gecmis sayilir.
        assert!(due(w, now - 4320, now, 2026));
    }

    #[test]
    fn tarihli_hatirlatma_gununu_bekler() {
        let w = find("28 Aralık 09:00 toplantı").unwrap();
        assert_eq!(w.date, Some((28, 12)));
        let nine = (minutes(&NOW) / 1440) * 1440 + 540;
        assert!(!due(w, nine - 1, nine, 2026), "bugun degil");
        assert!(due(w, nine + 1439, nine + 1440, 2026));
        assert!(due(w, nine + 2879, nine + 2880, 2026), "tik atilmadiysa ertesi gun de");
        // Yil donumu: aralikta yazilan 3 Ocak gelecek yildir.
        let w = find("3 Ocak 10:00 dişçi").unwrap();
        let day = 1440 * 7 + nine + 60;
        assert!(!due(w, nine + 59, nine + 60, 2026));
        assert!(due(w, day - 1, day, 2027));
    }

    #[test]
    fn goreli_gun_tarihe_doner() {
        let f = |s: &str| fix_day(s, &NOW);
        assert_eq!(f("yarın 09:00 toplantı"), "28 Aralık 09:00 toplantı");
        assert_eq!(f("toplantı Cuma 10:00"), "toplantı 1 Ocak 10:00");
        assert_eq!(f("pazar 18:00 maç"), "27 Aralık 18:00 maç");
        assert_eq!(f("pazar 10:00 maç"), "3 Ocak 10:00 maç");
        assert_eq!(f("yarın süt al"), "yarın süt al");
        assert_eq!(f("18:00 kargo"), "18:00 kargo");
        assert_eq!(f("5 Mart 12:00 yarın"), "5 Mart 12:00 yarın");
    }

    #[test]
    fn baslikta_saat_yazmaz() {
        assert_eq!(title("18:00 kargoyu ver"), "kargoyu ver");
        assert_eq!(title("Saat 18:00'de kargoyu ver"), "kargoyu ver");
        assert_eq!(title("kargoyu ver 18:00"), "kargoyu ver");
        assert_eq!(title("28 Aralık 09:30 dişçi randevusu"), "dişçi randevusu");
        assert_eq!(title("18:00"), "18:00");
        assert_eq!(label(find("28 Aralık 9:00 x").unwrap()), "28 Aralık 09:00");
    }

    #[test]
    fn gun_sayaci_dogru() {
        assert_eq!(days(1970, 1, 1), 0);
        assert_eq!(days(2000, 3, 1), 11017);
        assert_eq!(days(2026, 12, 27) - days(2025, 12, 27), 365);
    }

    #[test]
    fn azerice_yazilan_zamani_anlar() {
        crate::lang::set(crate::lang::AZ);
        assert_eq!(fix_day("sabah 09:00 iclas", &NOW), "28 Dekabr 09:00 iclas");
        assert_eq!(fix_day("bazar ertəsi 10:00 həkim", &NOW), "28 Dekabr 10:00 həkim");
        assert_eq!(fix_day("çərşənbə axşamı 10:00 həkim", &NOW), "29 Dekabr 10:00 həkim");
        assert_eq!(fix_day("çərşənbə 10:00 həkim", &NOW), "30 Dekabr 10:00 həkim");
        assert_eq!(fix_day("10 dəq sonra çayı söndür", &NOW), "17:40 çayı söndür");
        // Yinelenenler yazildigi gibi durur.
        let t = "hər cümə axşamı 09:00 hesabat";
        assert_eq!((fix_day(t, &NOW).as_str(), find(t).unwrap().week), (t, 1 << 3));
        assert_eq!(find("hər bazar 11:00 zəng").unwrap().week, 1 << 6);
        assert_eq!(find("28 Dekabr 14:30 diş həkimi").unwrap().date, Some((28, 12)));
        assert_eq!(m("axşam 8:30 film"), Some(20 * 60 + 30));
        assert_eq!(label(find(t).unwrap()), "Her Cümə axşamı 09:00");
        crate::lang::set(0);
        assert_eq!(fix_day("sabah 09:00 koşu", &NOW), "sabah 09:00 koşu", "Turkcede sabah gunun vaktidir");
    }
}
