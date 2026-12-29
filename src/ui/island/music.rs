//! Ada sayfasi: calan sarki.

use super::{Page, TABS, WORDS};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Media, Words};
use crate::text::Weight;
use crate::ui::center;

const BARS: usize = 34;
const LEFT: f32 = 122.0;

const PREV: usize = 0;
const TOGGLE: usize = 1;
const NEXT: usize = 2;
const SEEK: usize = 3;
const LYRICS: usize = 4;

pub struct Music {
    key: String,
    bars: [f32; BARS],
    /// Soylenen satir ve bir sonrakine gecis
    line: Option<usize>,
    turn: Spring,
    /// Fareyle tutulan yer, 0..1; birakinca oraya atlanir.
    seek: Option<f32>,
    /// Kapagin baskin rengi ve hangi kapaktan alindigi
    tone: Option<Rgba>,
    from: usize,
}

/// Kapagin adada yayilan isigi. Renksiz kapakta isik olmaz.
fn tone(m: &Option<Media>) -> (Option<Rgba>, usize) {
    let Some(a) = m.as_ref().and_then(|m| m.art.as_ref()) else { return (None, 0) };
    // Pikseller BGRA durur.
    let hue = crate::theme::dominant(a.pixels().iter().step_by(7).map(|p| (p.blue(), p.green(), p.red())));
    (hue.map(crate::theme::bright), std::sync::Arc::as_ptr(a) as usize)
}

fn key(m: &Option<Media>) -> String {
    m.as_ref().map(|m| format!("{}\n{}", m.title, m.artist)).unwrap_or_default()
}

