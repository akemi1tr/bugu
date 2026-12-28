//! Calan sarki: Spotify, tarayici, VLC... Windows'un ortak medya oturumundan okunur.
//! Yoklama yapilmaz; is parcacigi bir olay gelene kadar uyur.

use super::image::cover;
use super::util::Target;
use crate::state::Media;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;
use windows::core::Result;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

pub enum Cmd {
    /// Oturum listesi degisti.
    Session,
    /// Sarkinin adi ya da kapagi degisti. Kapak cogu zaman addan sonra gelir, yeniden okunur.
    Song,
    /// Ayni oturumda sarki, konum ya da durum degisti.
    Refresh,
    Toggle,
    Next,
    Prev,
    Seek(f32),
}

pub struct Link {
    pub tx: Sender<Cmd>,
    pub now: Arc<Mutex<Option<Media>>>,
}

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

pub fn start(ui: Target, msg: u32) -> Link {
    let (tx, rx) = channel();
    let now = Arc::new(Mutex::new(None));
    let link = Link { tx: tx.clone(), now: now.clone() };
    let _ = std::thread::Builder::new().name("medya".into()).stack_size(256 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        // Medya servisi yoksa ada yalnizca tarihi gosterir.
        let _ = run(tx, rx, now, ui, msg);
    });
    link
}

fn listen(s: &Session, tx: &Sender<Cmd>) -> Result<()> {
    let t = tx.clone();
    s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Cmd::Song);
        Ok(())
    }))?;
    let t = tx.clone();
    s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Cmd::Refresh);
        Ok(())
    }))?;
    let t = tx.clone();
    s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Cmd::Refresh);
        Ok(())
    }))?;
    Ok(())
}

fn run(tx: Sender<Cmd>, rx: Receiver<Cmd>, now: Arc<Mutex<Option<Media>>>, ui: Target, msg: u32) -> Result<()> {
    let mgr = Manager::RequestAsync()?.join()?;
    let t = tx.clone();
    mgr.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Cmd::Session);
        Ok(())
    }))?;
    let mut session: Option<Session> = None;
    let mut art: (String, Option<Arc<Pixmap>>) = Default::default();
    let _ = tx.send(Cmd::Session);
    while let Ok(first) = rx.recv() {
        // Uygulamalar ayni anda bir suru olay yollar; hepsini tek okumada topla.
        std::thread::sleep(Duration::from_millis(15));
        let mut fresh = false;
        for c in std::iter::once(first).chain(rx.try_iter()) {
            let s = session.as_ref();
            match c {
                Cmd::Session => (fresh, art.0) = (true, String::new()),
                Cmd::Song => art.0.clear(),
                Cmd::Refresh => {}
                Cmd::Toggle => drop(s.map(|s| s.TryTogglePlayPauseAsync())),
                Cmd::Next => drop(s.map(|s| s.TrySkipNextAsync())),
                Cmd::Prev => drop(s.map(|s| s.TrySkipPreviousAsync())),
                Cmd::Seek(f) => {
                    let dur = s.and_then(|s| s.GetTimelineProperties().ok()?.EndTime().ok()).map_or(0, |t| t.duration);
                    if dur > 0 {
                        drop(s.map(|s| s.TryChangePlaybackPositionAsync((dur as f64 * f as f64) as i64)));
                    }
                }
            }
        }
        if fresh {
            let s = mgr.GetCurrentSession().ok();
            if let Some(s) = &s {
                let _ = listen(s, &tx);
            }
            session = s;
        }
        let m = session.as_ref().and_then(|s| read(s, &mut art).ok()).filter(|m| !m.title.is_empty());
        *now.lock().unwrap() = m;
        ui.post(msg);
    }
    Ok(())
}

fn read(s: &Session, art: &mut (String, Option<Arc<Pixmap>>)) -> Result<Media> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let title = p.Title()?.to_string_lossy();
    let artist = p.Artist().map(|a| a.to_string_lossy()).unwrap_or_default();
    let info = s.GetPlaybackInfo()?;
    let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let (mut pos, mut dur) = (0.0, 0.0);
    if let Ok(t) = s.GetTimelineProperties() {
        let sec = |v: i64| v as f64 / 1e7;
        dur = sec(t.EndTime()?.duration - t.StartTime().map_or(0, |s| s.duration));
        pos = sec(t.Position()?.duration);
        if playing {
            // Uygulama konumu en son ne zaman bildirdiyse ustune gecen sureyi ekle.
            let f = unsafe { GetSystemTimeAsFileTime() };
            let now = ((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64;
            let past = sec(now - t.LastUpdatedTime()?.universal_time);
            if (0.0..86400.0).contains(&past) {
                pos += past;
            }
        }
    }
    let key = format!("{title}\n{artist}");
    if art.0 != key || art.1.is_none() {
        let img = p.Thumbnail().ok().and_then(|t| thumb(&t).ok().flatten()).map(Arc::new);
        *art = (key, img);
    }
    let can_seek = info.Controls().and_then(|c| c.IsPlaybackPositionEnabled()).unwrap_or(false);
    Ok(Media { title, artist, art: art.1.clone(), playing, pos: pos.min(dur.max(0.0)), dur, at: Instant::now(), can_seek })
}

fn thumb(r: &IRandomAccessStreamReference) -> Result<Option<Pixmap>> {
    let s = r.OpenReadAsync()?.join()?;
    let n = s.Size()?;
    if n == 0 || n > 16 << 20 {
        return Ok(None);
    }
    let d = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?;
    d.LoadAsync(n as u32)?.join()?;
    let mut buf = vec![0u8; n as usize];
    d.ReadBytes(&mut buf)?;
    Ok(cover(&buf, 192))
}
