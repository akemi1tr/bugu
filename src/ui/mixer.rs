//! Ses paneli: ana ses ve mikrofon, altinda mikrofonu dinleyen ve ses cikaran uygulamalar.
//! Her satirda bir kaydirici, saginda susturma dugmesi durur.

use super::bar::MIC_OFF;
use super::quick::value;
use super::{corner, mark, panel_glass, foot, Button, Key, Spot, Surface, PAD, PILL, TOP};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Voice};
use crate::text::Weight;

const W: f32 = 340.0;
const IN: f32 = 14.0;
const HEAD: f32 = 40.0;
const SLIDE: f32 = 40.0;
const STEP: f32 = SLIDE + 8.0;
/// Bolum basligi
const LABEL: f32 = 28.0;
/// Liste bosken altindaki aciklama
const EMPTY: f32 = 22.0;
/// Susturma dugmesi ve kaydiriciyla arasi
const MUTE: f32 = 40.0;
const GAP: f32 = 8.0;
/// Ayni anda en fazla bu kadar uygulama gorunur; kalani alttaki dugmeyle gelir.
const MAX: usize = 9;
/// "3 uygulama daha" dugmesi
const MORE: f32 = 30.0;
const MAX_MIC: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    Main,
    Mic,
    /// `voices` icindeki sira
    App(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Mute(Row),
    Slide(Row),
    More,
}

/// Suruklenen kaydirici. Uygulama anahtariyla tutulur: sira degisse de dogru uygulamada kalir.
enum Grab {
    Main,
    Mic,
    App(String),
}

struct Lay {
    rows: Vec<(Row, Rect)>,
    /// (y, yazi, baslik mi)
    texts: Vec<(f32, &'static str, bool)>,
    /// Sigmayan uygulamalar icin dugme: (yeri, yazisi, bastan mi baslatir)
    more: Option<(Rect, String)>,
    /// Bir sonraki sayfanin basladigi uygulama
    next: usize,
    h: f32,
}

pub struct Mixer {
    mouse: Option<(f32, f32)>,
    grab: Option<Grab>,
    /// Ses cikaran uygulamalardan ilk gorunen
    top: usize,
}

impl Mixer {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, grab: None, top: 0 }
    }
    fn top() -> f32 {
        TOP + PILL + 2.0
    }
    /// Panelin alabilecegi en buyuk boy; kucuk ekranda listenin sonu kesilir.
    fn room(ctx: &Ctx) -> f32 {
        let most = HEAD + 2.0 * STEP + 2.0 * LABEL + (MAX + MAX_MIC) as f32 * STEP + MORE + IN;
        most.min(ctx.screen.1 - if ctx.low { foot(ctx) } else { Self::top() } - 50.0)
    }
    fn lay(&self, ctx: &Ctx) -> Lay {
        let s = &ctx.state;
        let mut y = 6.0 + HEAD;
        let mut l = Lay { rows: Vec::new(), texts: Vec::new(), more: None, next: 0, h: 0.0 };
        let add = |l: &mut Lay, y: &mut f32, row: Row| {
            l.rows.push((row, Rect::new(PAD + IN, *y, W - 2.0 * IN, SLIDE)));
            *y += STEP;
        };
        add(&mut l, &mut y, Row::Main);
        if s.mic.is_some() {
            add(&mut l, &mut y, Row::Mic);
        }
        let end = 6.0 + Self::room(ctx) - IN;
        for (mic, most, head, none) in [
            (true, MAX_MIC, "Mikrofonu kullananlar", "Discord'da sese girince burada çıkar"),
            (false, MAX, "Uygulamalar", "Şu an ses çıkaran bir uygulama yok"),
        ] {
            if !s.voices_ready || mic && s.mic.is_none() {
                continue;
            }
            l.texts.push((y + 10.0, head, true));
            y += LABEL;
            let all: Vec<usize> = (0..s.voices.len()).filter(|n| s.voices[*n].mic == mic).collect();
            let fits = ((end - y + STEP - SLIDE) / STEP).max(0.0) as usize;
            // Sigmayanlar icin bir satirlik yer dugmeye ayrilir.
            let from = if mic || self.top >= all.len() { 0 } else { self.top };
            let cut = !mic && (all.len() > fits.min(most));
            let take = if cut { (((end - MORE - y + STEP - SLIDE) / STEP).max(1.0) as usize).min(most) } else { most };
            let list: Vec<usize> = all.iter().copied().skip(from).take(take).collect();
            let seen = from + list.len();
            if list.is_empty() {
                l.texts.push((y + 5.0, none, false));
                y += EMPTY;
            }
            for n in list {
                if y + SLIDE <= end {
                    add(&mut l, &mut y, Row::App(n));
                }
            }
            if cut {
                let left = all.len().saturating_sub(seen);
                let t = if left > 0 { format!("{left} uygulama daha") } else { "Başa dön".into() };
                l.more = Some((Rect::new(PAD + IN, y - 2.0, W - 2.0 * IN, MORE - 4.0), t));
                l.next = if left > 0 { seen } else { 0 };
                y += MORE;
            }
        }
        l.h = y - 8.0 + IN - 6.0;
        l
    }
    fn slide(q: Rect) -> Rect {
        Rect::new(q.x, q.y, q.w - MUTE - GAP, q.h)
    }
    fn button(q: Rect) -> Rect {
        Rect::new(q.x + q.w - MUTE, q.y, MUTE, q.h)
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let l = self.lay(ctx);
        if l.more.as_ref().is_some_and(|m| m.0.has(p)) {
            return Some(Hit::More);
        }
        l.rows.into_iter().find_map(|(row, q)| {
            if Self::button(q).has(p) {
                Some(Hit::Mute(row))
            } else {
                Self::slide(q).has(p).then_some(Hit::Slide(row))
            }
        })
    }
}

