//! Ada. Kapaliyken calan sarkiyi, sayaci ya da tarihi gosterir; haber gelince ve uzerine dosya
//! suruklenince bicim degistirir; tiklaninca sayfalarina acilir.
//!
//! Yeni sayfa eklemek icin: `Page` arayuzunu uygulayan bir dosya yaz, `Island::new` icindeki listeye ekle.

mod count;
mod live;
mod music;
mod shelf;

use super::bar::{CAM, MIC, MIC_OFF};
use super::{center, edge, mark, Button, Surface, PAD, PILL, TOP};
use crate::anim::{lerp, Spring};
use crate::gfx::{Canvas, Rect, WHITE};
use crate::icons::Icon;
use crate::lyrics;
use crate::state::{Action, Ctx, Toast};
use crate::text::Weight;
use crate::timer::Kind;

/// Acik sayfanin boyu; sagdaki `TABS` kadari sayfa dugmelerine ayrilir.
const BIG: (f32, f32) = (432.0, 128.0);
const TABS: f32 = 44.0;
const TOAST: (f32, f32) = (384.0, 76.0);
/// Bildirimin ikinci satiri
const LINE: f32 = 18.0;
const DROP: (f32, f32) = (300.0, 104.0);
/// Ses degisince gorunen serit ve suresi (saniye)
const LEVEL: (f32, f32) = (236.0, 40.0);
const SHOW_LEVEL: f32 = 1.4;
/// Mac tarzinda ada ekranin ustune yapisik; icerik bu kadar asagidan baslar.
const NOTCH_TOP: f32 = 6.0;
const NOTCH_H: f32 = 37.0;
const EAR: f32 = 9.0;
/// Fare ayrildiktan sonra kapanmadan onceki bekleme (saniye).
const LINGER: f32 = 0.35;
/// Dosya birakildiktan sonra raf bu kadar acik kalir.
const SHOW_DROP: f32 = 1.6;

const MUSIC: usize = 0;
const COUNT: usize = 1;
const SHELF: usize = 2;
const LIVE: usize = 3;
/// Sarki sozleri acikken muzik sayfasi bu kadar uzar.
const WORDS: f32 = 50.0;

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
    fn wheel(&mut self, _: &Ctx, steps: i32) -> Option<Action> {
        Some(Action::VolumeStep(steps))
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
    /// Kapali adada akan soz, bir onceki soz ve aralarindaki gecis
    verse: String,
    verse_old: String,
    turn: Spring,
    /// Sarki boyunca gorulen en uzun soz; ada her satirda daralip genislemesin.
    verse_w: f32,
    inside: bool,
    linger: f32,
    hot: Option<Hot>,
    /// Kapanirken de cizilebilsin diye saklanir.
    toast: Option<Toast>,
    files: usize,
    /// En son gosterilen ses degisimi ve seridin kalan suresi
    loud: u32,
    level: f32,
}

