//! Ada. Kapaliyken calan sarkiyi, sayaci ya da tarihi gosterir; haber gelince ve uzerine dosya
//! suruklenince bicim degistirir; tiklaninca sayfalarina acilir.
//!
//! Yeni sayfa eklemek icin: `Page` arayuzunu uygulayan bir dosya yaz, `Island::new` icindeki listeye ekle.

mod control;
mod count;
mod glance;
mod live;
pub(in crate::ui) mod music;
mod shelf;

use super::bar::{CAM, MIC, MIC_OFF};
use super::decor::{Band, Fall};
use super::{center, edge, mark, Button, Surface, PAD, PILL, TOP};
use crate::anim::{lerp, Spring};
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::lyrics;
use crate::state::{Action, Ctx, Toast};
use crate::text::Weight;
use crate::timer::Kind;

/// Acik sayfanin boyu; sagdaki `TABS` kadari sayfa dugmelerine ayrilir.
const BIG: (f32, f32) = (456.0, 128.0);
const TABS: f32 = 62.0;
const TOAST: (f32, f32) = (384.0, 76.0);
/// Bildirimin ikinci satiri
const LINE: f32 = 18.0;
const DROP: (f32, f32) = (300.0, 104.0);
/// Ses degisince gorunen serit ve suresi (saniye)
const LEVEL: (f32, f32) = (236.0, 40.0);
const SHOW_LEVEL: f32 = 1.4;
/// Mac tarzinda ada ekranin ustune yapisik; icerik bu kadar asagidan baslar.
const NOTCH_TOP: f32 = 6.0;
pub const NOTCH_H: f32 = 37.0;
const EAR: f32 = 9.0;
/// Fare ayrildiktan sonra kapanmadan onceki bekleme (saniye).
const LINGER: f32 = 0.3;
/// Fare bu kadar durunca ada kendiliginden acilir; ustunden gecip gidene acilmaz.
const DWELL: f32 = 0.08;
/// Dosya birakildiktan sonra raf bu kadar acik kalir.
const SHOW_DROP: f32 = 1.6;

pub const MUSIC: usize = 0;
const COUNT: usize = 1;
const SHELF: usize = 2;
const LIVE: usize = 3;
const GLANCE: usize = 4;
/// Sarki sozleri acikken muzik sayfasi bu kadar uzar.
const WORDS: f32 = 118.0;

