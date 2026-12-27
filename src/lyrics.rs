//! Sarki sozleri: servise sorulacak ad, gelen cevabin okunmasi ve o anki satir.
//! Baglanti `win/net.rs` icinde. Servise giden bilgi sarkinin adi, sanatcisi ve suresidir.

use crate::json::Json;
use crate::ui::launcher::fold;
use crate::weather::encode;

pub const HOST: &str = "lrclib.net";
/// Satir bu kadar erken gelir; goz okuyana kadar soylenmis olmasin.
pub const LEAD: f64 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: f64,
    /// Bos = calgi arasi
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub dur: f64,
}

/// Parantez icinde bunlardan biri varsa sarkinin adindan degildir.
const NOISE: [&str; 20] = [
    "video", "audio", "klip", "clip", "hd", "4k", "hq", "sozleri", "feat", "ft", "mv", "prod", "explicit", "resmi", "version", "edit", "mix", "live", "canli",
    "akustik",
];
const NOISE_START: [&str; 5] = ["official", "lyric", "remaster", "visuali", "performan"];

fn noise(w: &str) -> bool {
    let w = w.trim_matches(|c: char| !c.is_alphanumeric());
    NOISE.contains(&w) || NOISE_START.iter().any(|n| w.starts_with(n))
}

fn noisy(s: &str) -> bool {
    fold(s).split_whitespace().any(noise)
}

