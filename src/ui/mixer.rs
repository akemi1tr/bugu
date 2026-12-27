//! Ses paneli: ustte ana ses, altinda ses cikaran her uygulama icin bir kaydirici.

use super::quick::{slider, value};
use super::{center, panel_glass, Button, Key, Surface, PAD, PILL, TOP};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Voice};
use crate::text::Weight;

const W: f32 = 340.0;
const IN: f32 = 14.0;
const HEAD: f32 = 40.0;
const SLIDE: f32 = 40.0;
const STEP: f32 = SLIDE + 8.0;
/// En fazla bu kadar uygulama gosterilir.
const MAX: usize = 9;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    /// None = ana ses
    Icon(Option<usize>),
    Slide(Option<usize>),
}

pub struct Mixer {
    mouse: Option<(f32, f32)>,
    /// Suruklenen kaydirici: anahtar ("" = ana ses). Sira degisse de dogru uygulamada kalir.
    grab: Option<String>,
}

impl Mixer {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, grab: None }
    }
    fn voices(ctx: &Ctx) -> &[Voice] {
        let v = &ctx.state.voices;
        &v[..v.len().min(MAX)]
    }
    fn panel(ctx: &Ctx) -> Rect {
        let n = Self::voices(ctx).len();
        let list = if n == 0 { 44.0 } else { 12.0 + n as f32 * STEP - 8.0 };
        Rect::new(PAD, 6.0, W, HEAD + SLIDE + list + IN)
    }
    fn row(r: Rect, n: Option<usize>) -> Rect {
        let y = r.y + HEAD + n.map_or(0.0, |n| STEP + 4.0 + n as f32 * STEP);
        Rect::new(r.x + IN, y, W - 2.0 * IN, SLIDE)
    }
    fn hit(ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = Self::panel(ctx);
        let n = std::iter::once(None).chain((0..Self::voices(ctx).len()).map(Some)).find(|n| Self::row(r, *n).has(p))?;
        Some(if p.0 < r.x + IN + 38.0 { Hit::Icon(n) } else { Hit::Slide(n) })
    }
}

impl Surface for Mixer {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        // Uygulama gelip gittikce pencere degil yalnizca panel boy degistirir.
        let h = HEAD + SLIDE + 12.0 + MAX as f32 * STEP + IN + 30.0;
        Rect::new(ctx.screen.0 - w + PAD - 12.0, TOP + PILL + 2.0, w, h)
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
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        if self.grab.is_none() {
            self.grab = match Self::hit(ctx, p) {
                Some(Hit::Slide(None)) => Some(String::new()),
                Some(Hit::Slide(Some(n))) => Some(Self::voices(ctx)[n].key.clone()),
                _ => None,
            };
        }
        let k = self.grab.as_ref()?;
        let v = value(Self::row(Self::panel(ctx), None), p.0);
        Some(if k.is_empty() { Action::SetVolume(v) } else { Action::SetAppVolume(k.clone(), v) })
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if self.grab.take().is_some() || b != Button::Left {
            return None;
        }
        match Self::hit(ctx, p)? {
            Hit::Icon(None) => Some(Action::VolumeMute),
            Hit::Icon(Some(n)) => Some(Action::ToggleAppMute(Self::voices(ctx)[n].key.clone())),
            Hit::Slide(_) => None,
        }
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        match Self::hit(ctx, p)? {
            Hit::Icon(Some(n)) | Hit::Slide(Some(n)) => {
                let v = &Self::voices(ctx)[n];
                Some(Action::SetAppVolume(v.key.clone(), (v.level + steps as f32 * 0.02).clamp(0.0, 1.0)))
            }
            _ => Some(Action::VolumeStep(steps)),
        }
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel(ctx);
        let hot = self.mouse.and_then(|p| Self::hit(ctx, p));
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        c.label("Sesler", r.x + IN + 4.0, r.y + 21.0, 14.5, Weight::Bold, WHITE);
        let dark = Rgba(20, 16, 30, 0.9);
        let mute = |c: &mut Canvas, n: Option<usize>, q: Rect| {
            if hot == Some(Hit::Icon(n)) {
                c.fill(Rect::new(q.x + 5.0, q.cy() - 15.0, 30.0, 30.0), 15.0, WHITE.a(0.18));
            }
        };
        let v = ctx.state.volume;
        let off = v.is_none_or(|v| v.muted);
        let q = Self::row(r, None);
        slider(c, q, if off { Icon::VolMute } else { Icon::VolHigh }, "Ana ses", v.map_or(0.0, |v| v.level), if off { WHITE.a(0.35) } else { ctx.cfg.accent });
        mute(c, None, q);
        let list = Self::voices(ctx);
        if list.is_empty() {
            if !ctx.state.voices_ready {
                return;
            }
            return center(c, "Şu an ses çıkaran bir uygulama yok", r.cx(), r.y + HEAD + SLIDE + 26.0, 12.5, Weight::Medium, WHITE.a(0.62));
        }
        for (n, v) in list.iter().enumerate() {
            let q = Self::row(r, Some(n));
            c.fill(q, 14.0, WHITE.a(0.08));
            let w = (8.0 + (q.w - 16.0) * v.level + 8.0).max(28.0);
            // Susturulan ya da su an calmayan uygulama soluk durur.
            let a = if v.muted { 0.10 } else if v.live { 0.34 } else { 0.2 };
            c.fill(Rect::new(q.x, q.y, w, q.h), 14.0, WHITE.a(a));
            let k = Rect::new(q.x + 9.0, q.cy() - 11.0, 22.0, 22.0);
            c.with_alpha(if v.muted { 0.35 } else { 1.0 }, |c| match &v.icon {
                Some(i) => c.image(i.as_ref().as_ref(), k, 0.0),
                None => c.icon(Icon::Speaker, (k.cx(), k.cy()), 18.0, WHITE.a(0.9)),
            });
            mute(c, Some(n), q);
            if v.muted {
                c.fill(Rect::new(k.x + 11.0, k.y + 10.0, 15.0, 15.0), 7.5, dark);
                c.icon(Icon::VolMute, (k.x + 18.5, k.y + 17.5), 10.0, WHITE);
            }
            let ink = WHITE.a(if v.muted { 0.5 } else { 0.95 });
            c.label_fit(&v.name, q.x + 40.0, q.cy(), 13.0, Weight::SemiBold, ink, q.w - 100.0);
            let s = if v.muted { "Sessiz".into() } else { format!("%{:.0}", v.level * 100.0) };
            let l = c.text.line_tabular(&s, 12.5 * c.s, Weight::Bold);
            c.draw(&l, q.x + q.w - 14.0 - l.width / c.s, q.cy(), ink);
        }
    }
}