impl Surface for Mixer {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        // Ustteyken uygulama gelip gittikce pencere degil yalnizca panel boy degistirir.
        corner(ctx, w, if ctx.low { self.lay(ctx).h + 30.0 } else { Self::room(ctx) + 36.0 })
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        true
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::ClosePanel)
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn spots(&self, ctx: &Ctx) -> Vec<Spot> {
        let l = self.lay(ctx);
        let mut v: Vec<Spot> = l.rows.iter().flat_map(|(_, q)| [Spot::slide(Self::slide(*q)), Spot::button(Self::button(*q))]).collect();
        v.extend(l.more.map(|m| Spot::button(m.0)));
        v
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = match self.hit(ctx, p) {
            Some(Hit::Slide(Row::Main)) => Some(Grab::Main),
            Some(Hit::Slide(Row::Mic)) => Some(Grab::Mic),
            Some(Hit::Slide(Row::App(n))) => Some(Grab::App(ctx.state.voices[n].key.clone())),
            _ => None,
        };
        self.drag(ctx, p)
    }
    fn moved(&mut self) -> bool {
        self.grab.is_some()
    }
    fn cancel(&mut self, _: &Ctx) {
        self.grab = None;
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        // Butun kaydiricilar ayni genislikte ve hizada.
        let v = value(Self::slide(Rect::new(PAD + IN, 0.0, W - 2.0 * IN, SLIDE)), p.0);
        Some(match self.grab.as_ref()? {
            Grab::Main => Action::SetVolume(v),
            Grab::Mic => Action::SetMic(v),
            Grab::App(k) => Action::SetAppVolume(k.clone(), v),
        })
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if self.grab.take().is_some() || b != Button::Left {
            return None;
        }
        match self.hit(ctx, p)? {
            Hit::More => {
                self.top = self.lay(ctx).next;
                None
            }
            Hit::Mute(Row::Main) => Some(Action::VolumeMute),
            Hit::Mute(Row::Mic) => Some(Action::ToggleMic),
            Hit::Mute(Row::App(n)) => Some(Action::ToggleAppMute(ctx.state.voices[n].key.clone())),
            Hit::Slide(_) => None,
        }
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        let add = |x: f32| (x + steps as f32 * 0.02).clamp(0.0, 1.0);
        match self.hit(ctx, p) {
            Some(Hit::Mute(Row::App(n)) | Hit::Slide(Row::App(n))) => {
                let v = &ctx.state.voices[n];
                Some(Action::SetAppVolume(v.key.clone(), add(v.level)))
            }
            Some(Hit::Mute(Row::Mic) | Hit::Slide(Row::Mic)) => Some(Action::SetMic(add(ctx.state.mic?))),
            _ => Some(Action::VolumeStep(steps)),
        }
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let s = &ctx.state;
        let l = self.lay(ctx);
        let r = Rect::new(PAD, 6.0, W, l.h);
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        c.label("Ses", r.x + IN + 4.0, r.y + 21.0, 14.5, Weight::Bold, WHITE);
        for (y, t, head) in l.texts {
            let (size, w, a) = if head { (11.5, Weight::Bold, 0.7) } else { (12.0, Weight::Medium, 0.55) };
            c.label(t, r.x + IN + 4.0, y, size, w, WHITE.a(a));
        }
        if let Some((q, t)) = &l.more {
            c.fill(*q, 13.0, WHITE.a(if hot == Some(Hit::More) { 0.14 } else { 0.06 }));
            super::center(c, t, q.cx(), q.cy(), 12.0, Weight::SemiBold, WHITE.a(0.8));
        }
        for (row, q) in l.rows {
            let over = hot == Some(Hit::Mute(row));
            match row {
                Row::Main => {
                    let off = s.volume.is_none_or(|v| v.muted);
                    let icon = if off { Icon::VolMute } else { Icon::VolHigh };
                    bar(c, q, Face::Icon(icon), "Ana ses", s.volume.map_or(0.0, |v| v.level), off, Some(ctx.cfg.accent));
                    mute(c, q, icon, off, over);
                }
                Row::Mic => {
                    let icon = if s.mic_off { Icon::MicOff } else { Icon::Mic };
                    bar(c, q, Face::Icon(icon), "Mikrofonum", s.mic.unwrap_or(0.0), s.mic_off, Some(ctx.cfg.accent));
                    mute(c, q, icon, s.mic_off, over);
                }
                Row::App(n) => {
                    let v = &s.voices[n];
                    bar(c, q, Face::App(v), &v.name, v.level, v.muted, None);
                    let icon = match (v.mic, v.muted) {
                        (true, true) => Icon::MicOff,
                        (true, false) => Icon::Mic,
                        (false, true) => Icon::VolMute,
                        (false, false) => Icon::VolHigh,
                    };
                    mute(c, q, icon, v.muted, over);
                }
            }
        }
    }
}

