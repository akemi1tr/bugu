//! Hava durumu verisi (Open-Meteo.com, CC BY 4.0). Yalnizca istek yolu ve cevabin okunmasi;
//! baglanti kismi `win/sky.rs` icinde. Servise giden tek bilgi secilen sehrin adi ve konumudur.

use crate::date;
use crate::gfx::Rgba;
use crate::icons::Icon;
use crate::json::Json;

/// Ayarlarda duran sehir. Elle yalnizca ad yazildiysa konum ilk baglantida bulunur.
#[derive(Clone, Debug, PartialEq)]
pub struct City {
    pub name: String,
    pub at: Option<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub city: City,
    /// "Ankara, Türkiye" gibi ayirt edici bilgi
    pub area: String,
}

/// Bir saatin tahmini
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hour {
    pub hour: u8,
    pub temp: f32,
    pub code: u8,
    pub rain: Option<u8>,
    pub wind: f32,
    pub day: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    /// 0 = Pazartesi
    pub weekday: u8,
    pub code: u8,
    pub hi: f32,
    pub lo: f32,
    /// Yagis olasiligi, yuzde
    pub rain: Option<u8>,
    /// Gunesin dogusu ve batisi, gece yarisindan beri dakika
    pub sun: Option<(u16, u16)>,
    pub uv: Option<f32>,
    /// Toplam yagis, mm
    pub sum: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Weather {
    pub temp: f32,
    pub feels: f32,
    pub humidity: u8,
    pub wind: f32,
    pub code: u8,
    pub day: bool,
    /// Sehirde saat kac? Gece yarisindan beri dakika
    pub minute: u16,
    pub gust: Option<f32>,
    /// Ruzgarin estigi yon, derece
    pub dir: Option<u16>,
    /// hPa
    pub press: Option<f32>,
    /// Gorus, metre
    pub view: Option<f32>,
    pub dew: Option<f32>,
    /// Icinde bulunulan saatten baslar
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
}

pub fn wind_name(d: u16) -> &'static str {
    ["Kuzey", "Kuzeydoğu", "Doğu", "Güneydoğu", "Güney", "Güneybatı", "Batı", "Kuzeybatı"][((d as usize + 22) / 45) % 8]
}

pub fn uv_name(v: f32) -> &'static str {
    match v.round() as i32 {
        ..=2 => "Düşük",
        3..=5 => "Orta",
        6 | 7 => "Yüksek",
        8..=10 => "Çok yüksek",
        _ => "Aşırı",
    }
}

/// Gunun dakikasi, saat olarak
pub fn clock(m: u16, h24: bool) -> String {
    let (h, m) = (m / 60 % 24, m % 60);
    if h24 { format!("{h:02}:{m:02}") } else { format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "ÖÖ" } else { "ÖS" }) }
}

/// "2026-12-29T08:06" -> 486
fn minute(s: &str) -> Option<u16> {
    let (h, m) = s.split_once('T')?.1.split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.get(..2)?.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn round2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

/// -0.4 icin "-0°" yazmasin.
pub fn degrees(v: f32) -> String {
    format!("{}°", v.round() as i32)
}

pub fn describe(code: u8) -> &'static str {
    match code {
        0 => "Açık",
        1 => "Az bulutlu",
        2 => "Parçalı bulutlu",
        3 => "Bulutlu",
        45 | 48 => "Sisli",
        51 | 53 | 55 => "Çiseliyor",
        56 | 57 => "Buzlu çisenti",
        61 => "Hafif yağmur",
        63 => "Yağmurlu",
        65 => "Kuvvetli yağmur",
        66 | 67 => "Donan yağmur",
        71 => "Hafif kar",
        73 => "Kar yağışlı",
        75 => "Yoğun kar",
        77 => "Kar taneleri",
        80 => "Hafif sağanak",
        81 => "Sağanak",
        82 => "Kuvvetli sağanak",
        85 | 86 => "Kar sağanağı",
        95 => "Gök gürültülü",
        96 | 99 => "Dolu ve fırtına",
        _ => "Bilinmiyor",
    }
}

pub fn look(code: u8, day: bool) -> (Icon, Rgba) {
    const SUN: Rgba = Rgba(255, 206, 92, 1.0);
    const MOON: Rgba = Rgba(206, 208, 255, 1.0);
    match code {
        0 if day => (Icon::Sun, SUN),
        0 => (Icon::MoonStars, MOON),
        1 | 2 if day => (Icon::CloudSun, Rgba(255, 224, 150, 1.0)),
        1 | 2 => (Icon::CloudMoon, MOON),
        45 | 48 => (Icon::CloudFog, Rgba(200, 206, 216, 1.0)),
        51..=67 | 80..=82 => (Icon::CloudRain, Rgba(128, 190, 255, 1.0)),
        71..=77 | 85 | 86 => (Icon::CloudSnow, Rgba(214, 238, 255, 1.0)),
        95..=99 => (Icon::CloudBolt, Rgba(255, 214, 110, 1.0)),
        _ => (Icon::Cloud, Rgba(220, 226, 236, 1.0)),
    }
}

