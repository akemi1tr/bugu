//! Sarki sozu istegi: once tam eslesme, olmazsa arama. Yalnizca sozler acikken calisir.

use super::net::{self, Fail};
use super::util::Target;
use crate::lyrics::{self, Song};
use crate::state::Words;
use std::sync::mpsc::Sender;
use std::sync::Arc;

const AGENT: &str = "desktop-lyrics-widget/1.0";

fn find(all: &[Song]) -> Result<Words, Fail> {
    let ask = |path: &str| match net::get(AGENT, lyrics::HOST, path) {
        Err(Fail::Missing) => Ok(None),
        r => r.map(Some),
    };
    for s in all {
        if let Some(l) = lyrics::exact_path(s).map(|p| ask(&p)).transpose()?.flatten().as_deref().and_then(lyrics::read_exact) {
            return Ok(Words::Lines(Arc::new(l)));
        }
        if let Some(l) = ask(&lyrics::search_path(s))?.as_deref().and_then(|j| lyrics::read_search(j, s)) {
            return Ok(Words::Lines(Arc::new(l)));
        }
    }
    Ok(Words::Missing)
}

/// Gelen cevap: hangi sarki, hangi sureyle soruldu, ne bulundu
pub type Found = (String, f64, Words);

/// `key`: hangi sarki icin soruldu; cevap gelene kadar sarki degismis olabilir.
pub fn ask(ui: Target, msg: u32, tx: Sender<Found>, key: String, dur: f64, all: Vec<Song>) {
    let _ = std::thread::Builder::new().name("soz".into()).stack_size(1 << 20).spawn(move || {
        let w = find(&all).unwrap_or(Words::Failed);
        if tx.send((key, dur, w)).is_ok() {
            ui.post(msg);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gercek servise sorar: neresi ne diyor, ne kadar suruyor? Sozlerin kendisi yazilmaz.
    #[test]
    #[ignore]
    fn gercek_arama() {
        let all = [
            ("Someone Like You", "Adele", 285.0), ("Say Something", "A Great Big World", 0.0), ("Unutamadım", "Müslüm Gürses", 0.0), ("Seni Dert Etmeler", "Madrigal", 0.0),
            ("Levitating", "Dua Lipa", 0.0), ("SALINA SALINA", "M Lisa", 0.0), ("Uptown Funk", "Bruno Mars", 0.0), ("Rap God", "Eminem", 0.0), ("HUMBLE.", "Kendrick Lamar", 0.0), ("Suspus", "Ceza", 0.0), ("Numb", "Linkin Park", 0.0),
            ("Holocaust", "Ceza", 0.0), ("Fix You", "Coldplay", 0.0), ("Şımarık", "Tarkan", 0.0), ("Geççek", "Tarkan", 0.0), ("Lose Yourself", "Eminem", 0.0), ("Hello", "Adele", 0.0), ("Neyim Var Ki", "Ceza", 0.0),
            ("Zehir", "manifest", 178.6), ("Zamansızdık", "manifest", 170.0), ("Arıyo", "manifest", 133.0), ("Snap", "manifest", 150.0), ("KTS", "manifest", 147.0),
            ("Uzaklara Savrulalım", "Perdenin Ardındakiler", 0.0),
            ("Kuzu Kuzu", "Tarkan", 233.0),
            ("Tarkan - Kuzu Kuzu (Official Video)", "Netd Müzik", 236.0),
            ("Bir Derdim Var", "mor ve ötesi", 0.0),
            ("Blinding Lights", "The Weeknd", 200.0),
            ("Duman - Senden Daha Güzel (Official Video)", "Duman", 0.0),
            ("Yalan", "Güllü", 0.0),
            ("Kalbim (Slow Versiyon)", "Bengü", 220.88),
        ];
        // Servise yuklenmemek icin beser beser
        for five in all.chunks(5) {
        let go: Vec<_> = five.iter().copied().map(|(t, a, d)| {
            std::thread::spawn(move || {
                let now = std::time::Instant::now();
                let w = match find(&lyrics::guesses(t, a, d)) {
                    Ok(Words::Lines(l)) => format!("{:?} {:.2?} {} satir, {} kelime zamanli", lyrics::mood(&l), lyrics::pulse(&l), l.len(), l.iter().filter(|l| !l.words.is_empty()).count()),
                    Ok(_) => "YOK".into(),
                    Err(e) => format!("HATA {e:?}"),
                };
                println!("soz: {t} / {a} -> {w} {} ms", now.elapsed().as_millis());
            })
        }).collect();
        go.into_iter().for_each(|t| t.join().unwrap());
        }
    }
}
