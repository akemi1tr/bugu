//! Takvim hesabi. Saf matematik; Windows'a ve ekrana bagli degil.

pub const MONTHS: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık",
];
/// Pazartesiden baslar.
pub const DAYS: [&str; 7] = ["Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi", "Pazar"];
pub const SHORT: [&str; 7] = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];

pub const MONTHS_AZ: [&str; 12] = [
    "Yanvar", "Fevral", "Mart", "Aprel", "May", "İyun", "İyul", "Avqust", "Sentyabr", "Oktyabr", "Noyabr", "Dekabr",
];
pub const DAYS_AZ: [&str; 7] = ["Bazar ertəsi", "Çərşənbə axşamı", "Çərşənbə", "Cümə axşamı", "Cümə", "Şənbə", "Bazar"];
const SHORT_AZ: [&str; 7] = ["B.e", "Ç.a", "Çər", "C.a", "Cüm", "Şən", "Baz"];

pub fn month(m: u8) -> &'static str {
    (if crate::lang::az() { MONTHS_AZ } else { MONTHS })[(m.clamp(1, 12) - 1) as usize]
}
/// 0 = Pazartesi
pub fn day(n: usize) -> &'static str {
    (if crate::lang::az() { DAYS_AZ } else { DAYS })[n % 7]
}
pub fn short(n: usize) -> &'static str {
    (if crate::lang::az() { SHORT_AZ } else { SHORT })[n % 7]
}

pub fn days_in(y: i32, m: u8) -> u8 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 0 = Pazartesi, 6 = Pazar.
pub fn weekday(y: i32, m: u8, d: u8) -> u8 {
    // Mart'tan baslayan yil: artik gun hep en sona duser.
    let (m, y) = (m as i32, if m <= 2 { y - 1 } else { y });
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i32 - 1;
    let days = 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + doy;
    (days + 2).rem_euclid(7) as u8
}

pub fn shift(y: i32, m: u8, by: i32) -> (i32, u8) {
    let n = y * 12 + m as i32 - 1 + by;
    (n.div_euclid(12), (n.rem_euclid(12) + 1) as u8)
}

/// Alti haftalik tablo: (gun, ay farki). Ay farki -1 onceki, 1 sonraki ay.
pub fn grid(y: i32, m: u8) -> [(u8, i8); 42] {
    let lead = weekday(y, m, 1) as i32;
    let (py, pm) = shift(y, m, -1);
    let (prev, len) = (days_in(py, pm) as i32, days_in(y, m) as i32);
    std::array::from_fn(|i| {
        let d = i as i32 - lead + 1;
        match d {
            d if d < 1 => ((prev + d) as u8, -1),
            d if d > len => ((d - len) as u8, 1),
            d => (d as u8, 0),
        }
    })
}

/// Dini bayramlarin ilk gunu: (yil, Ramazan, Kurban). Diyanet yeni yilin takvimini acikladikca eklenir.
const FEASTS: [(i32, (u8, u8), (u8, u8)); 2] = [(2026, (3, 20), (5, 27)), (2027, (3, 9), (5, 16))];

/// Ramazan ayi ve bayrami mi?
pub fn ramadan(y: i32, m: u8, d: u8) -> bool {
    let Some((_, (fm, fd), _)) = FEASTS.iter().find(|f| f.0 == y) else { return false };
    let day = |m: u8, d: u8| (1..m).map(|m| days_in(y, m) as i32).sum::<i32>() + d as i32;
    (-29..=2).contains(&(day(m, d) - day(*fm, *fd)))
}

/// Resmi tatiller; dile gore Turkiye'nin ya da Azerbaycan'in.
pub fn holiday(y: i32, m: u8, d: u8) -> Option<&'static str> {
    let az = crate::lang::az();
    if let Some((_, r, k)) = FEASTS.iter().find(|f| f.0 == y) {
        let from = |(fm, fd): (u8, u8)| {
            let days = |m: u8, d: u8| (1..m).map(|m| days_in(y, m) as i32).sum::<i32>() + d as i32;
            days(m, d) - days(fm, fd)
        };
        match (from(*r), from(*k)) {
            (0..=2, _) => return Some(if az { "Ramazan bayramı" } else { "Ramazan Bayramı" }),
            (_, 0..=3) => return Some(if az { "Qurban bayramı" } else { "Kurban Bayramı" }),
            _ => {}
        }
    }
    if az {
        return Some(match (m, d) {
            (1, 1 | 2) => "Yeni il",
            (1, 20) => "Ümumxalq hüzn günü",
            (3, 8) => "Qadınlar günü",
            (3, 20..=24) => "Novruz bayramı",
            (5, 9) => "Faşizm üzərində qələbə günü",
            (5, 28) => "Müstəqillik günü",
            (6, 15) => "Milli Qurtuluş günü",
            (6, 26) => "Silahlı Qüvvələr günü",
            (11, 8) => "Zəfər günü",
            (11, 9) => "Dövlət Bayrağı günü",
            (12, 31) => "Həmrəylik günü",
            _ => return None,
        });
    }
    Some(match (m, d) {
        (1, 1) => "Yılbaşı",
        (4, 23) => "Ulusal Egemenlik ve Çocuk Bayramı",
        (5, 1) => "Emek ve Dayanışma Günü",
        (5, 19) => "Gençlik ve Spor Bayramı",
        (7, 15) => "Demokrasi ve Millî Birlik Günü",
        (8, 30) => "Zafer Bayramı",
        (10, 29) => "Cumhuriyet Bayramı",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haftanin_gunleri_dogru() {
        assert_eq!(weekday(2026, 12, 27), 6);
        assert_eq!(weekday(2000, 2, 29), 1);
        assert_eq!(weekday(1923, 10, 29), 0);
        assert_eq!(weekday(2027, 1, 1), 4);
        assert_eq!(weekday(1900, 3, 1), 3);
        // 1900-2100 arasinda her gun bir oncekinden bir sonraki haftanin gunune gecmeli.
        let mut last = weekday(1899, 12, 31);
        for y in 1900..=2100 {
            for m in 1..=12 {
                for d in 1..=days_in(y, m) {
                    let w = weekday(y, m, d);
                    assert_eq!(w, (last + 1) % 7, "{y}-{m}-{d}");
                    last = w;
                }
            }
        }
    }

    #[test]
    fn bayramlar() {
        let v: Vec<_> = (1..=31).filter(|d| holiday(2027, 5, *d) == Some("Kurban Bayramı")).collect();
        assert_eq!(v, [16, 17, 18, 19]);
        assert_eq!((holiday(2027, 3, 8), holiday(2027, 3, 11), holiday(2031, 1, 1)), (None, Some("Ramazan Bayramı"), Some("Yılbaşı")));
    }

    #[test]
    fn ay_tablosu() {
        assert_eq!(days_in(2024, 2), 29);
        assert_eq!(days_in(2100, 2), 28);
        assert_eq!(shift(2026, 12, 1), (2027, 1));
        assert_eq!(shift(2026, 1, -1), (2025, 12));
        assert_eq!(shift(2026, 5, -17), (2024, 12));
        let g = grid(2026, 12); // 1 Aralik 2026 Sali
        assert_eq!((g[0], g[1], g[31], g[32]), ((30, -1), (1, 0), (31, 0), (1, 1)));
        // Pazartesi baslayan 28 gunluk subat da bozulmamali.
        assert_eq!(grid(2027, 2)[0], (1, 0));
        for y in 2020..2040 {
            for m in 1..=12 {
                assert_eq!(grid(y, m).iter().filter(|c| c.1 == 0).count(), days_in(y, m) as usize);
            }
        }
    }
}
