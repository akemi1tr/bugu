//! Windows bildirimlerini okur.
//!
//! Kurulum paketi olmayan programlara Windows bildirimleri okutuyor ama "yeni bildirim geldi"
//! haberini cogunlukla vermiyor. Bu yuzden iki yol var: haber gelirse yalnizca ona uyanilir;
//! gelmezse iki saniyede bir bildirim dosyasinin tarihine bakilir (mikrosaniyelik is) ve
//! ancak dosya degistiyse Windows'a sorulur.

use super::util::Target;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime};
use windows::core::Result;
use windows::Foundation::TypedEventHandler;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;

pub struct Note {
    pub id: u32,
    /// Uygulamanin Windows'taki kimligi (AUMID)
    pub from: String,
    pub app: String,
    pub title: String,
    pub body: String,
}

pub enum Out {
    /// Windows bildirimleri okumamiza izin veriyor mu?
    Access(bool),
    Note(Note),
}

pub enum Cmd {
    /// Windows haber verdi.
    Event,
    /// Bildirim merkezinden kaldir.
    Remove(u32),
    /// Tam ekran oyun acik: seyrek bak.
    Slow(bool),
    Stop,
}

/// Birakilinca is parcacigi biter.
pub struct Link {
    pub tx: Sender<Cmd>,
}

impl Drop for Link {
    fn drop(&mut self) {
        // Windows'a verdigimiz islev de kanali acik tutar; bu yuzden acikca soylenir.
        let _ = self.tx.send(Cmd::Stop);
    }
}

pub fn start(out: Sender<Out>, ui: Target, msg: u32) -> Link {
    let (tx, rx) = channel();
    let ev = tx.clone();
    let _ = std::thread::Builder::new().name("bildirim".into()).stack_size(256 << 10).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut told = false;
        let l = loop {
            let ok = open().ok();
            if ok.is_some() || !told {
                let _ = out.send(Out::Access(ok.is_some()));
                ui.post(msg);
                told = true;
            }
            if let Some(l) = ok {
                break l;
            }
            // Kullanici izni ayarlardan sonra verebilir; arada bir yeniden bak.
            loop {
                match rx.recv_timeout(Duration::from_secs(20)) {
                    Err(RecvTimeoutError::Timeout) if allowed() => break,
                    Err(RecvTimeoutError::Timeout) => {}
                    Ok(Cmd::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                    Ok(_) => {}
                }
            }
        };
        watch(&l, ev, rx, out, ui, msg);
    });
    Link { tx }
}

fn allowed() -> bool {
    UserNotificationListener::Current().and_then(|l| l.GetAccessStatus()).is_ok_and(|s| s == UserNotificationListenerAccessStatus::Allowed)
}

fn open() -> Result<UserNotificationListener> {
    let l = UserNotificationListener::Current()?;
    if l.RequestAccessAsync()?.join()? != UserNotificationListenerAccessStatus::Allowed {
        return Err(windows::Win32::Foundation::E_ACCESSDENIED.into());
    }
    Ok(l)
}

fn journal() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(base.join("Microsoft\\Windows\\Notifications\\wpndatabase.db-wal"))
}

fn stamp(p: &Option<PathBuf>) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(p.as_ref()?).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn watch(l: &UserNotificationListener, ev: Sender<Cmd>, rx: Receiver<Cmd>, out: Sender<Out>, ui: Target, msg: u32) {
    let hook = l.NotificationChanged(&TypedEventHandler::new(move |_, _| {
        let _ = ev.send(Cmd::Event);
        Ok(())
    }));
    let mut seen: HashSet<u32> = all(l).unwrap_or_default().iter().filter_map(|n| n.Id().ok()).collect();
    let file = journal();
    let mut last = stamp(&file);
    // Olay gercekten geldigini kanitlayana kadar dosyaya da bakilir.
    let (mut works, mut slow, mut again) = (false, false, false);
    loop {
        let wait = match (slow, last.is_some()) {
            (true, _) => 15,
            (false, true) => 2,
            // Dosya okunamiyor: dogrudan Windows'a sorulacak, biraz daha seyrek.
            (false, false) => 4,
        };
        let got = if works && !again {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            rx.recv_timeout(Duration::from_secs(wait))
        };
        // `fresh`: yeni bir sey oldugunu biliyoruz
        let (mut ask, mut fresh) = (false, false);
        match got {
            Ok(Cmd::Event) => (works, ask, fresh) = (true, true, true),
            Ok(Cmd::Remove(id)) => drop(l.RemoveNotification(id)),
            Ok(Cmd::Slow(s)) => slow = s,
            Ok(Cmd::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                let now = stamp(&file);
                fresh = now != last;
                ask = again || fresh || now.is_none();
                last = now;
            }
        }
        if !ask {
            continue;
        }
        // Dosya, liste guncellenmeden hemen once degisebilir; bir tur sonra yine bak.
        again = fresh;
        let Ok(list) = all(l) else { continue };
        let ids: HashSet<u32> = list.iter().filter_map(|n| n.Id().ok()).collect();
        let mut sent = false;
        for n in list.iter().filter(|n| n.Id().is_ok_and(|i| !seen.contains(&i))) {
            if let Ok(n) = read(n) {
                sent |= out.send(Out::Note(n)).is_ok();
            }
        }
        seen = ids;
        if sent {
            ui.post(msg);
        }
    }
    if let Ok(t) = hook {
        let _ = l.RemoveNotificationChanged(t);
    }
}

fn all(l: &UserNotificationListener) -> Result<Vec<UserNotification>> {
    Ok(l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?.into_iter().collect())
}

fn read(n: &UserNotification) -> Result<Note> {
    let info = n.AppInfo();
    let from = info.as_ref().ok().and_then(|i| i.AppUserModelId().ok()).unwrap_or_default().to_string_lossy();
    let app = info.ok().and_then(|i| i.DisplayInfo().ok()?.DisplayName().ok()).unwrap_or_default().to_string_lossy();
    let mut text = Vec::new();
    let kind = KnownNotificationBindings::ToastGeneric()?;
    if let Ok(b) = n.Notification().and_then(|n| n.Visual()?.GetBinding(&kind)) {
        for t in b.GetTextElements()? {
            let s = t.Text()?.to_string_lossy();
            // Ada tek satir gosterir.
            let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
            if !s.is_empty() {
                text.push(s);
            }
        }
    }
    let app = if app.is_empty() { "Bildirim".to_string() } else { app };
    let mut text = text.into_iter();
    let title = text.next().unwrap_or_else(|| "Yeni bildirim".into());
    let body = text.collect::<Vec<_>>().join(" · ");
    Ok(Note { id: n.Id()?, from, app, title, body: body.chars().take(200).collect() })
}