// ---- istekler ----

pub const SEARCH_HOST: &str = "geocoding-api.open-meteo.com";
pub const FORECAST_HOST: &str = "api.open-meteo.com";

pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn search_path(name: &str) -> String {
    format!("/v1/search?name={}&count=5&language=tr&format=json", encode(name.trim()))
}

pub fn forecast_path(at: (f32, f32)) -> String {
    format!(
        "/v1/forecast?latitude={:.2}&longitude={:.2}\
         &current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m,\
         wind_direction_10m,wind_gusts_10m,pressure_msl,visibility,dew_point_2m\
         &hourly=temperature_2m,weather_code,precipitation_probability,is_day,wind_speed_10m\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,\
         sunrise,sunset,uv_index_max,precipitation_sum\
         &timezone=auto&forecast_days=10&forecast_hours=25",
        at.0, at.1
    )
}

// ---- cevaplar ----

pub fn places(src: &str) -> Option<Vec<Place>> {
    let j = Json::parse(src)?;
    // Sonuc yoksa servis `results` alanini hic gondermez.
    let list = j.get("results").list().iter().filter_map(|r| {
        let (lat, lon) = (r.get("latitude").num()?, r.get("longitude").num()?);
        let name = r.get("name").text()?.replace('|', " ");
        let mut area: Vec<&str> = Vec::new();
        for k in ["admin2", "admin1", "country"] {
            if let Some(a) = r.get(k).text().filter(|a| !a.is_empty() && *a != name && !area.contains(a)) {
                area.push(a);
            }
        }
        Some(Place { area: area.join(", "), city: City { name, at: Some((round2(lat as f32), round2(lon as f32))) } })
    });
    Some(list.collect())
}

