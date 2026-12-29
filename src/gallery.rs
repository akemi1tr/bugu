//! Arka plan galerisi: Wallhaven'in uygulamalara acik arama servisi. Yalnizca herkese uygun (SFW)
//! resimler istenir. Kullanici Galeri'yi acmadan hicbir istek gitmez.

use crate::json::Json;
use crate::weather::encode;

pub const HOST: &str = "wallhaven.cc";

/// Hazir aramalar: (gorunen ad, aranan)
pub const TOPICS: [(&str, &str); 8] = [
    ("Popüler", ""),
    ("Anime", "anime"),
    ("Araba", "car"),
    ("Karanlık", "dark"),
    ("Samuray", "samurai"),
    ("Uzay", "space"),
    ("Doğa", "landscape"),
    ("Sade", "minimalism"),
];

/// Servisin tanidigi renklerden secmeler
pub const COLORS: [u32; 8] = [0xcc0000, 0xff9900, 0xffcc33, 0x669900, 0x0066cc, 0x663399, 0xea4c88, 0x000000];

/// Neye gore aranacak: yazi, renk ve kullanicinin favorileri
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Query {
    pub text: String,
    pub color: Option<u32>,
    pub liked: bool,
}

/// favoriler.txt: her satir bir resim
pub fn render(list: &[Shot]) -> String {
    list.iter().map(|s| format!("{}\t{}\t{}\t{}\t{}\n", s.id, s.thumb, s.full, s.size.0, s.size.1)).collect()
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse(src: &str) -> Vec<Shot> {
    let one = |l: &str| {
        let p: Vec<&str> = l.split('\t').collect();
        let [id, thumb, full, w, h] = p.as_slice() else { return None };
        (ours(thumb) && ours(full)).then_some(())?;
        Some(Shot { id: id.to_string(), thumb: thumb.to_string(), full: full.to_string(), size: (w.trim().parse().ok()?, h.trim().parse().ok()?) })
    };
    src.lines().filter_map(one).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub id: String,
    pub thumb: String,
    pub full: String,
    pub size: (u32, u32),
}

/// `screen`: bundan kucuk resim gelmesin.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn path(q: &Query, page: u32, screen: (u32, u32)) -> String {
    let query = &q.text;
    let sort = if query.is_empty() && q.color.is_none() { "toplist&topRange=1y" } else { "favorites" };
    let color = q.color.map(|c| format!("&colors={c:06x}")).unwrap_or_default();
    format!("/api/v1/search?q={}{color}&categories=111&purity=100&ratios=16x9,16x10&atleast={}x{}&sorting={sort}&page={page}", encode(query), screen.0, screen.1)
}

/// Yalnizca servisin kendi resim sunuculari: baska adres kabul edilmez.
fn ours(url: &str) -> bool {
    url.strip_prefix("https://").and_then(|r| r.split('/').next()).is_some_and(|h| h == HOST || h.ends_with(".wallhaven.cc"))
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn read(src: &str) -> Option<Vec<Shot>> {
    let j = Json::parse(src)?;
    let one = |r: &Json| {
        let (thumb, full) = (r.get("thumbs").get("small").text()?, r.get("path").text()?);
        // Kendisi acikca "uygun" denmeyen hicbir resim gosterilmez.
        if r.get("purity").text() != Some("sfw") || !ours(thumb) || !ours(full) {
            return None;
        }
        let n = |k: &str| r.get(k).num().map(|v| v as u32);
        Some(Shot { id: r.get("id").text()?.into(), thumb: thumb.into(), full: full.into(), size: (n("dimension_x")?, n("dimension_y")?) })
    };
    match j.get("data") {
        Json::List(v) => Some(v.iter().filter_map(one).collect()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yalnizca_uygun_ve_kendi_resimleri() {
        let one = |id: &str, purity: &str, host: &str| {
            format!(r#"{{"id":"{id}","purity":"{purity}","dimension_x":3840,"dimension_y":2160,"path":"https://{host}/full/ab/{id}.jpg","thumbs":{{"small":"https://th.wallhaven.cc/small/ab/{id}.jpg"}}}}"#)
        };
        let src = format!(r#"{{"data":[{},{},{}],"meta":{{"last_page":9}}}}"#, one("a1", "sfw", "w.wallhaven.cc"), one("b2", "sketchy", "w.wallhaven.cc"), one("c3", "sfw", "kotu.example"));
        let v = read(&src).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].id.as_str(), v[0].size), ("a1", (3840, 2160)));
        assert_eq!(read(r#"{"error":"x"}"#), None);
        let q = |t: &str, color| Query { text: t.into(), color, liked: false };
        assert!(path(&q("a b", None), 2, (1920, 1080)).contains("q=a%20b") && path(&q("", None), 1, (1, 1)).contains("purity=100"));
        assert!(path(&q("", Some(0x0066cc)), 1, (1, 1)).contains("&colors=0066cc&"));
        assert_eq!(parse(&(render(&v) + "bozuk satir\nx\thttps://kotu.example/a\thttps://kotu.example/b\t1\t1\n")), v);
    }
}
