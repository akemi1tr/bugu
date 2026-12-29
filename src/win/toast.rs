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
    /// Bildirim merkezinde bekleyenlerin tamami; dock simgelerindeki sayi bundan cikar.
    Waiting(Vec<Pending>),
}

/// Merkezde bekleyen bir bildirim. Icerigi alinmaz, yalnizca kimin oldugu.
#[derive(Clone, PartialEq)]
pub struct Pending {
    pub id: u32,
    pub from: String,
    pub app: String,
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
    let start = all(l).unwrap_or_default();
    let _ = out.send(Out::Waiting(pending(&start)));
    ui.post(msg);
    let mut seen: HashSet<u32> = start.iter().filter_map(|n| n.Id().ok()).collect();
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
        let mut sent = ids != seen && out.send(Out::Waiting(pending(&list))).is_ok();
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

/// Son bir gunun bildirimleri; daha eskisi sayi olarak gosterilmeye degmez.
fn pending(list: &[UserNotification]) -> Vec<Pending> {
    // Windows zamani 1601'den beri 100 nanosaniye olarak verir.
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) + 11_644_473_600;
    let new = |n: &UserNotification| n.CreationTime().is_ok_and(|t| now - t.universal_time / 10_000_000 < 24 * 3600);
    list.iter().filter(|n| new(n)).filter_map(|n| {
        let i = n.AppInfo().ok()?;
        let app = i.DisplayInfo().and_then(|d| d.DisplayName()).unwrap_or_default().to_string_lossy();
        Some(Pending { id: n.Id().ok()?, from: i.AppUserModelId().ok()?.to_string_lossy(), app })
    }).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Gercek Windows'a sorar: kimin kac bildirimi bekliyor? Icerik yazilmaz.
    #[test]
    #[ignore]
    fn bekleyenler() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let list = pending(&all(&open().unwrap()).unwrap());
        let mut n = std::collections::BTreeMap::new();
        list.iter().for_each(|p| *n.entry((p.from.clone(), p.app.clone())).or_insert(0) += 1);
        println!("bekleyen: {n:?}");
    }
}