pub fn time(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

fn track(r: Rect) -> Rect {
    Rect::new(r.x + LEFT, r.y + 60.0, r.w - LEFT - 14.0, 22.0)
}

fn place(r: Rect, p: (f32, f32)) -> f32 {
    let t = track(r);
    ((p.0 - t.x) / t.w).clamp(0.0, 1.0)
}

fn words_at(r: Rect) -> (f32, f32) {
    (r.x + r.w - 20.0, r.y + 24.0)
}

fn button(r: Rect, n: usize) -> (f32, f32) {
    (r.x + LEFT + (r.w - LEFT - 14.0) / 2.0 + (n as f32 - 1.0) * 42.0, r.y + 102.0)
}

impl Music {
    pub fn new() -> Self {
        Self { key: "\0".into(), bars: [0.5; BARS], line: None, turn: Spring::new(1.0, 0.36, 0.0), seek: None, tone: None, from: 0 }
    }
}

impl Page for Music {
    fn icon(&self) -> Icon {
        Icon::Music
    }

    fn extra(&self, ctx: &Ctx) -> f32 {
        if ctx.cfg.lyrics && ctx.state.media.is_some() { WORDS } else { 0.0 }
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.turn.step(dt)
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let line = ctx.state.verse(ctx.now).map(|v| v.0);
        if line != self.line {
            self.line = line;
            self.turn.jump(0.0);
            self.turn.to(1.0);
        }
        let art = ctx.state.media.as_ref().and_then(|m| m.art.as_ref()).map_or(0, |a| std::sync::Arc::as_ptr(a) as usize);
        if art != self.from {
            (self.tone, self.from) = tone(&ctx.state.media);
        }
        let k = key(&ctx.state.media);
        if k == self.key {
            return false;
        }
        // Sarkiya ozgu, her seferinde ayni cikan dalga bicimi.
        let mut h = k.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        for (n, b) in self.bars.iter_mut().enumerate() {
            h ^= h << 13;
            h ^= h >> 7;
            h ^= h << 17;
            let wave = 0.5 + 0.5 * (n as f32 * 0.55).sin();
            *b = 0.2 + 0.8 * (0.45 * wave + 0.55 * ((h >> 40) as f32 / (1u64 << 24) as f32));
        }
        self.key = k;
        true
    }

    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        let m = ctx.state.media.as_ref()?;
        let b = words_at(r);
        if (p.0 - b.0).abs() < 15.0 && (p.1 - b.1).abs() < 15.0 {
            return Some(LYRICS);
        }
        for n in [PREV, TOGGLE, NEXT] {
            let b = button(r, n);
            if (p.0 - b.0).abs() < 18.0 && (p.1 - b.1).abs() < 16.0 {
                return Some(n);
            }
        }
        (m.can_seek && m.dur > 0.5 && track(r).has(p)).then_some(SEEK)
    }

    fn press(&mut self, ctx: &Ctx, r: Rect, p: (f32, f32)) {
        self.seek = (self.spot(ctx, r, p) == Some(SEEK)).then(|| place(r, p));
    }

    fn drag(&mut self, _: &Ctx, r: Rect, p: (f32, f32)) -> Option<Action> {
        if self.seek.is_some() {
            self.seek = Some(place(r, p));
        }
        None
    }

    fn grabbed(&self) -> bool {
        self.seek.is_some()
    }

    fn release(&mut self) -> Option<Action> {
        self.seek.take().map(Action::MediaSeek)
    }

    fn click(&mut self, _: &Ctx, _: Rect, _: (f32, f32), spot: usize) -> Option<Action> {
        Some(match spot {
            PREV => Action::MediaPrev,
            TOGGLE => Action::MediaToggle,
            NEXT => Action::MediaNext,
            LYRICS => Action::ToggleLyrics,
            _ => return None,
        })
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let Some(m) = &ctx.state.media else {
            c.icon(Icon::Music, (r.cx(), r.y + 52.0), 26.0, WHITE.a(0.5));
            return center(c, "Şu an çalan bir şey yok", r.cx(), r.y + 84.0, 13.0, Weight::Medium, WHITE.a(0.66));
        };
        let cover = Rect::new(r.x + 14.0, r.y + 14.0, 94.0, 100.0);
        if let Some(k) = self.tone {
            // Kapaktan adaya yayilan renk
            let up = if ctx.cfg.mac_island { 40.0 } else { -1.0 };
            let all = Rect::new(r.x + 1.0, r.y - up, r.w + TABS - 2.0, r.h + self.extra(ctx) + up - 1.0);
            c.glow_in(all, 25.0, (cover.cx(), cover.cy()), 300.0, k.a(0.62));
            c.glow_in(all, 25.0, (r.x + r.w - 10.0, r.y - 10.0), 190.0, k.a(0.42));
        }
        art(c, m, cover, 14.0);
        let x = r.x + LEFT;
        let w = r.w - LEFT - 14.0;
        c.label_fit(&m.title, x, r.y + 24.0, 16.0, Weight::Bold, WHITE, w - 30.0);
        let k = words_at(r);
        if hot == Some(LYRICS) {
            c.fill(Rect::new(k.0 - 14.0, k.1 - 14.0, 28.0, 28.0), 14.0, WHITE.a(0.15));
        }
        c.icon(Icon::Quotes, k, 15.0, if ctx.cfg.lyrics { ctx.cfg.accent } else { WHITE.a(0.6) });
        let mut room = w;
        if let Some(h) = &ctx.state.headset {
            // Bagli kulakligin sarji
            let l = c.text.line_tabular(&format!("%{}", h.percent), 12.0 * c.s, Weight::SemiBold);
            let q = x + w - l.width / c.s;
            let ink = if h.percent <= 20 { crate::ui::bar::MIC_OFF } else { WHITE.a(0.72) };
            c.draw(&l, q, r.y + 44.5, ink);
            c.icon(Icon::Headphones, (q - 11.0, r.y + 44.0), 14.0, ink);
            room = q - 26.0 - x;
        }
        let by = if m.artist.is_empty() { "Bilinmeyen sanatçı" } else { &m.artist };
        c.label_fit(by, x, r.y + 44.0, 13.0, Weight::Medium, WHITE.a(0.66), room);

        let t = track(r);
        let f = self.seek.unwrap_or(m.fraction(ctx.now));
        let step = t.w / BARS as f32;
        for (n, h) in self.bars.iter().enumerate() {
            let bh = 4.0 + 14.0 * h;
            let q = Rect::new(t.x + n as f32 * step, t.cy() - bh / 2.0, (step - 2.6).max(1.5), bh);
            let done = ((f * BARS as f32) - n as f32).clamp(0.0, 1.0);
            c.fill(q, 2.0, WHITE.a(0.24));
            if done > 0.0 {
                c.fill(q, 2.0, ctx.cfg.accent.a(done));
            }
        }
        let ink = WHITE.a(0.62);
        let size = 11.5 * c.s;
        let y = r.y + 102.0;
        let a = c.text.line_tabular(&time(self.seek.map_or(m.position(ctx.now), |f| f as f64 * m.dur)), size, Weight::SemiBold);
        c.draw(&a, x, y, if self.seek.is_some() { WHITE } else { ink });
        if m.dur > 0.5 {
            let b = c.text.line_tabular(&time(m.dur), size, Weight::SemiBold);
            c.draw(&b, x + w - b.width / c.s, y, ink);
        }
        for (n, i) in [Icon::Prev, if m.playing { Icon::Pause } else { Icon::Play }, Icon::Next].into_iter().enumerate() {
            let p = button(r, n);
            if hot == Some(n) {
                c.fill(Rect::new(p.0 - 15.0, p.1 - 15.0, 30.0, 30.0), 15.0, WHITE.a(0.15));
            }
            c.icon(i, p, if n == TOGGLE { 21.0 } else { 17.0 }, WHITE.a(0.95));
        }
        if ctx.cfg.lyrics {
            self.paint_words(ctx, c, Rect::new(r.x + 16.0, r.y + r.h, r.w + TABS - 32.0, WORDS));
        }
    }
}

