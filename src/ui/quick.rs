//! Hizli ayarlar: ses, parlaklik, karanlik mod, ekran goruntusu, kilit ve guc.

use super::{panel_glass, Button, Key, Surface, PAD, PILL, TOP};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel, Power};
use crate::text::Weight;

const W: f32 = 340.0;
const IN: f32 = 14.0;
const TILE: f32 = 58.0;
const ROWS: f32 = 5.0;
const SLIDE: f32 = 40.0;
const POWER: f32 = 44.0;
const RED: Rgba = Rgba(255, 105, 115, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Dark,
    Mute,
    Net,
    Shot,
    Themes,
    Desk,
    Game,
    Mixer,
    Mic,
    Read,
    Volume(f32),
    Bright(f32),
    Pow(Power),
}

pub struct Quick {
    mouse: Option<(f32, f32)>,
    /// Surukleme hangi kaydiricida basladiysa orada kalir.
    grab: Option<bool>,
    confirm: Option<Power>,
}

const POWERS: [(Power, Icon, &str); 4] = [
    (Power::Lock, Icon::Lock, "Kilitle"),
    (Power::Sleep, Icon::Sleep, "Uyut"),
    (Power::Restart, Icon::Restart, "Yeniden başlat"),
    (Power::Off, Icon::Power, "Kapat"),
];

impl Quick {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, grab: None, confirm: None }
    }
    fn height(ctx: &Ctx) -> f32 {
        let slides = 1.0 + ctx.state.brightness.is_some() as u8 as f32;
        IN * 2.0 + ROWS * (TILE + 10.0) - 10.0 + slides * (SLIDE + 10.0) + 12.0 + POWER + 16.0
    }
    fn panel(&self, ctx: &Ctx) -> Rect {
        Rect::new(PAD, 6.0, W, Self::height(ctx))
    }
    fn tile(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN - 10.0) / 2.0;
        let (col, row) = ((n % 2) as f32, (n / 2) as f32);
        Rect::new(r.x + IN + col * (w + 10.0), r.y + IN + row * (TILE + 10.0), w, TILE)
    }
    fn slider(r: Rect, n: usize) -> Rect {
        let y = r.y + IN + ROWS * (TILE + 10.0) + n as f32 * (SLIDE + 10.0);
        Rect::new(r.x + IN, y, W - 2.0 * IN, SLIDE)
    }
    fn power(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN - 30.0) / 4.0;
        Rect::new(r.x + IN + n as f32 * (w + 10.0), r.y + r.h - POWER - IN - 16.0, w, POWER)
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel(ctx);
        for (n, h) in [Hit::Dark, Hit::Mute, Hit::Net, Hit::Shot, Hit::Themes, Hit::Desk, Hit::Game, Hit::Mixer, Hit::Mic, Hit::Read].into_iter().enumerate() {
            if Self::tile(r, n).has(p) {
                return Some(h);
            }
        }
        if Self::slider(r, 0).has(p) {
            return Some(Hit::Volume(value(Self::slider(r, 0), p.0)));
        }
        if ctx.state.brightness.is_some() && Self::slider(r, 1).has(p) {
            return Some(Hit::Bright(value(Self::slider(r, 1), p.0)));
        }
        (0..4).find(|n| Self::power(r, *n).has(p)).map(|n| Hit::Pow(POWERS[n].0))
    }
}