fn trim(s: &str) -> String {
    let mut out = String::new();
    let mut hold: Option<(char, String)> = None;
    for c in s.chars() {
        match (&mut hold, c) {
            (None, '(' | '[' | '【') => hold = Some((c, String::new())),
            (Some((o, t)), ')' | ']' | '】') => {
                if !noisy(t) {
                    out.push(*o);
                    out += t;
                    out.push(c);
                }
                hold = None;
            }
            (Some((_, t)), c) => t.push(c),
            (None, c) => out.push(c),
        }
    }
    if let Some((o, t)) = hold {
        out.push(o);
        out += &t;
    }
    let out = out.split(" | ").next().unwrap_or("");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Tarayicida calan videonun basligi "Sanatci - Sarki (Official Video)" olur; sade haline getirir.
pub fn clean(title: &str, artist: &str, dur: f64) -> Song {
    let mut t = trim(title);
    let mut a = artist.trim().to_string();
    let channel = a.ends_with(" - Topic") || a.to_lowercase().ends_with("vevo") || a.is_empty();
    a = a.trim_end_matches(" - Topic").trim_end_matches("VEVO").trim_end_matches("Vevo").trim().to_string();
    if let Some((l, r)) = t.clone().split_once(" - ").or(t.clone().split_once(" – ")) {
        let plain = |s: &str| fold(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        let (fl, fa) = (plain(l), plain(&a));
        let same = !fa.is_empty() && !fl.is_empty() && (fl.contains(&fa) || fa.contains(&fl));
        let extra = fold(r).split_whitespace().all(|w| noise(w) || w.parse::<u16>().is_ok());
        if same || (channel && !extra) {
            (a, t) = (l.trim().into(), r.trim().into());
        } else if noisy(r) {
            // "Sarki - Remastered 2011"
            t = l.trim().into();
        }
    }
    // Birden cok sanatcida ilki yeter.
    for k in [", ", " & ", " feat", " ft.", " x ", ";"] {
        if let Some((l, _)) = a.split_once(k) {
            a = l.trim().into();
        }
    }
    Song { title: t, artist: a, dur }
}

pub fn exact_path(s: &Song) -> Option<String> {
    (!s.artist.is_empty() && s.dur > 1.0)
        .then(|| format!("/api/get?track_name={}&artist_name={}&duration={:.0}", encode(&s.title), encode(&s.artist), s.dur))
}

pub fn search_path(s: &Song) -> String {
    format!("/api/search?q={}", encode(format!("{} {}", s.title, s.artist).trim()))
}

fn synced(j: &Json) -> Option<Vec<Line>> {
    Some(lrc(j.get("syncedLyrics").text()?)).filter(|v| !v.is_empty())
}

pub fn read_exact(src: &str) -> Option<Vec<Line>> {
    synced(&Json::parse(src)?)
}

/// Aramadan gelenlerin icinde adi ve suresi tutan. Suresi baska olan kayittaki sozler kayar.
pub fn read_search(src: &str, s: &Song) -> Option<Vec<Line>> {
    let j = Json::parse(src)?;
    let want = fold(&s.title);
    let mut best: Option<(f64, Vec<Line>)> = None;
    for r in j.list() {
        let name = fold(r.get("trackName").text().unwrap_or(""));
        if name.is_empty() || !(name.contains(&want) || want.contains(&name)) {
            continue;
        }
        let gap = if s.dur > 1.0 { (r.get("duration").num().unwrap_or(0.0) - s.dur).abs() } else { 0.0 };
        if gap > 3.5 || best.as_ref().is_some_and(|b| b.0 <= gap) {
            continue;
        }
        if let Some(l) = synced(r) {
            best = Some((gap, l));
        }
    }
    best.map(|b| b.1)
}

fn stamp(t: &str) -> Option<f64> {
    let (m, s) = t.split_once(':')?;
    let (m, s): (f64, f64) = (m.trim().parse().ok()?, s.trim().replace(':', ".").parse().ok()?);
    (m >= 0.0 && s >= 0.0 && m < 1000.0 && s < 60.0).then_some(m * 60.0 + s)
}

/// "[01:02.50] soz" satirlari. Bir satirda birden cok zaman olabilir (nakarat).
pub fn lrc(src: &str) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut shift = 0.0;
    for l in src.lines() {
        let mut rest = l.trim();
        let mut at = Vec::new();
        while let Some((tag, r)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            match stamp(tag) {
                Some(t) => at.push(t),
                None => {
                    if let Some(o) = tag.strip_prefix("offset:") {
                        shift = o.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
                    }
                }
            }
            rest = r.trim_start();
        }
        // Sozcuk sozcuk zaman: <00:12.30> isaretleri atilir.
        let mut text = String::new();
        let mut skip = false;
        for c in rest.chars() {
            match c {
                '<' => skip = true,
                '>' if skip => skip = false,
                c if !skip => text.push(c),
                _ => {}
            }
        }
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = if text.chars().all(|c| !c.is_alphanumeric()) { String::new() } else { text };
        out.extend(at.into_iter().map(|at| Line { at, text: text.clone() }));
    }
    for l in &mut out {
        l.at = (l.at - shift).max(0.0);
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out.truncate(2000);
    if out.iter().all(|l| l.text.is_empty()) {
        out.clear();
    }
    out
}

/// Su an soylenen satir; ilk satirdan once None.
pub fn at(lines: &[Line], pos: f64) -> Option<usize> {
    lines.partition_point(|l| l.at <= pos + LEAD).checked_sub(1)
}

/// Bundan kisa calgi arasinda son soylenen satir ekranda kalir.
const BREATH: f64 = 6.0;

/// Ekranda durmasi gereken yazi. Bos = uzun calgi arasi.
pub fn text(lines: &[Line], n: usize) -> &str {
    let Some(l) = lines.get(n) else { return "" };
    if !l.text.is_empty() || n == 0 {
        return &l.text;
    }
    let gap = lines.get(n + 1).map_or(f64::MAX, |x| x.at - l.at);
    if gap < BREATH { &lines[n - 1].text } else { "" }
}

/// Bir sonraki satira kac saniye var?
pub fn next_in(lines: &[Line], pos: f64) -> Option<f64> {
    let n = lines.partition_point(|l| l.at <= pos + LEAD);
    lines.get(n).map(|l| l.at - LEAD - pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(t: &str, a: &str) -> (String, String) {
        let s = clean(t, a, 0.0);
        (s.title, s.artist)
    }
    fn p(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn video_basligi_sadelesir() {
        assert_eq!(c("Kuzu Kuzu", "Tarkan"), p("Kuzu Kuzu", "Tarkan"));
        assert_eq!(c("Tarkan - Kuzu Kuzu (Official Video)", "TarkanVEVO"), p("Kuzu Kuzu", "Tarkan"));
        assert_eq!(c("Kuzu Kuzu", "Tarkan - Topic"), p("Kuzu Kuzu", "Tarkan"));
        assert_eq!(c("Örnek Grup - Gece [Resmi Klip] | 4K", "Örnek Grup"), p("Gece", "Örnek Grup"));
        assert_eq!(c("Song - Remastered 2011", "Band"), p("Song", "Band"));
        assert_eq!(c("Grup - Live Ever", "GrupVEVO"), p("Live Ever", "Grup"));
        assert_eq!(c("Song (feat. X)", "A, B"), p("Song", "A"));
        // Ad gercekten parantezliyse kalir.
        assert_eq!(c("Seni (Hala)", "X"), p("Seni (Hala)", "X"));
        assert_eq!(c("Yarım (kaldı", ""), p("Yarım (kaldı", ""));
    }

    #[test]
    fn sorgular() {
        let s = Song { title: "Çöl & Gece".into(), artist: "A B".into(), dur: 201.4 };
        assert_eq!(exact_path(&s).unwrap(), "/api/get?track_name=%C3%87%C3%B6l%20%26%20Gece&artist_name=A%20B&duration=201");
        assert_eq!(search_path(&s), "/api/search?q=%C3%87%C3%B6l%20%26%20Gece%20A%20B");
        assert_eq!(exact_path(&Song { dur: 0.0, ..s }), None);
    }

    #[test]
    fn sozler_okunur() {
        let l = lrc("[ar:X]\n[offset:0]\n[00:12.50] Bir\n[00:20.00][01:00.00] <00:20.10>Nak<00:20.50>arat\n[00:30.00] ♪\nbozuk\n[99:99.0] x");
        let v: Vec<(f64, &str)> = l.iter().map(|l| (l.at, l.text.as_str())).collect();
        assert_eq!(v, [(12.5, "Bir"), (20.0, "Nakarat"), (30.0, ""), (60.0, "Nakarat")]);
        assert_eq!(at(&l, 0.0), None);
        assert_eq!(at(&l, 12.3), Some(0));
        assert_eq!(at(&l, 25.0), Some(1));
        assert_eq!(at(&l, 999.0), Some(3));
        assert_eq!((text(&l, 0), text(&l, 2), text(&l, 9)), ("Bir", "", ""));
        let k = lrc("[00:10.00] Bir\n[00:12.00]\n[00:15.00] iki");
        assert_eq!(text(&k, 1), "Bir", "kisa arada satir kalir");
        assert!((next_in(&l, 10.0).unwrap() - 2.25).abs() < 1e-9);
        assert_eq!(next_in(&l, 100.0), None);
        assert!(lrc("[00:01.00]\n[00:02.00] ♪").is_empty(), "yalniz calgi");
        assert_eq!(lrc("[offset:500]\n[00:01.00] a")[0].at, 0.5);
    }

    #[test]
    fn dogru_kayit_secilir() {
        let r = |n: &str, d: f64, s: &str| format!(r#"{{"trackName":"{n}","duration":{d},"syncedLyrics":{s}}}"#);
        let j = format!("[{},{},{},{}]", r("Gece", 300.0, r#""[00:01.00] uzak""#), r("Başka", 200.0, r#""[00:01.00] baska""#), r("Gece", 200.0, "null"), r("Gece (Live)", 202.0, r#""[00:01.00] dogru""#));
        let s = Song { title: "Gece".into(), artist: "A".into(), dur: 200.0 };
        assert_eq!(read_search(&j, &s).unwrap()[0].text, "dogru");
        assert_eq!(read_search("[]", &s), None);
        assert_eq!(read_search("bozuk", &s), None);
        assert_eq!(read_exact(r#"{"syncedLyrics":null,"plainLyrics":"x"}"#), None);
        assert_eq!(read_exact(r#"{"syncedLyrics":"[00:01.00] a"}"#).unwrap().len(), 1);
    }
}
