//! Sarki sozu istegi: once tam eslesme, olmazsa arama. Yalnizca sozler acikken calisir.

use super::net::{self, Fail};
use super::util::Target;
use crate::lyrics::{self, Song};
use crate::state::Words;
use std::sync::mpsc::Sender;
use std::sync::Arc;

const AGENT: &str = "desktop-lyrics-widget/1.0";

fn find(s: &Song) -> Result<Words, Fail> {
    let ask = |path: &str| match net::get(AGENT, lyrics::HOST, path) {
        Err(Fail::Missing) => Ok(None),
        r => r.map(Some),
    };
    if let Some(p) = lyrics::exact_path(s) {
        if let Some(l) = ask(&p)?.as_deref().and_then(lyrics::read_exact) {
            return Ok(Words::Lines(Arc::new(l)));
        }
    }
    let l = ask(&lyrics::search_path(s))?.as_deref().and_then(|j| lyrics::read_search(j, s));
    Ok(l.map_or(Words::Missing, |l| Words::Lines(Arc::new(l))))
}

/// `key`: hangi sarki icin soruldu; cevap gelene kadar sarki degismis olabilir.
pub fn ask(ui: Target, msg: u32, tx: Sender<(String, Words)>, key: String, s: Song) {
    let _ = std::thread::Builder::new().name("soz".into()).stack_size(512 << 10).spawn(move || {
        let w = find(&s).unwrap_or(Words::Failed);
        if tx.send((key, w)).is_ok() {
            ui.post(msg);
        }
    });
}
