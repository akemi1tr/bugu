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
    /// Kelimelerin zamani; servis bilmiyorsa bos
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// Kelimenin `text` icinde bittigi yer (bayt)
    pub end: usize,
    pub from: f64,
    pub to: f64,
}

/// Kelime ekrana bu kadar erken gelir.
pub const EARLY: f64 = 0.08;
/// Kelime bittikten sonra rengi ve isigi bu surede soner.
const COOL: f64 = 0.9;
/// Geri vokal, satir degisse de gelisinden sonra en az bu kadar durur.
pub const ECHO: f64 = 1.5;

/// Su an ekranda bir kelime hareket ediyor mu? Ediyorsa sahne her karede yeniden cizilir.
pub fn lively(lines: &[Line], pos: f64) -> bool {
    let Some(n) = at(lines, pos) else { return false };
    let l = &lines[n];
    if n > 0 && lines[n - 1].words.last().is_some_and(|w| pos < w.from + ECHO + 0.1) {
        return true;
    }
    if l.words.is_empty() {
        // Kelimeler satir basinda art arda gelir.
        return !l.text.is_empty() && pos < l.at + l.text.split(' ').count() as f64 * 0.07 + 0.9;
    }
    l.words.iter().any(|w| pos > w.from - EARLY - 0.03 && pos < w.to.max(w.from + 0.6) + COOL)
}

/// Bir sonraki kelimenin ya da satirin gelmesine kac saniye var?
pub fn wake_in(lines: &[Line], pos: f64) -> Option<f64> {
    let word = at(lines, pos).and_then(|n| lines[n].words.iter().map(|w| w.from - EARLY - pos).find(|t| *t > 0.0));
    match (word, next_in(lines, pos)) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Sarkinin havasi; sozlerin nasil gelecegini belirler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Yavas, duygusal
    Calm,
    Pop,
    /// Rap gibi hizli ve sert
    Hard,
}

/// Saniyedeki satir, saniyedeki kelime ve satir icindeki soylenis hizi (biliniyorsa).
pub fn pulse(lines: &[Line]) -> Option<(f64, f64, Option<f64>)> {
    let full = || lines.iter().filter(|l| !l.text.is_empty());
    let (a, b) = (full().next()?, full().last()?);
    // Bas ve son bosluklar sarkinin hizini anlatmaz.
    let span = (b.at - a.at).max(1.0);
    let words = full().map(|l| l.text.split_whitespace().count()).sum::<usize>() as f64;
    let mut pace: Vec<f64> = full()
        .filter(|l| l.words.len() > 2)
        .map(|l| (l.words.len() - 1) as f64 / (l.words[l.words.len() - 1].from - l.words[0].from).max(0.2))
        .collect();
    pace.sort_by(f64::total_cmp);
    Some((full().count() as f64 / span, words / span, pace.get(pace.len() / 2).copied()))
}

/// Havayi sozlerin sikligindan ve soylenis hizindan tahmin eder; turu bize kimse soylemiyor.
pub fn mood(lines: &[Line]) -> Mood {
    pulse(lines).map_or(Mood::Pop, feel)
}

fn feel((dense, words, pace): (f64, f64, Option<f64>)) -> Mood {
    if words >= 3.1 || words >= 2.5 && dense >= 0.5 {
        Mood::Hard
    } else if dense < 0.19 && words < 1.5 && pace.is_none_or(|p| p < 2.5) {
        Mood::Calm
    } else {
        Mood::Pop
    }
}