/// Acik adanin bir sayfasi. `r`: sayfanin alani. `spot`: farenin altindaki dugmenin numarasi.
trait Page {
    fn icon(&self) -> Icon;
    /// Dugmesinde kucuk bir nokta yansin mi?
    fn badge(&self, _: &Ctx) -> bool {
        false
    }
    /// Dugmesi gorunsun mu?
    fn shown(&self, _: &Ctx) -> bool {
        true
    }
    /// Sayfanin altina eklenecek yukseklik
    fn extra(&self, _: &Ctx) -> f32 {
        0.0
    }
    /// Acikken islemci ve RAM olculsun mu?
    fn vitals(&self) -> bool {
        false
    }
    /// Icerik tamamen degistiyse true: yumusak gecis yapilir.
    fn changed(&mut self, _: &Ctx) -> bool {
        false
    }
    fn tick(&mut self, _dt: f32) -> bool {
        false
    }
    /// None = bos yer; oraya tiklaninca ada kapanir.
    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize>;
    fn click(&mut self, ctx: &Ctx, r: Rect, p: (f32, f32), spot: usize) -> Option<Action>;
    /// Sol tusa basildi.
    fn press(&mut self, _: &Ctx, _r: Rect, _p: (f32, f32)) {}
    fn drag(&mut self, _: &Ctx, _r: Rect, _p: (f32, f32)) -> Option<Action> {
        None
    }
    /// Bir kaydirici tutuluyor mu? Oyleyse tus nerede kalkarsa kalksin `release` cagrilir.
    fn grabbed(&self) -> bool {
        false
    }
    fn release(&mut self) -> Option<Action> {
        None
    }
    /// Tekerlek bu sayfada bir ise yariyor mu? Yaramiyorsa sekme degistirir.
    fn rolls(&self, _: &Ctx) -> bool {
        false
    }
    fn wheel(&mut self, _: &Ctx, _: i32) -> Option<Action> {
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Small,
    /// Ses seridi
    Level,
    Toast,
    Drop,
    Page(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hot {
    Tab(usize),
    Spot(usize),
    Close,
    Extra,
}

pub struct Island {
    pages: Vec<Box<dyn Page>>,
    page: usize,
    open: bool,
    /// Sekme en son ne zaman tekerlekle degisti?
    rolled: Option<std::time::Instant>,
    /// Icerik `from`dan `to`ya geciyor.
    from: Stage,
    to: Stage,
    mix: Spring,
    w: Spring,
    h: Spring,
    /// 0 = kapali, 1 = acik: kose, golge ve cam koyulugu buna baglidir.
    grow: Spring,
    fade: Spring,
    small: f32,
    measured: bool,
    /// Kapali adada sayac, raf ve mikrofon nerede (sola gore)
    parts: [Option<(f32, f32)>; 3],
    inside: bool,
    linger: f32,
    /// Farenin kapali adadaki yeri ve bekledigi sure; None = bu giriste acilmayacak
    dwell: Option<((f32, f32), f32)>,
    hot: Option<Hot>,
    /// Kapanirken de cizilebilsin diye saklanir.
    toast: Option<Toast>,
    files: usize,
    /// En son gosterilen ses degisimi ve seridin kalan suresi
    loud: u32,
    level: f32,
    face: Face,
    band: Band,
    mouse: Option<(f32, f32)>,
    fall: Fall,
}

/// Bostaki adanin yuzu.
struct Face {
    /// 0 = normal, 1 = guler yuz
    glad: Spring,
}

/// Goz hareketi kac saniye surer?
pub fn wink_time(kind: u32) -> f32 {
    [0.28, 0.62, 1.1, 0.5, 0.28][kind as usize % 5]
}
/// Yuzun kapladigi en
const EYES: f32 = 27.0;

impl Face {
    /// Iki gozun acikligi (0..1) ve bakis kaymasi.
    fn look(ctx: &Ctx) -> (f32, f32, f32) {
        let Some((kind, from)) = ctx.state.wink else { return (1.0, 1.0, 0.0) };
        let age = ctx.now.saturating_duration_since(from).as_secs_f32();
        let shut = |from: f32| {
            // Hizli kapanir, biraz yavas acilir.
            let t = age - from;
            if !(0.0..0.26).contains(&t) { 1.0 } else if t < 0.09 { 1.0 - t / 0.09 } else { (t - 0.09) / 0.17 }
        };
        match kind % 5 {
            // Iki kez
            1 => (shut(0.0).min(shut(0.34)), shut(0.0).min(shut(0.34)), 0.0),
            // Saga sola bakar
            2 => {
                let t = (age / wink_time(kind)).min(1.0);
                (1.0, 1.0, (t * std::f32::consts::TAU).sin() * 3.0)
            }
            // Tek goz
            3 => (1.0, if (0.09..0.33).contains(&age) { 0.0 } else { shut(0.0).min(shut(0.24)) }, 0.0),
            _ => (shut(0.0), shut(0.0), 0.0),
        }
    }

    fn paint(&self, ctx: &Ctx, c: &mut Canvas, x: f32, cy: f32) {
        // Gece yarisindan sonra gozler yarim acik durur.
        let sleepy = matches!(ctx.state.clock.hour, 0..=4);
        let (l, r, dx) = Self::look(ctx);
        let glad = self.glad.x.clamp(0.0, 1.0);
        for (n, open) in [l, r].into_iter().enumerate() {
            let cx = x + 5.0 + n as f32 * 13.0 + dx;
            if glad > 0.5 {
                let k = (glad - 0.5) * 2.0;
                let (w, h) = (4.2, 4.0 * k);
                c.line(&[(cx - w, cy + h * 0.5), (cx - w * 0.55, cy - h * 0.28), (cx, cy - h * 0.55), (cx + w * 0.55, cy - h * 0.28), (cx + w, cy + h * 0.5)], 2.3, WHITE);
                continue;
            }
            let open = open * if sleepy { 0.42 } else { 1.0 } * (1.0 - glad * 1.6);
            let h = (12.0 * open).max(2.2);
            let y = cy + if sleepy { 2.0 } else { 0.0 };
            c.fill(Rect::new(cx - 3.6, y - h / 2.0, 7.2, h), 3.6, c.ink(WHITE.a(0.95)));
        }
    }
}

impl Island {
    pub fn new(ctx: &Ctx) -> Self {
        let mut i = Self {
            pages: vec![Box::new(music::Music::new()), Box::new(count::Count), Box::new(shelf::Shelf::new()), Box::new(live::Live), Box::new(glance::Glance), Box::new(control::Control::new())],
            page: MUSIC,
            open: false,
            rolled: None,
            from: Stage::Small,
            to: Stage::Small,
            mix: Spring::new(1.0, 0.22, 0.0),
            w: Spring::new(0.0, 0.32, 0.2),
            h: Spring::new(PILL, 0.32, 0.22),
            grow: Spring::new(0.0, 0.3, 0.0),
            fade: Spring::new(1.0, 0.25, 0.0),
            small: 0.0,
            measured: false,
            parts: [None; 3],
            inside: false,
            linger: 0.0,
            dwell: None,
            hot: None,
            toast: None,
            files: ctx.state.shelf.len(),
            loud: ctx.state.loud,
            level: 0.0,
            face: Face { glad: Spring::new(0.0, 0.26, 0.1) },
            band: Band::default(),
            mouse: None,
            fall: Fall::default(),
        };
        i.changed(ctx);
        i.h.jump(i.h.target);
        i.fade.jump(1.0);
        i
    }

    #[cfg_attr(windows, allow(dead_code))]
    pub fn force_open(&mut self, ctx: &Ctx, page: usize) {
        (self.open, self.inside, self.page) = (true, true, page);
        self.settle(ctx);
    }

    /// Her ekranda ada varken dosyayla yalnizca ustune gelinen ilgilenir.
    fn dropped_here(ctx: &Ctx) -> bool {
        !ctx.cfg.islands || ctx.state.drop_at == ctx.at
    }

    fn stage(&self, ctx: &Ctx) -> Stage {
        if ctx.state.dropping.is_some() && Self::dropped_here(ctx) {
            Stage::Drop
        } else if self.open {
            Stage::Page(self.page)
        } else if ctx.state.toast.is_some() {
            Stage::Toast
        } else if self.level > 0.0 {
            Stage::Level
        } else {
            Stage::Small
        }
    }
    fn grabbed(&self) -> bool {
        matches!(self.to, Stage::Page(n) if self.pages[n].grabbed())
    }

    /// Duruma uygun bicime yonelir.
    fn settle(&mut self, ctx: &Ctx) {
        let to = self.stage(ctx);
        if to != self.to {
            self.from = self.to;
            self.to = to;
            self.mix.jump(0.0);
            self.mix.to(1.0);
            self.hot = None;
        }
        let (w, h) = self.size(ctx, to);
        let big = !matches!(to, Stage::Small | Stage::Level);
        self.w.to(w);
        self.h.to(h + if big && ctx.cfg.mac_island { NOTCH_TOP } else { 0.0 });
        self.grow.to(big as u8 as f32);
    }

    fn size(&self, ctx: &Ctx, s: Stage) -> (f32, f32) {
        match s {
            Stage::Small => (self.small, if ctx.cfg.mac_island { NOTCH_H } else { PILL }),
            Stage::Level => LEVEL,
            Stage::Toast => (TOAST.0, TOAST.1 + if self.long() { LINE } else { 0.0 }),
            Stage::Drop => DROP,
            Stage::Page(n) => (BIG.0, BIG.1 + self.pages[n].extra(ctx)),
        }
    }

    fn panel(&self, ctx: &Ctx) -> Rect {
        let (top, small) = if ctx.cfg.mac_island { (0.0, NOTCH_H) } else { (TOP, PILL) };
        let (w, h) = (self.w.x.max(PILL), self.h.x.max(small * 0.94));
        Rect::new((self.bounds(ctx).w - w) / 2.0, top, w, h)
    }

    /// Acik icerigin yerlesecegi alan. Ada acilip kapanirken icerik alt kenariyla birlikte kayar;
    /// boylece hicbir dugme adanin disina tasmaz.
    fn inner(&self, ctx: &Ctx, s: Stage) -> Rect {
        let r = self.panel(ctx);
        let top = if ctx.cfg.mac_island { NOTCH_TOP } else { 0.0 };
        let h = self.size(ctx, s).1;
        Rect::new(r.x, r.y + top + (r.h - top - h).min(0.0), r.w, h)
    }

    /// Bildirim tek satira sigmayacak kadar uzun mu?
    fn long(&self) -> bool {
        self.toast.as_ref().is_some_and(|t| t.body.chars().count() > 44)
    }

    fn sheet(r: Rect) -> Rect {
        Rect::new(r.x, r.y, r.w - TABS, BIG.1)
    }

    /// Gorunen sayfa dugmeleri ve yerleri.
    fn tabs(&self, ctx: &Ctx, r: Rect) -> Vec<(usize, (f32, f32))> {
        // Ozet en basta durur. Iki sutun, son sira tek kalabilir.
        let v = [GLANCE, MUSIC, COUNT, SHELF, GLANCE + 1, LIVE].into_iter().filter(|n| *n == self.page || self.pages[*n].shown(ctx));
        let v: Vec<usize> = v.collect();
        let rows = v.len().div_ceil(2) as f32;
        let x = r.x + r.w - TABS / 2.0 - 5.0;
        v.into_iter().enumerate().map(|(k, n)| (n, (x + if k % 2 == 0 { -13.5 } else { 13.5 }, r.y + BIG.1 / 2.0 + ((k / 2) as f32 - (rows - 1.0) / 2.0) * 34.0))).collect()
    }

    fn toast_extra(&self, r: Rect) -> Option<Rect> {
        self.toast.as_ref()?.extra.as_ref().map(|_| Rect::new(r.x + r.w - 104.0, r.y + r.h / 2.0 - 1.0, 90.0, 28.0))
    }

    fn toast_close(r: Rect) -> (f32, f32) {
        (r.x + r.w - 20.0, r.y + 20.0)
    }

    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hot> {
        let r = self.inner(ctx, self.to);
        let near = |k: (f32, f32), d: f32| (p.0 - k.0).abs() < d && (p.1 - k.1).abs() < d;
        match self.to {
            Stage::Page(n) => (self.tabs(ctx, r).into_iter())
                .find(|t| near(t.1, 13.4))
                .map(|t| Hot::Tab(t.0))
                .or_else(|| self.pages[n].spot(ctx, Self::sheet(r), p).map(Hot::Spot)),
            Stage::Toast if self.toast_extra(r).is_some_and(|q| q.has(p)) => Some(Hot::Extra),
            Stage::Toast => near(Self::toast_close(r), 13.0).then_some(Hot::Close),
            _ => None,
        }
    }

    /// Kapali adaya tiklaninca hangi sayfa acilsin?
    fn first(&self, ctx: &Ctx, p: (f32, f32)) -> usize {
        let x = p.0 - self.panel(ctx).x;
        for (part, page) in self.parts.iter().zip([COUNT, SHELF, LIVE]) {
            if part.is_some_and(|(a, b)| x >= a && x < b) {
                return page;
            }
        }
        match &ctx.state {
            s if s.media.is_some() => MUSIC,
            s if s.timer.is_some() => COUNT,
            s if !s.shelf.is_empty() => SHELF,
            _ => GLANCE,
        }
    }

    /// Kapali adayi yazar, kapladigi eni doner.
    fn paint_small(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect) -> f32 {
        let mac = ctx.cfg.mac_island;
        let cy = r.y + if mac { NOTCH_H } else { PILL } / 2.0;
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        self.parts = [None; 3];
        let mut x;
        // Birden cok sey varsa sarkinin adi kisalir.
        let tight = s.timer.is_some() || !s.shelf.is_empty();
        match &s.media {
            Some(m) => {
                music::art(c, m, Rect::new(r.x + 6.0, cy - 12.0, 24.0, 24.0), if mac { 7.0 } else { 12.0 });
                x = 40.0;
                // Sozler yalnizca ada acikken gorunur; kapaliyken sarkinin adi durur.
                let max = if tight { 160.0 } else { 230.0 };
                let w = c.own(|c| c.label_fit(&m.title, r.x + x, cy - 0.5, 13.5, Weight::SemiBold, WHITE, max));
                x += w;
                if !m.artist.is_empty() && w < max - 30.0 {
                    let s = format!(" · {}", m.artist);
                    x += c.label_fit(&s, r.x + x, cy - 0.5, 13.5, Weight::Medium, WHITE.a(0.68), max - w);
                }
                if mac && s.timer.is_none() {
                    let p = (r.x + x + 22.0, cy);
                    c.ring(p, 8.0, 2.4, m.fraction(ctx.now), WHITE.a(0.2), accent);
                    if !m.playing {
                        c.icon(Icon::Pause, p, 9.0, WHITE.a(0.9));
                    }
                    x += 30.0;
                }
            }
            None if s.timer.is_some() => x = 4.0,
            None => {
                x = 18.0;
                if ctx.cfg.face {
                    self.face.paint(ctx, c, r.x + x, cy);
                    x += EYES + 3.0;
                }
                let date = s.clock.date();
                x += c.label(s.hello.as_deref().unwrap_or(&date), r.x + x, cy, 13.5, Weight::SemiBold, WHITE.a(0.92));
            }
        }
        if let Some(t) = &s.timer {
            let from = x;
            let on = t.running();
            let p = (r.x + x + 20.0, cy);
            c.ring(p, 8.0, 2.4, t.fraction(ctx.now), WHITE.a(0.2), if on { accent } else { WHITE.a(0.55) });
            if !on {
                c.icon(Icon::Pause, p, 9.0, WHITE.a(0.9));
            }
            let l = c.text.line_tabular(&t.text(ctx.now), 13.5 * c.s, Weight::SemiBold);
            c.draw(&l, r.x + x + 34.0, cy, WHITE.a(if on { 1.0 } else { 0.66 }));
            x += 34.0 + l.width / c.s;
            if t.kind != Kind::Count && s.media.is_none() {
                let name = if t.kind == Kind::Focus { " · Odak" } else { " · Mola" };
                x += c.label(name, r.x + x, cy, 13.5, Weight::Medium, WHITE.a(0.68));
            }
            self.parts[0] = Some((from, x + 6.0));
        }
        if !s.shelf.is_empty() {
            let from = x + 6.0;
            c.icon(Icon::Tray, (r.x + x + 20.0, cy), 15.0, accent);
            let l = c.text.line_tabular(&s.shelf.len().to_string(), 12.5 * c.s, Weight::SemiBold);
            c.draw(&l, r.x + x + 31.0, cy, WHITE.a(0.9));
            x += 31.0 + l.width / c.s;
            self.parts[1] = Some((from, x + 18.0));
        }
        if live::busy(ctx) {
            let from = x + 5.0;
            let mic = if s.mic_off { Some((Icon::MicOff, MIC_OFF)) } else { s.mic_used().then_some((Icon::Mic, MIC)) };
            for (i, k) in [s.cam_used().then_some((Icon::Camera, CAM)), mic].into_iter().flatten() {
                c.icon(i, (r.x + x + 17.0, cy), 14.5, k);
                x += 20.0;
            }
            self.parts[2] = Some((from, x + 18.0));
        }
        if !mac {
            if let Some(m) = s.media.as_ref().filter(|m| m.dur > 0.5) {
                // Alt kenarda ince ilerleme cizgisi.
                let t = Rect::new(r.x + 40.0, r.y + PILL - 4.0, (r.w - 58.0).max(0.0), 2.0);
                c.fill(t, 1.0, WHITE.a(0.16));
                c.fill(Rect::new(t.x, t.y, (t.w * m.fraction(ctx.now)).max(2.0), 2.0), 1.0, accent);
            }
        }
        x + if s.media.is_some() && mac && !tight { 12.0 } else { 18.0 }
    }

    fn paint_toast(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let Some(t) = &self.toast else { return };
        let q = Rect::new(r.x + 16.0, r.y + r.h / 2.0 - 20.0, 40.0, 40.0);
        match &t.icon {
            Some(i) => c.image(i.as_ref().as_ref(), q, 9.0),
            None => {
                c.fill(q, 20.0, ctx.cfg.accent);
                c.icon(t.glyph, (q.cx(), q.cy()), 20.0, crate::gfx::Rgba(20, 16, 30, 1.0));
            }
        }
        let x = r.x + 70.0;
        let extra = self.toast_extra(r).zip(t.extra.as_ref());
        let full = r.w - 70.0 - 16.0;
        let w = if extra.is_some() { full - 96.0 } else { full };
        if let Some((q, (name, _))) = extra {
            c.fill(q, 14.0, WHITE.a(if self.hot == Some(Hot::Extra) { 0.26 } else { 0.14 }));
            center(c, name, q.cx(), q.cy(), 12.0, Weight::SemiBold, WHITE);
        }
        let more = ctx.state.toasts_more;
        let head = if more > 0 { format!("{} · {more} bildirim daha", t.app) } else { t.app.clone() };
        c.label_fit(&head, x, r.y + 18.0, 11.5, Weight::SemiBold, WHITE.a(0.56), full - 24.0);
        if t.body.is_empty() {
            c.label_fit(&t.title, x, r.y + 44.0, 15.0, Weight::Bold, WHITE, w);
        } else {
            c.label_fit(&t.title, x, r.y + 37.0, 14.5, Weight::Bold, WHITE, w);
            let lines = c.text.wrap(&t.body, 13.0 * c.s, Weight::Medium, w * c.s, if self.long() { 2 } else { 1 });
            for (n, l) in lines.iter().enumerate() {
                c.draw(l, x, r.y + 56.0 + n as f32 * LINE, WHITE.a(0.8));
            }
        }
        if self.inside {
            let k = Self::toast_close(r);
            c.fill(Rect::new(k.0 - 10.0, k.1 - 10.0, 20.0, 20.0), 10.0, WHITE.a(if self.hot == Some(Hot::Close) { 0.26 } else { 0.14 }));
            c.icon(Icon::Close, k, 9.5, WHITE.a(0.95));
        }
    }

    fn paint_level(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let Some(v) = ctx.state.volume else { return };
        let off = v.muted || v.level < 0.005;
        let icon = if off { Icon::VolMute } else if v.level < 0.45 { Icon::VolLow } else { Icon::VolHigh };
        let cy = r.y + if ctx.cfg.mac_island { NOTCH_H } else { LEVEL.1 } / 2.0;
        c.icon(icon, (r.x + 25.0, cy), 18.0, if off { MIC_OFF } else { WHITE });
        let t = Rect::new(r.x + 44.0, cy - 3.0, r.w - 104.0, 6.0);
        c.fill(t, 3.0, WHITE.a(0.18));
        if !off {
            c.fill(Rect { w: (t.w * v.level).max(6.0), ..t }, 3.0, ctx.cfg.accent);
        }
        let l = c.text.line_tabular(&if v.muted { "Sessiz".into() } else { format!("%{:.0}", v.level * 100.0) }, 13.0 * c.s, Weight::Bold);
        c.draw(&l, r.x + r.w - 16.0 - l.width / c.s, cy, WHITE);
    }

    fn paint_drop(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        let n = ctx.state.dropping.unwrap_or(self.files.max(1));
        c.fill(r.inset(9.0), 18.0, ctx.cfg.accent.a(0.2));
        c.icon(Icon::Tray, (r.cx(), r.y + 38.0), 28.0, ctx.cfg.accent);
        center(c, "Buraya bırak", r.cx(), r.y + 65.0, 14.5, Weight::Bold, WHITE);
        let s = if n > 1 { format!("{n} dosya") } else { "dosyan rafta beklesin".into() };
        center(c, &s, r.cx(), r.y + 82.0, 11.5, Weight::Medium, WHITE.a(0.66));
    }

    fn paint_page(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, n: usize) {
        let hot = |h: Option<Hot>| if let Some(Hot::Spot(s)) = h { Some(s) } else { None };
        self.pages[n].paint(ctx, c, Self::sheet(r), hot(self.hot));
        for (m, k) in self.tabs(ctx, r) {
            let p = &self.pages[m];
            let a = if m == n { 0.18 } else if self.hot == Some(Hot::Tab(m)) { 0.1 } else { 0.0 };
            c.fill(Rect::new(k.0 - 12.5, k.1 - 12.5, 25.0, 25.0), 12.5, WHITE.a(a));
            c.icon(p.icon(), k, 14.5, WHITE.a(if m == n { 1.0 } else { 0.55 }));
            if m != n && p.badge(ctx) {
                c.fill(Rect::new(k.0 + 5.5, k.1 - 10.0, 6.0, 6.0), 3.0, ctx.cfg.accent);
            }
        }
    }

    /// Hap tarzinda adanin ustunde bosluk var; icerik ancak sigacak kadar acilinca gorunur.
    fn room(&self, ctx: &Ctx, s: Stage) -> f32 {
        if matches!(s, Stage::Small | Stage::Level) || ctx.cfg.mac_island {
            return 1.0;
        }
        ((self.panel(ctx).h / self.size(ctx, s).1 - 0.78) / 0.2).clamp(0.0, 1.0)
    }

    fn paint_stage(&mut self, ctx: &Ctx, c: &mut Canvas, s: Stage) {
        match s {
            Stage::Small => {
                let r = self.panel(ctx);
                self.small = self.paint_small(ctx, c, r);
            }
            Stage::Level => self.paint_level(ctx, c, self.panel(ctx)),
            Stage::Toast => self.paint_toast(ctx, c, self.inner(ctx, s)),
            Stage::Drop => self.paint_drop(ctx, c, self.inner(ctx, s)),
            Stage::Page(n) => {
                let r = self.inner(ctx, s);
                self.paint_page(ctx, c, r, n);
            }
        }
    }
}

impl Surface for Island {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = (BIG.0 * 1.08 + 2.0 * PAD).round();
        let words = if ctx.cfg.lyrics { WORDS } else { 0.0 };
        Rect::new((ctx.screen.0 - w) / 2.0, 0.0, w, TOP + (BIG.1 + words) * 1.08 + PAD + 4.0)
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let mut fresh = false;
        for (n, p) in self.pages.iter_mut().enumerate() {
            let new = p.changed(ctx);
            fresh |= new && matches!(self.to, Stage::Small | Stage::Page(MUSIC)) && n == MUSIC;
        }
        if let Some(t) = &ctx.state.toast {
            fresh |= self.to == Stage::Toast && self.toast.as_ref().is_some_and(|o| o.id != t.id);
            self.toast = Some(t.clone());
        }
        if fresh {
            self.fade.jump(0.0);
            self.fade.to(1.0);
        }
        self.face.glad.to((ctx.state.hello.is_some() || self.inside) as u8 as f32);
        if ctx.state.loud != self.loud {
            (self.loud, self.level) = (ctx.state.loud, SHOW_LEVEL);
        }
        let files = ctx.state.shelf.len();
        if files > self.files && Self::dropped_here(ctx) {
            // Yeni dosya geldi: rafi biraz goster.
            (self.open, self.page, self.linger) = (true, SHELF, LINGER - SHOW_DROP);
        }
        self.files = files;
        self.measured = false;
        self.settle(ctx);
        true
    }

    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let mut m = false;
        if self.level > 0.0 {
            self.level -= dt;
            if self.level <= 0.0 {
                self.settle(ctx);
            }
            m = true;
        }
        if let Some((p, t)) = &mut self.dwell {
            *t += dt;
            if *t >= DWELL {
                let p = *p;
                self.dwell = None;
                if ctx.cfg.island_hover && !self.open && matches!(self.to, Stage::Small | Stage::Level) {
                    self.level = 0.0;
                    (self.page, self.open, self.linger) = (self.first(ctx, p), true, 0.0);
                    self.settle(ctx);
                }
            }
            m = true;
        }
        if self.open && !self.inside && !self.grabbed() {
            self.linger += dt;
            if self.linger > LINGER {
                self.open = false;
                self.settle(ctx);
            }
            m = true;
        }
        m |= self.fall.step(dt);
        let dt = dt * ctx.cfg.speed;
        m |= self.face.glad.step(dt);
        for p in &mut self.pages {
            m |= p.tick(dt);
        }
        m |= self.sings() && ctx.state.verse(ctx.now).is_some_and(|(_, l)| ctx.state.media.as_ref().is_some_and(|m| m.playing && lyrics::lively(l, m.elapsed(ctx.now))));
        m | self.w.step(dt) | self.h.step(dt) | self.grow.step(dt) | self.mix.step(dt) | self.fade.step(dt)
    }

    fn plays(&self, ctx: &Ctx) -> Option<u32> {
        (ctx.cfg.flurry && self.band.lively()).then_some(66)
    }
    fn play(&mut self, ctx: &Ctx, dt: f32) {
        let r = self.panel(ctx);
        self.band.play(dt, self.mouse.map(|p| (p.0 - r.x, p.1 - r.y - r.h)));
    }
    fn sings(&self) -> bool {
        self.to == Stage::Page(MUSIC)
    }

    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let was = self.inside;
        self.mouse = p;
        self.inside = p.is_some_and(|p| self.panel(ctx).inset(-6.0).has(p));
        if self.inside && was {
            self.linger = 0.0;
        }
        self.dwell = match (p.filter(|_| self.inside && !self.open), self.dwell) {
            (Some(p), None) if !was => Some((p, 0.0)),
            (Some(p), Some((_, t))) => Some((p, t)),
            _ => None,
        };
        if self.inside != was {
            self.face.glad.to((ctx.state.hello.is_some() || self.inside) as u8 as f32);
            if self.inside && ctx.cfg.flurry && ctx.decor().is_some() {
                let r = self.panel(ctx);
                self.fall.start(ctx.now, Rect::new(r.x + 8.0, r.y + r.h, r.w - 16.0, 6.0));
            }
        }
        let hot = p.and_then(|p| self.hit(ctx, p));
        let redraw = hot != self.hot || (was != self.inside && matches!(self.to, Stage::Toast | Stage::Small));
        self.hot = hot;
        redraw || (!self.inside && self.open)
    }

    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        // Bildirim tam basarken degistiyse yenisi acilmasin.
        mark(&(self.to, self.hit(ctx, p), self.panel(ctx).has(p), self.toast.as_ref().map(|t| t.id)))
    }

    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        match b {
            Button::Right => return Some(Action::MainMenu),
            Button::Middle => return ctx.state.media.is_some().then_some(Action::MediaToggle),
            Button::Left => {}
        }
        if let (Stage::Page(n), true) = (self.to, self.grabbed()) {
            return self.pages[n].release();
        }
        self.dwell = None;
        let hot = self.hit(ctx, p);
        let act = match (self.to, hot) {
            (Stage::Toast, Some(Hot::Close)) => Some(Action::ToastClose),
            (Stage::Toast, Some(Hot::Extra)) => Some(Action::ToastExtra),
            (Stage::Toast, _) => Some(Action::ToastOpen),
            (Stage::Drop, _) => None,
            (Stage::Small | Stage::Level, _) => {
                self.level = 0.0;
                (self.page, self.open, self.linger) = (self.first(ctx, p), true, 0.0);
                None
            }
            (Stage::Page(_), Some(Hot::Tab(n))) => {
                self.page = n;
                None
            }
            (Stage::Page(n), Some(Hot::Spot(s))) => {
                let r = Self::sheet(self.inner(ctx, self.to));
                self.pages[n].click(ctx, r, p, s)
            }
            (Stage::Page(_), _) => {
                self.open = false;
                None
            }
        };
        self.settle(ctx);
        act
    }

    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        if let Stage::Page(n) = self.to {
            let r = Self::sheet(self.inner(ctx, self.to));
            self.pages[n].press(ctx, r, p);
        }
        None
    }

    fn moved(&mut self) -> bool {
        self.grabbed()
    }

    fn cancel(&mut self, _: &Ctx) {
        self.pages.iter_mut().for_each(|p| drop(p.release()));
    }

    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        let Stage::Page(n) = self.to else { return None };
        let r = Self::sheet(self.inner(ctx, self.to));
        self.pages[n].drag(ctx, r, p)
    }

    /// Kapali adada ses, acik adada sekmeler. Sayac ve dolu raf tekerlegi kendisi kullanir; ama sekmeler
    /// arasinda gecerken oraya takilinmasin diye ancak kisa bir duraklamadan sonra.
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        let Stage::Page(n) = self.to else { return Some(Action::VolumeStep(steps)) };
        self.linger = 0.0;
        let r = self.inner(ctx, self.to);
        let rolling = self.rolled.is_some_and(|t| ctx.now.saturating_duration_since(t).as_secs_f32() < 0.7);
        if self.pages[n].rolls(ctx) && !rolling && p.0 < r.x + r.w - TABS {
            return self.pages[n].wheel(ctx, steps);
        }
        let all: Vec<usize> = self.tabs(ctx, r).into_iter().map(|t| t.0).collect();
        let at = all.iter().position(|m| *m == n)? as i32;
        self.page = all[(at - steps.signum()).rem_euclid(all.len() as i32) as usize];
        self.rolled = Some(ctx.now);
        self.settle(ctx);
        None
    }

    fn each_second(&self) -> bool {
        true
    }

    fn held(&self) -> bool {
        self.inside || self.open
    }

    fn shows_news(&self) -> bool {
        true
    }

    fn vitals(&self) -> bool {
        matches!(self.to, Stage::Page(n) if self.pages[n].vitals())
    }

    fn takes_files(&self) -> Option<super::Drops> {
        Some(super::Drops::Shelf)
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        if !self.measured {
            // Gorunmeden bir kez yaz: en, yazinin uzunlugundan bulunur.
            let r = self.panel(ctx);
            self.small = c.dry(|c| self.paint_small(ctx, c, r));
            if self.w.x == 0.0 {
                self.w.jump(self.small);
            }
            self.measured = true;
            self.settle(ctx);
        }
        let r = self.panel(ctx);
        let t = self.grow.x.clamp(0.0, 1.0);
        // Acikken yazi okunakli kalsin diye cam biraz koyulasir.
        let mut g = ctx.glass();
        g.tint.3 = lerp(g.tint.3, (g.tint.3 + 0.14).min(0.95), t);
        if ctx.cfg.mac_island {
            c.notch(r, lerp(15.0, 30.0, t), EAR, t);
        } else {
            c.glass(r, lerp(PILL / 2.0, 26.0, t), &ctx.back, &g);
            edge(c, Rect::new(r.x, 0.0, r.w, TOP));
        }
        if let Some(k) = ctx.decor() {
            c.on_dark(|c| self.fall.paint(c, k));
            let round = if ctx.cfg.mac_island { lerp(15.0, 30.0, t) } else { lerp(PILL / 2.0, 26.0, t) };
            c.on_dark(|c| {
                self.band.paint(c, k, r, round, true);
                self.band.shine(c, r, round, true);
            });
        }
        let (from, to, m, f) = (self.from, self.to, self.mix.x, self.fade.x);
        if m < 0.45 {
            c.with_alpha((1.0 - m * 2.2) * self.room(ctx, from), |c| self.paint_stage(ctx, c, from));
        }
        c.with_alpha((m - 0.4) / 0.6 * f * self.room(ctx, to), |c| self.paint_stage(ctx, c, to));
        if to == Stage::Small {
            // Saniyeler degisirken en de degisebilir (10:00 -> 9:59).
            self.settle(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dosyayla_yalnizca_ustune_gelinen_ada_ilgilenir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let i = Island::new(&c);
        (c.state.dropping, c.state.drop_at) = (Some(2), 1);
        assert!(i.stage(&c) == Stage::Small, "dosya obur ekranda");
        c.at = 1;
        assert!(i.stage(&c) == Stage::Drop);
        (c.at, c.cfg.islands) = (0, false);
        assert!(i.stage(&c) == Stage::Drop, "tek ada her zaman ilgilenir");
    }

    #[test]
    fn sus_buyuk_pencerenin_ustunde_de_gorunur() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.cfg.decor = super::super::decor::Style::Only(super::super::decor::Kind::Snow);
        // Adanin altindan sarkan beyaz piksel sayisi
        let mut white = |strip: bool| {
            c.strip = strip;
            let (mut i, mut text) = (Island::new(&c), crate::text::Text::new(&[], |_| None));
            let b = i.bounds(&c);
            let (w, h) = (b.w as u32, b.h as u32);
            let mut px = vec![0u8; (w * h * 4) as usize];
            for _ in 0..2 {
                px.fill(0);
                i.paint(&c, &mut Canvas::new(&mut px, w, h, 1.0, (b.x, 0.0), &mut text, &mut Default::default()).unwrap());
            }
            let r = i.panel(&c);
            px[((r.y + r.h) as u32 * w * 4) as usize..].chunks_exact(4).filter(|p| p[0] > 200 && p[3] > 200).count()
        };
        let free = white(false);
        assert!(free > 50 && white(true) == free, "{free}");
    }

    #[test]
    fn tekerlek_sekmeleri_gezer() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let mut i = Island::new(&c);
        assert_eq!(i.wheel(&c, (100.0, 20.0), 1), Some(Action::VolumeStep(1)), "kapaliyken ses");
        i.force_open(&c, MUSIC);
        let all: Vec<usize> = i.tabs(&c, i.inner(&c, i.to)).into_iter().map(|t| t.0).collect();
        let from = all.iter().position(|n| *n == MUSIC).unwrap();
        for k in 1..=all.len() {
            assert_eq!(i.wheel(&c, (100.0, 60.0), -1), None);
            assert!(i.to == Stage::Page(all[(from + k) % all.len()]), "{k}");
        }
        i.wheel(&c, (100.0, 60.0), 1);
        assert!(i.to == Stage::Page(all[(from + all.len() - 1) % all.len()]), "yukari cevirince geri");
        // Sayac calisirken: durup cevirince dakika, sekmelerin ustunde ya da gezerken sekme.
        c.state.timer = Some(crate::timer::Timer::new(crate::timer::Kind::Count, 10, c.now));
        i.force_open(&c, COUNT);
        i.rolled = None;
        assert_eq!(i.wheel(&c, (100.0, 60.0), 1), Some(Action::TimerAdd(1)));
        i.rolled = Some(c.now);
        assert_eq!(i.wheel(&c, (100.0, 60.0), -1), None);
        assert!(i.to != Stage::Page(COUNT));
    }
}
