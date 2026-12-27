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
}

/// Bu birimler gelirse "1.25 kg" saat degil miktardir.
const UNITS: [&str; 15] = ["kg", "gr", "g", "lt", "l", "ml", "litre", "kilo", "tl", "lira", "m", "cm", "km", "dolar", "euro"];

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
    let (h, m): (u16, u16) = (word[..n].parse().ok()?, mm.parse().ok()?);
    (h < 24 && m < 60).then_some((h * 60 + m, sep == b'.'))
}

/// Yazinin icindeki saat ve onun yeri: (dakika, bas, son).
fn find_time(text: &str) -> Option<(u16, usize, usize)> {
    let mut first = true;
    let mut words = text.split_whitespace().peekable();
    while let Some(w) = words.next() {
        let from = w.as_ptr() as usize - text.as_ptr() as usize;
        let open = w.trim_start_matches(['(', '[', '"']);
        let from = from + w.len() - open.len();
        if let Some((min, dot)) = time(open) {
            let unit = words.peek().is_some_and(|n| UNITS.contains(&low(n).trim_end_matches(|c: char| !c.is_alphanumeric())));
            // Noktali yazim ("18.30") yalnizca basta ya da "saat"ten sonra saattir.
            if !dot || (first && !unit) {
                return Some((min, from, from + w.len() - (w.len() - open.len())));
            }
        }
        // "saat 18.30", "yarın 9.30", "3 Ocak 9.30" basta sayilir.
        first &= matches!(low(w).as_str(), "saat" | "yarın" | "yarin" | "bugün" | "bugun") || month(w).is_some() || w.parse::<u8>().is_ok();
    }
    None
}

fn month(w: &str) -> Option<u8> {
    let w = low(w);
    let w = w.split(['\'', '’']).next().unwrap_or("").trim_end_matches([',', '.']);
    date::MONTHS.iter().position(|m| low(m) == w).map(|n| n as u8 + 1)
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
    Some(When { minute, date: find_date(text) })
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
    let Some((d, m)) = w.date else { return true };
    // Yil yazilmaz; bugune en yakin olan kastedilir.
    let today = at.div_euclid(1440);
    let near = (year - 1..=year + 1).map(|y| days(y, m, d.min(date::days_in(y, m)))).min_by_key(|x| (x - today).abs());
    near.is_some_and(|x| (0..30).contains(&(today - x)))
}

/// Kaydederken goreli gunleri tarihe cevirir: "yarın 09:00 toplantı" -> "28 Aralık 09:00 toplantı".
/// Boylece not ertesi gun okundugunda da dogru gunu gosterir. Saat yoksa yaziya dokunulmaz.
pub fn fix_day(text: &str, c: &Clock) -> String {
    let Some((minute, ..)) = find_time(text) else { return text.into() };
    if find_date(text).is_some() {
        return text.into();
    }
    let today = c.monday() as i64;
    for w in text.split_whitespace() {
        let k = low(w);
        let k = k.split(['\'', '’']).next().unwrap_or("").trim_end_matches(',');
        let ahead = match k {
            "bugün" | "bugun" => 0,
            "yarın" | "yarin" => 1,
            k => {
                let Some(n) = date::DAYS.iter().position(|d| low(d) == k) else { continue };
                let gap = (n as i64 - today).rem_euclid(7);
                // Bugunun adi ve saati gectiyse haftaya.
                if gap == 0 && minute <= c.hour as u16 * 60 + c.minute as u16 { 7 } else { gap }
            }
        };
        let (mut y, mut m, mut d) = (c.year as i32, c.month, c.day as i64 + ahead);
        while d > date::days_in(y, m) as i64 {
            d -= date::days_in(y, m) as i64;
            (y, m) = date::shift(y, m, 1);
        }
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        return format!("{}{} {}{}", &text[..at], d, date::month(m), &text[at + w.len()..]);
    }
    text.into()
}

/// Satirin altindaki kucuk yazi: "18:00" ya da "28 Aralık 09:00".
pub fn label(w: When) -> String {
    let t = format!("{:02}:{:02}", w.minute / 60, w.minute % 60);
    match w.date {
        Some((d, m)) => format!("{d} {} {t}", date::month(m)),
        None => t,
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
        for s in ["", "süt al", "1.25 kg kıyma", "1.50 lira", "24:00 x", "12:60 x", "3:2 maç", "16:9 ekran", "1.250.000 lira", "10:15:30", "sürüm 2.10 yükle", "v1.20", "2.5 saat", "192.168.1.10"] {
            assert_eq!(m(s), None, "{s}");
        }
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
}