enum Face<'a> {
    Icon(Icon),
    App(&'a Voice),
}

/// `col`: dolgu rengi; uygulamalarda None, beyaz cam.
fn bar(c: &mut Canvas, row: Rect, face: Face, name: &str, level: f32, off: bool, col: Option<Rgba>) {
    let q = Mixer::slide(row);
    c.fill(q, 14.0, WHITE.a(0.08));
    let w = 8.0 + (q.w - 16.0) * level + 8.0;
    // Susturulan ya da su an calmayan uygulama soluk durur.
    let live = !matches!(face, Face::App(v) if !v.live);
    let fill = match col {
        _ if off => WHITE.a(0.10),
        Some(k) => k,
        None => WHITE.a(if live { 0.34 } else { 0.2 }),
    };
    // Cok kisa dolgu yuvarlak koseye sigmaz; en az kose kadar olsun.
    c.fill(Rect::new(q.x, q.y, w.max(28.0), q.h), 14.0, fill);
    // Renkli dolgunun ustunde kalan yazi koyu olur.
    let ink = |edge: f32| match col {
        Some(_) if !off && w > edge => Rgba(20, 16, 30, 0.9),
        _ => WHITE.a(if off { 0.55 } else { 0.95 }),
    };
    match face {
        Face::Icon(i) => c.icon(i, (q.x + 20.0, q.cy()), 17.0, ink(36.0)),
        Face::App(v) => {
            let k = Rect::new(q.x + 9.0, q.cy() - 11.0, 22.0, 22.0);
            c.with_alpha(if off { 0.4 } else { 1.0 }, |c| match &v.icon {
                Some(i) => c.picture(i, k),
                None => c.icon(Icon::Speaker, (k.cx(), k.cy()), 18.0, WHITE.a(0.9)),
            });
        }
    }
    // Uygulama adlari oldugu gibi kalir; yalnizca bizim satirlarimiz cevrilir.
    let name = if matches!(name, "Ana ses" | "Mikrofonum" | "Sistem sesleri") { crate::lang::tr(name) } else { name.into() };
    c.own(|c| c.label_fit(&name, q.x + 40.0, q.cy(), 13.0, Weight::SemiBold, ink(124.0), q.w - 100.0));
    let s = if off { "Kapalı".into() } else { format!("%{:.0}", level * 100.0) };
    let l = c.text.line_tabular(&s, 12.5 * c.s, Weight::Bold);
    c.draw(&l, q.x + q.w - 12.0 - l.width / c.s, q.cy(), ink(q.w - 10.0));
}