pub fn forecast(src: &str) -> Option<Weather> {
    let j = Json::parse(src)?;
    let (c, d) = (j.get("current"), j.get("daily"));
    let days = d.get("time").list().iter().enumerate().filter_map(|(n, t)| {
        let at = |k: &str| d.get(k).list().get(n).and_then(Json::num);
        let when = |k: &str| d.get(k).list().get(n).and_then(Json::text).and_then(minute);
        let mut p = t.text()?.split('-');
        let (y, m, day) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?);
        Some(Day {
            weekday: (1..=12).contains(&m).then(|| date::weekday(y, m, day))?,
            code: at("weather_code")? as u8,
            hi: at("temperature_2m_max")? as f32,
            lo: at("temperature_2m_min")? as f32,
            rain: at("precipitation_probability_max").map(|v| v as u8),
            sun: when("sunrise").zip(when("sunset")),
            uv: at("uv_index_max").map(|v| v as f32),
            sum: at("precipitation_sum").map(|v| v as f32),
        })
    });
    let h = j.get("hourly");
    let hours = h.get("time").list().iter().enumerate().filter_map(|(n, t)| {
        let at = |k: &str| h.get(k).list().get(n).and_then(Json::num);
        Some(Hour {
            hour: (minute(t.text()?)? / 60) as u8,
            temp: at("temperature_2m")? as f32,
            code: at("weather_code")? as u8,
            rain: at("precipitation_probability").map(|v| v as u8),
            wind: at("wind_speed_10m").unwrap_or(0.0) as f32,
            day: at("is_day") != Some(0.0),
        })
    });
    let now = |k: &str| c.get(k).num().map(|v| v as f32);
    Some(Weather {
        temp: c.get("temperature_2m").num()? as f32,
        feels: c.get("apparent_temperature").num().or(c.get("temperature_2m").num())? as f32,
        humidity: c.get("relative_humidity_2m").num().unwrap_or(0.0) as u8,
        wind: c.get("wind_speed_10m").num().unwrap_or(0.0) as f32,
        code: c.get("weather_code").num()? as u8,
        day: c.get("is_day").num() != Some(0.0),
        minute: c.get("time").text().and_then(minute).unwrap_or(0),
        gust: now("wind_gusts_10m"),
        dir: now("wind_direction_10m").map(|v| v as u16 % 360),
        press: now("pressure_msl"),
        view: now("visibility"),
        dew: now("dew_point_2m"),
        hours: hours.collect(),
        days: days.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"latitude":39.9375,"longitude":32.875,"timezone":"Europe/Istanbul",
      "current_units":{"time":"iso8601","temperature_2m":"°C"},
      "current":{"time":"2026-12-27T13:00","interval":900,"temperature_2m":-0.4,"apparent_temperature":-4.1,
        "relative_humidity_2m":81,"is_day":1,"weather_code":73,"wind_speed_10m":11.6},
      "daily":{"time":["2026-12-27","2026-12-28"],"weather_code":[73,3],
        "temperature_2m_max":[1.2,3.8],"temperature_2m_min":[-4.9,-2.1],"precipitation_probability_max":[88,null]}}"#;

    #[test]
    fn tahmin_okunur() {
        let w = forecast(SAMPLE).unwrap();
        assert_eq!(degrees(w.temp), "0°");
        assert_eq!((w.humidity, w.code, w.day), (81, 73, true));
        assert_eq!(w.days.len(), 2);
        assert_eq!((w.days[0].weekday, w.days[0].rain, w.days[1].rain), (6, Some(88), None));
        assert_eq!(describe(w.code), "Kar yağışlı");
    }

    #[test]
    fn saatler_ve_gunes_okunur() {
        let s = r#"{"current":{"time":"2026-12-29T19:45","temperature_2m":11.1,"weather_code":3,"wind_direction_10m":238,"visibility":24500.0},
          "hourly":{"time":["2026-12-29T19:00","2026-12-29T20:00","bozuk"],"temperature_2m":[11.2,11.1,5],"weather_code":[3,51,0],"precipitation_probability":[0,null,1],"is_day":[0,0,1]},
          "daily":{"time":["2026-12-29"],"weather_code":[51],"temperature_2m_max":[11.8],"temperature_2m_min":[6.9],"sunrise":["2026-12-29T08:06"],"sunset":["2026-12-29T15:59"],"uv_index_max":[0.6]}}"#;
        let w = forecast(s).unwrap();
        assert_eq!((w.minute, w.dir, w.view, w.gust), (19 * 60 + 45, Some(238), Some(24500.0), None));
        assert_eq!((w.hours.len(), w.hours[1].hour, w.hours[1].rain, w.hours[1].day), (2, 20, None, false));
        assert_eq!((w.days[0].sun, w.days[0].uv, w.days[0].sum), (Some((486, 959)), Some(0.6), None));
        assert_eq!((wind_name(238), wind_name(350), uv_name(0.6)), ("Güneybatı", "Kuzey", "Düşük"));
        assert_eq!((clock(486, true), clock(959, false), clock(0, false)), ("08:06".into(), "3:59 ÖS".into(), "12:00 ÖÖ".into()));
        assert!(forecast(SAMPLE).unwrap().hours.is_empty(), "saatler gelmese de hava gorunur");
    }

    #[test]
    fn bozuk_cevap_programi_durdurmaz() {
        // Cevap herhangi bir yerinden kesilse bile yalnizca "okunamadi" donmeli.
        for n in (0..SAMPLE.len()).filter(|n| SAMPLE.is_char_boundary(*n)) {
            assert_eq!(forecast(&SAMPLE[..n]), None);
            assert_eq!(places(&SAMPLE[..n]), None);
        }
        for s in ["", "[]", "{}", "null", "<html>", r#"{"current":{}}"#, r#"{"current":5,"daily":[1]}"#, r#""\u12""#, r#"{"a":"\ud83d\u0001"}"#] {
            assert_eq!(forecast(s), None, "{s}");
        }
        assert!(Json::parse(&"[".repeat(5000)).is_none());
    }

    #[test]
    fn sehir_sonuclari_okunur() {
        let s = r#"{"results":[{"name":"Ankara","latitude":39.91987,"longitude":32.85427,"admin1":"Ankara","country":"T\u00fcrkiye"},
            {"name":"Merkez","latitude":1,"longitude":-2.5,"admin1":"Van","admin2":"Merkez","country":"Türkiye"},{"name":"eksik"}],"generationtime_ms":0.5}"#;
        let p = places(s).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[0], Place { city: City { name: "Ankara".into(), at: Some((39.92, 32.85)) }, area: "Türkiye".into() });
        assert_eq!(p[1].area, "Van, Türkiye");
        assert_eq!(places(r#"{"generationtime_ms":0.3}"#), Some(vec![]));
    }

    #[test]
    fn istek_yolu_guvenli() {
        assert_eq!(search_path(" İzmir & Çeşme"), "/v1/search?name=%C4%B0zmir%20%26%20%C3%87e%C5%9Fme&count=5&language=tr&format=json");
        assert!(forecast_path((39.92, -0.1)).starts_with("/v1/forecast?latitude=39.92&longitude=-0.10&current="));
        assert!(!forecast_path((1.0, 2.0)).contains(' '));
    }
}