/// Parantez icindekiler geri vokaldir: her parcanin geri vokal olup olmadigi.
pub fn backing<'a>(parts: impl Iterator<Item = &'a str>) -> Vec<bool> {
    let mut deep = 0i32;
    parts
        .map(|p| {
            let back = deep > 0 || p.trim_start().starts_with('(');
            deep = (deep + p.matches('(').count() as i32 - p.matches(')').count() as i32).max(0);
            back
        })
        .collect()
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

fn plain(s: &str) -> String {
    fold(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Sirayla sorulacak adlar. Videoyu yukleyen kanal sanatci olmayabilir: baslik iki yandan da okunur.
pub fn guesses(title: &str, artist: &str, dur: f64) -> Vec<Song> {
    let first = clean(title, artist, dur);
    let t = trim(title);
    let mut v = vec![first.clone()];
    let bare = |s: &str| {
        let mut w: Vec<&str> = s.split_whitespace().collect();
        while w.len() > 1 && w.last().is_some_and(|x| noise(&fold(x))) {
            w.pop();
        }
        w.join(" ")
    };
    if let Some((l, r)) = [" - ", " – ", " — "].iter().find_map(|k| t.split_once(k)) {
        v.push(Song { title: bare(r), artist: bare(l), dur });
        v.push(Song { title: bare(l), artist: bare(r), dur });
    }
    // Sanatci hic tutmuyorsa yalniz ad; suresi cok yakin olan kabul edilir.
    if dur > 1.0 {
        v.push(Song { title: bare(&first.title), artist: String::new(), dur });
    }
    // Baslik remix diyorsa, onu ikiye bolunce kalan yalin adla asil sarki aranmasin.
    let remix = other(&t);
    let mut seen = Vec::new();
    v.retain(|s| other(&s.title) == remix);
    v.retain(|s| {
        let k = (plain(&s.title), plain(&s.artist));
        !k.0.is_empty() && !seen.contains(&k) && { seen.push(k); true }
    });
    v
}

/// Sarki olamayacak kadar kisa video mu?
pub fn clip(dur: f64) -> bool {
    dur > 1.0 && dur < 45.0
}

pub fn exact_path(s: &Song) -> Option<String> {
    (!s.artist.is_empty() && s.dur > 1.0)
        .then(|| format!("/api/get?track_name={}&artist_name={}&duration={:.0}", encode(&s.title), encode(&s.artist), s.dur))
}

pub fn search_path(s: &Song) -> String {
    format!("/api/search?q={}", encode(format!("{} {}", s.title, s.artist).trim()))
}

/// Bunlardan biri gecen kaydin sozleri asil sarkininkinden baskadir ya da hic yoktur.
const OTHER: [&str; 8] = ["remix", "rmx", "mashup", "instrumental", "enstrumantal", "karaoke", "cover", "medley"];

fn other(name: &str) -> bool {
    fold(name).split(|c: char| !c.is_alphanumeric()).any(|w| OTHER.contains(&w))
}

fn synced(j: &Json) -> Option<Vec<Line>> {
    if let Some(v) = j.get("lyricsfile").text().map(timed).filter(|v| !v.is_empty()) {
        return Some(v);
    }
    Some(lrc(j.get("syncedLyrics").text()?)).filter(|v| !v.is_empty())
}

pub fn read_exact(src: &str) -> Option<Vec<Line>> {
    synced(&Json::parse(src)?)
}

/// Aramadan gelenlerin icinde adi ve suresi tutan. Suresi baska olan kayittaki sozler kayar.
pub fn read_search(src: &str, s: &Song) -> Option<Vec<Line>> {
    let j = Json::parse(src)?;
    let (want, by) = (plain(&s.title), plain(&s.artist));
    if want.is_empty() {
        return None;
    }
    let mut best: Option<(f64, Vec<Line>)> = None;
    for r in j.list() {
        let raw = r.get("trackName").text().unwrap_or("");
        // Suresi tutsa da remix asil sarkinin, asil sarki da remix'in yerine gecmez.
        if other(raw) != other(&s.title) {
            continue;
        }
        let name = plain(&trim(raw));
        let who = plain(r.get("artistName").text().unwrap_or(""));
        // Sanatci bilinmiyorsa ad birebir tutmali; yoksa her videoya bir sarki uyar.
        if name.is_empty() || !(name.contains(&want) || want.contains(&name)) || by.is_empty() && name != want {
            continue;
        }
        let gap = if s.dur > 1.0 { (r.get("duration").num().unwrap_or(0.0) - s.dur).abs() } else { 0.0 };
        // Sanatci tutuyorsa klibin basindaki sonundaki bosluk hos gorulur; tutmuyorsa sure cok yakin olmali.
        let same = !by.is_empty() && (who.contains(&by) || by.contains(&who));
        if gap > if same { 10.0 } else { 2.0 } || !same && s.dur <= 1.0 {
            continue;
        }
        // Adinda fazladan bir sey yazan kayit baska bir surum olabilir: suresi tam tutmali ve adi birebir
        // tutan varken secilmez.
        let more = name.len() > want.len();
        if more && gap > 2.0 {
            continue;
        }
        let far = gap + if same { 0.0 } else { 20.0 } + if name == want { 0.0 } else if more { 15.0 } else { 1.0 };
        if best.as_ref().is_some_and(|b| b.0 <= far - 0.5) {
            continue;
        }
        if let Some(l) = synced(r) {
            // Yakin sonuclarda kelime zamani olan yeglenir.
            let far = far - if l.iter().any(|l| !l.words.is_empty()) { 0.5 } else { 0.0 };
            if best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, l));
            }
        }
    }
    best.map(|b| b.1)
}