impl Island {
    pub fn new(ctx: &Ctx) -> Self {
        let mut i = Self {
            pages: vec![Box::new(music::Music::new()), Box::new(count::Count), Box::new(shelf::Shelf::new()), Box::new(live::Live)],
            page: MUSIC,
            open: false,
            from: Stage::Small,
            to: Stage::Small,
            mix: Spring::new(1.0, 0.3, 0.0),
            w: Spring::new(0.0, 0.36, 0.18),
            h: Spring::new(PILL, 0.36, 0.22),
            grow: Spring::new(0.0, 0.36, 0.0),
            fade: Spring::new(1.0, 0.25, 0.0),
            small: 0.0,
            measured: false,
            parts: [None; 3],
            verse: String::new(),
            verse_old: String::new(),
            turn: Spring::new(1.0, 0.36, 0.0),
            verse_w: 0.0,
            inside: false,
            linger: 0.0,
            hot: None,
            toast: None,
            files: ctx.state.shelf.len(),
            loud: ctx.state.loud,
            level: 0.0,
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

    fn stage(&self, ctx: &Ctx) -> Stage {
        if ctx.state.dropping.is_some() {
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
        let v: Vec<usize> = (0..self.pages.len()).filter(|n| *n == self.page || self.pages[*n].shown(ctx)).collect();
        let mid = (v.len() - 1) as f32 / 2.0;
        let step = if v.len() > 3 { 29.5 } else { 35.0 };
        let x = r.x + r.w - TABS / 2.0 - 3.0;
        v.into_iter().enumerate().map(|(k, n)| (n, (x, r.y + BIG.1 / 2.0 + (k as f32 - mid) * step))).collect()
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
                .find(|t| near(t.1, 15.0))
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
            s if s.timer.is_none() && !s.shelf.is_empty() => SHELF,
            _ => COUNT,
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
                if self.verse.is_empty() {
                    let max = if tight { 160.0 } else { 230.0 };
                    let from = x;
                    let k = self.turn.x.clamp(0.0, 1.0);
                    let w = c.label_fit(&m.title, r.x + x, cy - 0.5, 13.5, Weight::SemiBold, WHITE.a(k), max);
                    x += w;
                    if !m.artist.is_empty() && w < max - 30.0 {
                        let s = format!(" · {}", m.artist);
                        x += c.label_fit(&s, r.x + x, cy - 0.5, 13.5, Weight::Medium, WHITE.a(0.68 * k), max - w);
                    }
                    self.verse_w = self.verse_w.max(x - from);
                } else {
                    x += self.paint_verse(c, r.x + x, cy - 0.5, if tight { 230.0 } else { 340.0 });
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
                x += c.label(&s.clock.date(), r.x + x, cy, 13.5, Weight::SemiBold, WHITE.a(0.92));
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
                let t = Rect::new(r.x + 40.0, r.y + PILL - 5.0, (r.w - 58.0).max(0.0), 2.0);
                c.fill(t, 1.0, WHITE.a(0.16));
                c.fill(Rect::new(t.x, t.y, (t.w * m.fraction(ctx.now)).max(2.0), 2.0), 1.0, accent);
            }
        }
        x + if s.media.is_some() && mac && !tight { 12.0 } else { 18.0 }
    }

    /// Soylenen satir ortada durur; eskisi yukari kayip soner, yenisi alttan gelir.
    fn paint_verse(&mut self, c: &mut Canvas, x: f32, cy: f32, max: f32) -> f32 {
        let fit = |c: &mut Canvas, s: &str| {
            let l = c.text.line(s, 13.5 * c.s, Weight::SemiBold);
            // Uzun satir once kuculur, yine sigmazsa kesilir.
            if l.width <= max * c.s { l } else { c.text.line_fit(s, 12.0 * c.s, Weight::SemiBold, max * c.s) }
        };
        let new = fit(c, &self.verse);
        self.verse_w = self.verse_w.max(new.width / c.s).min(max);
        let (w, t) = (self.verse_w, self.turn.x.clamp(0.0, 1.0));
        let at = |l: &crate::text::Line, c: &Canvas| x + (w - l.width / c.s) / 2.0;
        if t < 0.98 && !self.verse_old.is_empty() {
            let old = fit(c, &self.verse_old);
            let p = at(&old, c);
            c.with_alpha(1.0 - t * 1.6, |c| c.draw(&old, p, cy - 9.0 * t, WHITE));
        }
        let p = at(&new, c);
        c.with_alpha(t, |c| c.draw(&new, p, cy + 9.0 * (1.0 - t), WHITE));
        w
    }

    /// Calan sarkinin o anki satirina gecer.
    fn follow(&mut self, ctx: &Ctx, new_song: bool) {
        if new_song {
            self.verse_w = 0.0;
        }
        let on = ctx.cfg.lyrics && ctx.state.media.as_ref().is_some_and(|m| m.playing);
        let now = ctx.state.verse(ctx.now).filter(|_| on).map_or("", |(n, l)| lyrics::text(l, n));
        if now != self.verse {
            self.verse_old = std::mem::replace(&mut self.verse, now.into());
            if self.verse.is_empty() != self.verse_old.is_empty() {
                self.verse_w = 0.0;
            }
            self.turn.jump(0.0);
            self.turn.to(1.0);
        }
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
            c.fill(Rect::new(k.0 - 14.0, k.1 - 14.0, 28.0, 28.0), 14.0, WHITE.a(a));
            c.icon(p.icon(), k, 15.5, WHITE.a(if m == n { 1.0 } else { 0.55 }));
            if m != n && p.badge(ctx) {
                c.fill(Rect::new(k.0 + 7.0, k.1 - 11.0, 6.0, 6.0), 3.0, ctx.cfg.accent);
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
        let mut song = false;
        for (n, p) in self.pages.iter_mut().enumerate() {
            let new = p.changed(ctx);
            song |= new && n == MUSIC;
            fresh |= new && matches!(self.to, Stage::Small | Stage::Page(MUSIC)) && n == MUSIC;
        }
        self.follow(ctx, song);
        if let Some(t) = &ctx.state.toast {
            fresh |= self.to == Stage::Toast && self.toast.as_ref().is_some_and(|o| o.id != t.id);
            self.toast = Some(t.clone());
        }
        if fresh {
            self.fade.jump(0.0);
            self.fade.to(1.0);
        }
        if ctx.state.loud != self.loud {
            (self.loud, self.level) = (ctx.state.loud, SHOW_LEVEL);
        }
        let files = ctx.state.shelf.len();
        if files > self.files {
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
        if self.open && !self.inside && !self.grabbed() {
            self.linger += dt;
            if self.linger > LINGER {
                self.open = false;
                self.settle(ctx);
            }
            m = true;
        }
        let dt = dt * ctx.cfg.speed;
        for p in &mut self.pages {
            m |= p.tick(dt);
        }
        m | self.turn.step(dt) | self.w.step(dt) | self.h.step(dt) | self.grow.step(dt) | self.mix.step(dt) | self.fade.step(dt)
    }

    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let was = self.inside;
        self.inside = p.is_some_and(|p| self.panel(ctx).inset(-6.0).has(p));
        if self.inside && was {
            self.linger = 0.0;
        }
        let hot = p.and_then(|p| self.hit(ctx, p));
        let redraw = hot != self.hot || (was != self.inside && self.to == Stage::Toast);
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

    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        match self.to {
            Stage::Page(n) => self.pages[n].wheel(ctx, steps),
            _ => Some(Action::VolumeStep(steps)),
        }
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