fn mute(c: &mut Canvas, row: Rect, icon: Icon, off: bool, over: bool) {
    let q = Mixer::button(row);
    c.fill(q, 14.0, if off { MIC_OFF.a(if over { 0.95 } else { 0.8 }) } else { WHITE.a(if over { 0.2 } else { 0.1 }) });
    c.icon(icon, (q.cx(), q.cy()), 17.0, WHITE.a(0.95));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(key: &str, mic: bool) -> Voice {
        Voice { key: key.into(), mic, name: key.into(), icon: None, level: 0.5, muted: false, live: true }
    }
    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.state.mic = Some(0.8);
        c.state.voices_ready = true;
        c.state.voices = vec![voice("brave", false), voice("mik|discord", true), voice("discord", false)];
        c
    }
    fn mid(ctx: &Ctx, row: Row, button: bool) -> (f32, f32) {
        let q = Mixer::new(ctx).lay(ctx).rows.into_iter().find(|r| r.0 == row).unwrap().1;
        let q = if button { Mixer::button(q) } else { Mixer::slide(q) };
        (q.cx(), q.cy())
    }

    #[test]
    fn her_dugme_kendi_sesini_kapatir() {
        let c = ctx();
        let mut m = Mixer::new(&c);
        let mut press = |row| m.click(&c, mid(&c, row, true), Button::Left);
        assert_eq!(press(Row::Main), Some(Action::VolumeMute));
        assert_eq!(press(Row::Mic), Some(Action::ToggleMic));
        assert_eq!(press(Row::App(0)), Some(Action::ToggleAppMute("brave".into())));
        // Discord'un mikrofonu ile sesi ayri satirlardir.
        assert_eq!(press(Row::App(1)), Some(Action::ToggleAppMute("mik|discord".into())));
        assert_eq!(press(Row::App(2)), Some(Action::ToggleAppMute("discord".into())));
    }

    #[test]
    fn surukleme_baslanan_satirda_kalir() {
        let c = ctx();
        let mut m = Mixer::new(&c);
        assert!(matches!(m.press(&c, mid(&c, Row::Mic, false)), Some(Action::SetMic(x)) if (x - 0.5).abs() < 0.01));
        assert!(matches!(m.drag(&c, mid(&c, Row::App(0), false)), Some(Action::SetMic(_))));
        assert_eq!(m.click(&c, mid(&c, Row::Main, true), Button::Left), None);
        assert!(matches!(m.press(&c, mid(&c, Row::App(1), false)), Some(Action::SetAppVolume(k, _)) if k == "mik|discord"));
        m.click(&c, (0.0, 0.0), Button::Left);
        // Susturma dugmesinden kaydiriciya kayan fare sesi degistirmez.
        assert!(m.press(&c, mid(&c, Row::Main, true)).is_none() && m.drag(&c, mid(&c, Row::Main, false)).is_none());
    }

    #[test]
    fn panel_ekrana_sigar() {
        for h in [600.0, 720.0, 1080.0] {
            let mut c = ctx();
            c.screen.1 = h;
            c.state.voices = (0..30).map(|n| voice(&n.to_string(), n % 2 == 0)).collect();
            let mut m = Mixer::new(&c);
            // Dugmeye basa basa butun uygulamalar bir kez gorunur, sonra basa donulur.
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..30 {
                let l = m.lay(&c);
                assert!(l.h <= Mixer::room(&c) + 0.1 && Mixer::top() + 6.0 + l.h < h, "{h}");
                assert!(l.rows.iter().all(|(_, q)| q.y + q.h <= 6.0 + l.h));
                seen.extend(l.rows.iter().filter_map(|r| if let Row::App(n) = r.0 { Some(n) } else { None }).filter(|n| n % 2 == 1));
                let q = l.more.unwrap().0;
                assert!(m.click(&c, (q.cx(), q.cy()), Button::Left).is_none());
                if m.top == 0 {
                    break;
                }
            }
            assert!(m.top == 0 && seen.len() == 15, "{h}: {seen:?}");
        }
        // Mikrofon yoksa ona ait hicbir sey cikmaz.
        let mut c = ctx();
        c.state.mic = None;
        let l = Mixer::new(&c).lay(&c);
        assert!(l.texts.len() == 1 && l.more.is_none() && l.rows.iter().all(|r| r.0 != Row::Mic && r.0 != Row::App(1)));
    }
}