/// YAML'daki tek satirlik yazi: duz, 'tirnakli' ya da "kacisli".
fn scalar(s: &str) -> String {
    let s = s.trim();
    if let Some(q) = s.strip_prefix('\'').and_then(|q| q.strip_suffix('\'')) {
        return q.replace("''", "'");
    }
    if s.len() > 1 && s.starts_with('"') && s.ends_with('"') {
        return Json::parse(s).and_then(|j| j.text().map(str::to_string)).unwrap_or_default();
    }
    s.to_string()
}

/// Servisin kelime zamanli dosyasi. Yalnizca bildigimiz alanlari okur; kelime zamani yoksa bos doner.
fn timed(src: &str) -> Vec<Line> {
    // (yazi, baslangic, bitis)
    type Part = (String, Option<f64>, Option<f64>);
    let mut all: Vec<(Part, Vec<Part>)> = Vec::new();
    let mut on = false;
    for row in src.lines() {
        if !row.starts_with([' ', '-']) {
            on = row.trim_end() == "lines:";
            continue;
        }
        if !on {
            continue;
        }
        let word = row.starts_with("  - ") || row.starts_with("    ");
        let body = row.trim_start();
        let new = body.starts_with("- ");
        let Some((key, val)) = body.trim_start_matches("- ").split_once(':') else { continue };
        if new {
            match all.last_mut() {
                Some(l) if word => l.1.push(Part::default()),
                _ => all.push(Default::default()),
            }
        }
        let Some(l) = all.last_mut() else { continue };
        let Some(p) = (if word { l.1.last_mut() } else { Some(&mut l.0) }) else { continue };
        let ms = || val.trim().parse::<f64>().ok().filter(|v| (0.0..3.6e7).contains(v)).map(|v| v / 1000.0);
        match key {
            "text" => p.0 = scalar(val),
            "start_ms" => p.1 = ms(),
            "end_ms" => p.2 = ms(),
            _ => {}
        }
    }
    let mut out: Vec<Line> = Vec::new();
    let mut some = false;
    for ((text, from, to), parts) in all.into_iter().take(2000) {
        let Some(at) = from else { continue };
        let (mut line, mut words) = (String::new(), Vec::new());
        for (n, (t, a, b)) in parts.iter().enumerate() {
            line += if line.is_empty() { t.trim_start() } else { t };
            let a = a.unwrap_or(at);
            let b = b.or_else(|| parts.get(n + 1).and_then(|p| p.1)).or(to).unwrap_or(a + 0.4);
            words.push(Word { end: line.len(), from: a, to: b.max(a + 0.05) });
        }
        // Butun kelimeler ayni ana yazilmissa zamanlar bozuktur; satir zamani yeter.
        if words.len() > 2 && words[words.len() - 1].from - words[0].from < 0.03 * words.len() as f64 {
            some = true;
            words.clear();
        }
        if words.is_empty() {
            line = text;
        }
        line.truncate(line.trim_end().len());
        words.iter_mut().for_each(|w| w.end = w.end.min(line.len()));
        some |= !words.is_empty();
        if line.is_empty() {
            continue;
        }
        // Bastan sona geri vokal olan kisa satir, ustundeki soze eklenir; ana soz ekrandan kalkmaz.
        let echo = line.starts_with('(') && line.find(')') == Some(line.trim_end_matches(['.', ',', '!', '?']).len() - 1);
        if let (true, Some(l), Some(end)) = (echo && !words.is_empty(), out.last_mut(), words.last().map(|w| w.to)) {
            let near = l.words.last().is_some_and(|w| at - w.to < 1.5) && !l.text.contains('(');
            if near && end - at < 3.0 {
                l.text.push(' ');
                if let Some(w) = l.words.last_mut() {
                    w.end = l.text.len();
                }
                let from = l.text.len();
                l.text += &line;
                l.words.extend(words.into_iter().map(|w| Word { end: w.end + from, ..w }));
                continue;
            }
        }
        // Uzun calgi arasi bos satirdir.
        if let Some(end) = out.last().and_then(|l| l.words.last()).map(|w| w.to).filter(|e| at - e > BREATH) {
            out.push(Line { at: end + 0.6, text: String::new(), words: Vec::new() });
        }
        out.push(Line { at, text: line, words });
    }
    if !some {
        return Vec::new();
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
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
        out.extend(at.into_iter().map(|at| Line { at, text: text.clone(), words: Vec::new() }));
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

/// Bundan uzun sessizlik calgi arasi sayilir.
const BREATH: f64 = 6.0;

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
        assert!((next_in(&l, 10.0).unwrap() - 2.25).abs() < 1e-9);
        assert_eq!(next_in(&l, 100.0), None);
        assert!(lrc("[00:01.00]\n[00:02.00] ♪").is_empty(), "yalniz calgi");
        assert_eq!(lrc("[offset:500]\n[00:01.00] a")[0].at, 0.5);
    }

    #[test]
    fn kelime_zamani_okunur() {
        let src = "version: '1.0'\nlines:\n- text: Don't stop, go\n  start_ms: 1000\n  end_ms: 3000\n  words:\n  - text: 'Don''t '\n    start_ms: 1000\n  - text: \"stop, \"\n    start_ms: 1500\n  - text: go\n    start_ms: 2000\n- text: Çöl\n  start_ms: 20000\n  end_ms: 21000\n  words:\n  - text: Çöl\n    start_ms: 20000\nplain: |\n  - text: hayir\n";
        let v = timed(src);
        assert_eq!(v.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Don't stop, go", "", "Çöl"]);
        let w: Vec<_> = v[0].words.iter().map(|w| (&v[0].text[..w.end], w.from, w.to)).collect();
        assert_eq!(w, [("Don't ", 1.0, 1.5), ("Don't stop, ", 1.5, 2.0), ("Don't stop, go", 2.0, 3.0)]);
        assert_eq!(v[2].words[0].end, "Çöl".len());
        assert!(lively(&v, 2.0) && !lively(&v, 5.0) && !lively(&v, 0.1));
        assert!((wake_in(&v, 1.1).unwrap() - 0.32).abs() < 1e-9, "sonraki kelimeden once uyanir");
        assert!((wake_in(&v, 2.5).unwrap() - (3.6 - LEAD - 2.5)).abs() < 1e-9, "kelime kalmadiysa satiri bekler");
        assert!(timed("lines:\n- text: a\n  start_ms: 5\n").is_empty(), "kelime yoksa eski yol");
        assert!(timed("bozuk\n- x\n  : :").is_empty());
        let j = r#"{"syncedLyrics":"[00:01.00] a","lyricsfile":"lines:\n- text: b\n  start_ms: 5\n  words:\n  - text: b\n    start_ms: 5"}"#;
        assert_eq!(read_exact(j).unwrap()[0].text, "b");
    }

    #[test]
    fn geri_vokal_ayrilir() {
        assert_eq!(backing(["Gel ", "(hey, ", "hey) ", "git ", "(oh)"].into_iter()), [false, true, true, false, true]);
        let line = |t: &str, at: u32, words: &[(&str, u32)]| {
            let w: String = words.iter().map(|w| format!("  - text: '{}'\n    start_ms: {}\n", w.0, w.1)).collect();
            format!("- text: '{t}'\n  start_ms: {at}\n  end_ms: {}\n  words:\n{w}", words.last().unwrap().1 + 400)
        };
        let src = format!("lines:\n{}{}{}{}", line("Ana soz", 1000, &[("Ana ", 1000), ("soz", 1500)]), line("(hey, hey)", 2100, &[("(hey, ", 2100), ("hey)", 2400)]),
            line("Sonraki", 3000, &[("Sonraki", 3000)]), line("(uzun koro burada)", 9000, &[("(uzun ", 9000), ("koro ", 11000), ("burada)", 14000)]));
        let v = timed(&src);
        let t: Vec<_> = v.iter().map(|l| l.text.as_str()).filter(|t| !t.is_empty()).collect();
        assert_eq!(t, ["Ana soz (hey, hey)", "Sonraki", "(uzun koro burada)"], "kisa yanki ana soze eklenir, uzun koro ayri kalir");
        let mut a = 0;
        let cut: Vec<_> = v[0].words.iter().map(|w| { let s = &v[0].text[a..w.end]; a = w.end; s }).collect();
        assert_eq!(cut, ["Ana ", "soz ", "(hey, ", "hey)"]);
        // Hepsi ayni ana yazilmis kelimeler
        let bad = timed(&format!("lines:\n{}", line("a b c", 1000, &[("a ", 1000), ("b ", 1000), ("c", 1000)])));
        assert!(bad.len() == 1 && bad[0].words.is_empty() && bad[0].text == "a b c");
    }

    #[test]
    fn sarkinin_havasi() {
        // (satir araligi, satirdaki kelime, kelime araligi)
        let song = |gap: f64, n: usize, step: f64| -> Vec<Line> {
            (0..30).map(|i| {
                let at = i as f64 * gap;
                let mut text = String::new();
                let words = (0..n).map(|k| { text += "la "; Word { end: text.len(), from: at + k as f64 * step, to: at + (k + 1) as f64 * step } }).collect();
                Line { at, text, words }
            }).collect()
        };
        assert_eq!(mood(&song(6.5, 4, 0.7)), Mood::Calm);
        assert_eq!(mood(&song(4.0, 6, 0.4)), Mood::Pop);
        assert_eq!(mood(&song(2.5, 11, 0.18)), Mood::Hard);
        assert_eq!(mood(&[]), Mood::Pop);
        // Gercek sarkilarda olculenler
        for v in [(0.11, 0.66, Some(1.54)), (0.12, 0.72, Some(2.34)), (0.14, 0.67, Some(0.82)), (0.14, 0.67, Some(1.48)), (0.186, 1.09, Some(1.43)), (0.16, 1.37, None), (0.18, 1.37, Some(1.80))] {
            assert_eq!(feel(v), Mood::Calm, "{v:?}");
        }
        for v in [(0.21, 1.55, Some(2.49)), (0.24, 1.12, Some(1.77)), (0.33, 1.53, Some(2.0)), (0.33, 1.94, None), (0.39, 2.85, Some(5.1)), (0.41, 2.22, None), (0.35, 1.07, Some(1.99))] {
            assert_eq!(feel(v), Mood::Pop, "{v:?}");
        }
        for v in [(0.34, 4.37, Some(5.69)), (0.33, 3.72, Some(15.0)), (0.38, 3.22, None), (0.55, 2.64, None)] {
            assert_eq!(feel(v), Mood::Hard, "{v:?}");
        }
    }

    #[test]
    fn kanal_adi_sanatci_sanilmaz() {
        let g = guesses("Tarkan - Kuzu Kuzu (Official Video)", "Netd Müzik", 236.0);
        assert!(g.iter().any(|s| s.title == "Kuzu Kuzu" && s.artist == "Tarkan"));
        assert_eq!(guesses("Kuzu Kuzu", "Tarkan", 0.0).len(), 1);
        let r = |who: &str, d: f64| format!(r#"[{{"trackName":"Yalan","artistName":"{who}","duration":{d},"syncedLyrics":"[00:01.00] a"}}]"#);
        let s = |dur: f64| Song { title: "Yalan".into(), artist: "Güllü".into(), dur };
        assert!(read_search(&r("Güllü", 208.0), &s(200.0)).is_some(), "klibin sonu uzun olabilir");
        let bare = |t: &str| Song { title: t.into(), artist: String::new(), dur: 200.0 };
        assert!(read_search(&r("X", 200.0), &bare("Yalan")).is_some());
        assert!(read_search(&r("X", 200.0), &bare("Yalan dolu komik anlar")).is_none(), "video basligi sarki sanilmaz");
        assert!(clip(20.0) && !clip(0.0) && !clip(180.0));
        assert!(read_search(&r("Baskasi", 208.0), &s(200.0)).is_none());
        assert!(read_search(&r("Baskasi", 200.0), &s(0.0)).is_none(), "sure bilinmiyorsa baskasinin sarkisi gelmesin");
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

    #[test]
    fn remix_asil_sarkinin_yerine_gecmez() {
        let row = |name: &str, dur: f64, text: &str| format!(r#"{{"trackName":"{name}","artistName":"manifest","duration":{dur},"syncedLyrics":"[00:01.00] {text}"}}"#);
        let find = |title: &str, dur: f64, rows: &[String]| read_search(&format!("[{}]", rows.join(",")), &clean(title, "manifest", dur)).map(|l| l[0].text.clone());
        // Uygulama sureyi kisa bildirmis: remix'in suresi asil sarkidan daha yakin.
        let all = [row("Zehir (Arem & Arman Remix)", 179.0, "remix"), row("Zehir (Arem", 181.0, "kesik"), row("Zehir", 185.0, "asil"), row("Zehir (feat. Pango)", 184.0, "konuklu")];
        assert_eq!(find("Zehir", 178.6, &all).as_deref(), Some("konuklu"), "konuk adi baska surum demek degildir");
        assert_eq!(find("Zehir", 178.6, &all[..3]).as_deref(), Some("asil"));
        assert_eq!(find("Zehir - Arem & Arman Remix", 179.0, &all).as_deref(), Some("remix"));
        assert_eq!(find("Zehir", 179.0, &all[..1]), None, "yanlis soz gostermektense hic gosterme");
        assert_eq!(find("Zehir", 178.6, &all[1..2]), None);
        let v = guesses("Zehir - Arem & Arman Remix", "manifest", 173.0);
        assert!(!v.is_empty() && v.iter().all(|s| s.title.contains("Remix")), "{v:?}");
    }
}