impl Music {
    /// Altta bir onceki, soylenen ve sonraki satir.
    fn paint_words(&self, ctx: &Ctx, c: &mut Canvas, r: Rect) {
        c.fill(Rect::new(r.x, r.y - 3.0, r.w, 1.0), 0.0, WHITE.a(0.10));
        let lines = match &ctx.state.words {
            Words::Lines(l) => l,
            w => {
                let t = match w {
                    Words::Missing => "Bu şarkının sözleri bulunamadı",
                    Words::Failed => "Sözlere ulaşılamadı, internete bak",
                    _ => "Sözler aranıyor…",
                };
                return center(c, t, r.cx(), r.y + 34.0, 13.0, Weight::Medium, WHITE.a(0.6));
            }
        };
        let t = self.turn.x.clamp(0.0, 1.0);
        let shift = (1.0 - t) * 22.0;
        let mut put = |n: usize, y: f32, size: f32, w: Weight, a: f32| {
            let Some(l) = lines.get(n) else { return };
            if l.text.is_empty() {
                return c.icon(Icon::Music, (r.cx(), y), size, ctx.cfg.accent.a(a));
            }
            let mut z = size;
            let mut k = c.text.line(&l.text, z * c.s, w);
            if k.width > r.w * c.s {
                z = 12.0;
                k = c.text.line_fit(&l.text, z * c.s, w, r.w * c.s);
            }
            c.draw(&k, r.cx() - k.width / c.s / 2.0, y, WHITE.a(a));
        };
        let next = match self.line {
            Some(n) => {
                if n > 0 {
                    put(n - 1, r.y + 12.0 + shift, 12.5, Weight::Medium, 0.42);
                }
                put(n, r.y + 34.0 + shift, 14.5, Weight::Bold, 0.5 + 0.5 * t);
                n + 1
            }
            None => 0,
        };
        put(next, r.y + 56.0 + shift, 12.5, Weight::Medium, 0.5 * t);
    }
}

pub fn art(c: &mut Canvas, m: &Media, q: Rect, radius: f32) {
    match &m.art {
        Some(a) => c.image(a.as_ref().as_ref(), q, radius),
        None => {
            c.fill_gradient(q, radius, WHITE.a(0.26), WHITE.a(0.10));
            c.icon(Icon::Music, (q.cx(), q.cy()), q.w * 0.5, WHITE.a(0.9));
        }
    }
}
