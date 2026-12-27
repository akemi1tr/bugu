//! Uygulama basina ses. Yalnizca ses paneli acikken yasayan bir is parcacigi.

use super::image;
use super::util::*;
use crate::state::Voice;
use std::collections::HashMap;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tiny_skia::Pixmap;
use windows::core::{Interface, Result};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

pub enum Cmd {
    Level(String, f32),
    Mute(String, bool),
}

/// Birakilinca is parcacigi biter.
pub struct Mixer {
    pub tx: Sender<Cmd>,
    pub out: Arc<Mutex<Vec<Voice>>>,
}

const SYSTEM: &str = "sistem sesleri";

struct Session {
    key: String,
    path: String,
    vol: ISimpleAudioVolume,
    live: bool,
}

fn sessions() -> Result<Vec<Session>> {
    unsafe {
        // Kulaklik takilip cikabilir; aygit her seferinde yeniden sorulur.
        let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = list.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let mgr: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None)?;
        let all = mgr.GetSessionEnumerator()?;
        let mut v = Vec::new();
        for i in 0..all.GetCount()? {
            let Ok(c) = all.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
            let Ok(state) = c.GetState() else { continue };
            let Ok(vol) = c.cast::<ISimpleAudioVolume>() else { continue };
            if state == AudioSessionStateExpired {
                continue;
            }
            let path = if c.IsSystemSoundsSession() == S_OK {
                SYSTEM.to_string()
            } else {
                match c.GetProcessId().ok().filter(|p| *p != 0).and_then(process_path) {
                    Some(p) => p,
                    None => continue,
                }
            };
            v.push(Session { key: path.to_lowercase(), path, vol, live: state == AudioSessionStateActive });
        }
        Ok(v)
    }
}

pub fn start(ui: Target, msg: u32) -> Mixer {
    let (tx, rx) = channel::<Cmd>();
    let out = Arc::new(Mutex::new(Vec::new()));
    let shared = out.clone();
    let _ = std::thread::Builder::new().name("sesler".into()).stack_size(512 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let mut faces: HashMap<String, (String, Option<Arc<Pixmap>>)> = HashMap::new();
        let mut shown: Vec<Voice> = Vec::new();
        let mut first = true;
        loop {
            let live = sessions().unwrap_or_default();
            let next = gather(&live, &shown, &mut faces);
            if first || changed(&shown, &next) {
                first = false;
                shown = next;
                *shared.lock().unwrap() = shown.clone();
                ui.post(msg);
            }
            let mut got = rx.recv_timeout(Duration::from_secs(1));
            // Surukleme sirasinda biriken degerlerin her uygulama icin yalnizca sonuncusu uygulanir.
            let mut level: HashMap<String, f32> = HashMap::new();
            loop {
                match got {
                    Ok(Cmd::Level(k, x)) => drop(level.insert(k, x.clamp(0.0, 1.0))),
                    Ok(Cmd::Mute(k, on)) => {
                        for s in live.iter().filter(|s| s.key == k) {
                            unsafe {
                                let _ = s.vol.SetMute(on, std::ptr::null());
                            }
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                    Err(RecvTimeoutError::Timeout) => break,
                }
                got = rx.recv_timeout(Duration::ZERO);
            }
            for (k, x) in level {
                for s in live.iter().filter(|s| s.key == k) {
                    unsafe {
                        let _ = s.vol.SetMasterVolume(x, std::ptr::null());
                        if x > 0.0 && s.vol.GetMute().is_ok_and(|m| m.as_bool()) {
                            let _ = s.vol.SetMute(false, std::ptr::null());
                        }
                    }
                }
            }
        }
    });
    Mixer { tx, out }
}

fn changed(a: &[Voice], b: &[Voice]) -> bool {
    a.len() != b.len()
        || a.iter().zip(b).any(|(a, b)| {
            (&a.key, a.muted, a.live) != (&b.key, b.muted, b.live) || (a.level - b.level).abs() > 0.002
        })
}

/// Ayni programin oturumlarini birlestirir (tarayicilarin birden cok oturumu olur).
fn gather(live: &[Session], shown: &[Voice], faces: &mut HashMap<String, (String, Option<Arc<Pixmap>>)>) -> Vec<Voice> {
    let mut v: Vec<Voice> = Vec::new();
    for s in live {
        let (level, muted) = unsafe {
            let Ok(l) = s.vol.GetMasterVolume() else { continue };
            (l, s.vol.GetMute().is_ok_and(|m| m.as_bool()))
        };
        if let Some(o) = v.iter_mut().find(|o| o.key == s.key) {
            o.level = o.level.max(level);
            o.muted &= muted;
            o.live |= s.live;
            continue;
        }
        let (name, icon) = faces
            .entry(s.key.clone())
            .or_insert_with(|| {
                if s.key == SYSTEM {
                    ("Sistem sesleri".into(), None)
                } else {
                    (pretty_name(&s.path), image::icon(&s.path, 44).map(Arc::new))
                }
            })
            .clone();
        v.push(Voice { key: s.key.clone(), name, icon, level, muted, live: s.live });
    }
    // Panel acikken satirlar yer degistirmesin: eskiler yerinde kalir, yeniler sona eklenir.
    let place = |o: &Voice| shown.iter().position(|s| s.key == o.key).unwrap_or(usize::MAX);
    v.sort_by_key(|o| (place(o), o.key == SYSTEM, !o.live, o.name.to_lowercase()));
    v
}