impl Surface for Quick {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        Rect::new(ctx.screen.0 - w + PAD - 12.0, TOP + PILL + 2.0, w, Self::height(ctx) + 30.0)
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
            self.grab = match self.hit(ctx, p) {
                Some(Hit::Volume(_)) => Some(false),
                Some(Hit::Bright(_)) => Some(true),
                _ => None,
            };
        }
        let r = self.panel(ctx);
        self.grab.map(|bright| {
            let v = value(Self::slider(r, bright as usize), p.0);
            if bright { Action::SetBrightness(v) } else { Action::SetVolume(v) }
        })
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if self.grab.take().is_some() || b != Button::Left {
            return None;
        }
        let h = self.hit(ctx, p);
        let was = self.confirm.take();
        Some(match h? {
            Hit::Dark => Action::ToggleDark,
            Hit::Mute => Action::VolumeMute,
            Hit::Net => Action::WindowsQuick,
            Hit::Shot => Action::Screenshot,
            Hit::Themes => Action::Panel(Panel::Themes),
            Hit::Desk => Action::ToggleDesk,
            Hit::Game => Action::ToggleGame,
            Hit::Mixer => Action::Panel(Panel::Mixer),
            Hit::Mic => Action::ToggleMic,
            Hit::Read => Action::ReadScreen,
            Hit::Volume(_) | Hit::Bright(_) => return None,
            // Kapatma ve yeniden baslatma yanlislikla basilmasin diye iki tiklama ister.
            Hit::Pow(k @ (Power::Off | Power::Restart)) if was != Some(k) => {
                self.confirm = Some(k);
                return None;
            }
            Hit::Pow(k) => Action::Power(k),
        })
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        Some(Action::VolumeStep(steps))
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        {
            c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
            let muted = s.volume.is_some_and(|v| v.muted);
            let tiles = [
                (Icon::Moon, "Karanlık mod", if s.dark { "Açık" } else { "Kapalı" }, s.dark, Hit::Dark),
                (if muted { Icon::VolMute } else { Icon::VolHigh }, "Ses", if muted { "Sessizde" } else { "Açık" }, !muted && s.volume.is_some(), Hit::Mute),
                (Icon::Wifi, "Ağ ve Bluetooth", "Windows ayarı", false, Hit::Net),
                (Icon::Shot, "Ekran görüntüsü", "Alan seç", false, Hit::Shot),
                (Icon::Palette, "Temalar", crate::theme::current(&ctx.cfg), false, Hit::Themes),
                (Icon::Grid, "Simgeler", if s.desk_icons { "Masaüstünde açık" } else { "Gizli" }, s.desk_icons, Hit::Desk),
                (Icon::Gamepad, "Oyun modu", if s.game { "Açık" } else if ctx.cfg.auto_game { "Kendiliğinden" } else { "Kapalı" }, s.game, Hit::Game),
                (Icon::Sliders, "Sesler", "Uygulama başına", false, Hit::Mixer),
                (if s.mic_off { Icon::MicOff } else { Icon::Mic }, "Mikrofon", if s.mic_off { "Susturuldu" } else { "Açık" }, !s.mic_off, Hit::Mic),
                (Icon::Scan, "Yazı kopyala", "Ekrandan seç", false, Hit::Read),
            ];
            for (n, (icon, name, sub, on, h)) in tiles.into_iter().enumerate() {
                let q = Self::tile(r, n);
                c.fill(q, 16.0, WHITE.a(if hot == Some(h) { 0.14 } else { 0.08 }));
                let k = (q.x + 25.0, q.cy());
                c.fill(Rect::new(k.0 - 15.0, k.1 - 15.0, 30.0, 30.0), 15.0, if on { accent } else { WHITE.a(0.12) });
                c.icon(icon, k, 16.0, if on { Rgba(20, 16, 30, 1.0) } else { WHITE.a(0.9) });
                c.label_fit(name, q.x + 48.0, q.cy() - 8.0, 12.5, Weight::SemiBold, WHITE, q.w - 54.0);
                c.label_fit(sub, q.x + 48.0, q.cy() + 9.0, 11.0, Weight::Medium, WHITE.a(0.6), q.w - 54.0);
            }
            let vol = s.volume.map_or(0.0, |v| v.level);
            slider(c, Self::slider(r, 0), Icon::VolHigh, "", vol, if muted { WHITE.a(0.35) } else { accent });
            if let Some(b) = s.brightness {
                slider(c, Self::slider(r, 1), Icon::Sun, "", b, WHITE.a(0.85));
            }
            let mut hint = None;
            for (n, (p, icon, name)) in POWERS.into_iter().enumerate() {
                let q = Self::power(r, n);
                let sure = self.confirm == Some(p);
                let over = hot == Some(Hit::Pow(p));
                c.fill(q, 14.0, if sure { RED.a(0.85) } else { WHITE.a(if over { 0.15 } else { 0.08 }) });
                c.icon(icon, (q.cx(), q.cy()), 17.0, WHITE.a(0.94));
                if over && hint.is_none() {
                    hint = Some(name.to_string());
                }
                if sure {
                    hint = Some(format!("{name}: emin misin? Bir daha bas."));
                }
            }
            if let Some(t) = hint {
                let l = c.text.line(&t, 11.5 * c.s, Weight::SemiBold);
                c.draw(&l, r.cx() - l.width / c.s / 2.0, r.y + r.h - 15.0, WHITE.a(0.72));
            }
        }
    }
}

/// Farenin kaydirici uzerindeki yeri, 0..1.
pub fn value(q: Rect, x: f32) -> f32 {
    // Kenarlara rahat ulasilsin diye uclar biraz icerde.
    ((x - q.x - 8.0) / (q.w - 16.0)).clamp(0.0, 1.0)
}

pub fn slider(c: &mut Canvas, q: Rect, icon: Icon, name: &str, v: f32, col: Rgba) {
    c.fill(q, 14.0, WHITE.a(0.08));
    let w = 8.0 + (q.w - 16.0) * v + 8.0;
    // Cok kisa dolgu yuvarlak koseye sigmaz; en az kose kadar olsun.
    c.fill(Rect::new(q.x, q.y, w.max(28.0), q.h), 14.0, col);
    let dark = Rgba(20, 16, 30, 0.9);
    c.icon(icon, (q.x + 20.0, q.cy()), 17.0, if w > 36.0 { dark } else { WHITE.a(0.9) });
    if !name.is_empty() {
        c.label(name, q.x + 38.0, q.cy(), 12.5, Weight::SemiBold, if w > 116.0 { dark } else { WHITE.a(0.9) });
    }
    let l = c.text.line_tabular(&format!("%{:.0}", v * 100.0), 12.5 * c.s, Weight::Bold);
    let x = q.x + q.w - 14.0 - l.width / c.s;
    c.draw(&l, x, q.cy(), if w > q.w - 10.0 { dark } else { WHITE.a(0.9) });
}
