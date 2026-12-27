//! Hava durumu baglantisi. Yalnizca sehir secildiyse calisir: 30 dakikada bir tek kisa istek.

use super::net;
use super::util::Target;
use crate::weather::{self, City, Place, Weather};
use std::sync::mpsc::Sender;

pub enum Out {
    /// Hangi sehir icin istendi, bulunan sehir ve hava.
    Weather(City, Option<(City, Weather)>),
    Places(u32, Option<Vec<Place>>),
}

fn get(host: &str, path: &str) -> Option<String> {
    net::get("weather-widget", host, path).ok()
}

fn run(ui: Target, msg: u32, tx: Sender<Out>, f: impl FnOnce() -> Out + Send + 'static) {
    let _ = std::thread::Builder::new().name("hava".into()).stack_size(512 << 10).spawn(move || {
        if tx.send(f()).is_ok() {
            ui.post(msg);
        }
    });
}

fn find(q: &str) -> Option<Vec<Place>> {
    weather::places(&get(weather::SEARCH_HOST, &weather::search_path(q))?)
}

pub fn forecast(ui: Target, msg: u32, tx: Sender<Out>, asked: City) {
    run(ui, msg, tx, move || {
        // Ayar dosyasina yalnizca ad yazilmissa once konumu bul.
        let city = match asked.at {
            Some(_) => Some(asked.clone()),
            None => find(&asked.name).and_then(|v| v.into_iter().next()).map(|p| p.city),
        };
        let got = city.and_then(|c| {
            let w = weather::forecast(&get(weather::FORECAST_HOST, &weather::forecast_path(c.at?))?)?;
            Some((c, w))
        });
        Out::Weather(asked, got)
    });
}

pub fn search(ui: Target, msg: u32, tx: Sender<Out>, seq: u32, q: String) {
    run(ui, msg, tx, move || Out::Places(seq, find(&q)));
}
