//! Ust bar: solda etkin uygulama, sagda durum simgeleri ve saat.

use super::{Button, Surface, PAD, PILL, TOP};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Net, Panel};
use crate::text::Weight;
use crate::weather;

const SIDE: f32 = 12.0;
/// Mikrofon, kamera ve susturulmus mikrofonun renkleri; adada da ayni.
pub const MIC: Rgba = Rgba(255, 170, 60, 1.0);
pub const CAM: Rgba = Rgba(80, 220, 120, 1.0);
pub const MIC_OFF: Rgba = Rgba(255, 105, 115, 1.0);

pub struct Active {
    width: Spring,
    fade: Spring,
    shown: String,
    measured: bool,
}

impl Active {
    pub fn new() -> Self {
        Self {
            width: Spring::new(0.0, 0.3, 0.1),
            fade: Spring::new(1.0, 0.2, 0.0),
            shown: String::new(),
            measured: false,
        }
    }
}

impl Surface for Active {
    fn bounds(&self, _ctx: &Ctx) -> Rect {
        Rect::new(0.0, 0.0, 300.0, TOP + PILL + PAD + 4.0)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        if ctx.state.active_name == self.shown {
            return false;
        }
        self.shown = ctx.state.active_name.clone();
        self.measured = false;
        self.fade.jump(0.0);
        self.fade.to(1.0);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.width.step(dt * ctx.cfg.speed) | self.fade.step(dt * ctx.cfg.speed)
    }
    fn hover(&mut self, _: &Ctx, _: Option<(f32, f32)>) -> bool {
        false
    }
    fn click(&mut self, _: &Ctx, _: (f32, f32), b: Button) -> Option<Action> {
        (b == Button::Right).then_some(Action::MainMenu)
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let name = if self.shown.is_empty() { "Masaüstü" } else { &self.shown };
        let l = c.text.line_fit(name, 13.5 * c.s, Weight::SemiBold, 200.0 * c.s);
        if !self.measured {
            let w = 12.0 + 18.0 + 8.0 + l.width / c.s + 14.0;
            if self.width.x == 0.0 {
                self.width.jump(w);
            }
            self.width.to(w);
            self.measured = true;
        }
        let r = Rect::new(SIDE, TOP, self.width.x, PILL);
        c.glass(r, PILL / 2.0, &ctx.back, &ctx.glass());
        c.with_alpha(self.fade.x, |c| {
            let q = Rect::new(r.x + 12.0, r.cy() - 9.0, 18.0, 18.0);
            match &ctx.state.active_icon {
                Some(i) if !self.shown.is_empty() => c.image(i.as_ref().as_ref(), q, 0.0),
                _ => c.icon(Icon::App, (q.cx(), q.cy()), 17.0, WHITE.a(0.9)),
            }
            c.draw(&l, r.x + 38.0, r.cy(), WHITE.a(0.95));
        });
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Tray,
    Game,
    Mic,
    Desk,
    Notes,
    System,
    Battery,
    Volume,
    Net,
    Weather,
    Clock,
    Bell,
}

pub struct Status {
    parts: Vec<(Part, Rect)>,
    hot: Option<Part>,
    glow: Spring,
    glow_x: Spring,
    glow_w: Spring,
}

impl Status {
    pub fn new() -> Self {
        Self {
            parts: Vec::new(),
            hot: None,
            glow: Spring::new(0.0, 0.18, 0.0),
            glow_x: Spring::new(0.0, 0.2, 0.0),
            glow_w: Spring::new(0.0, 0.2, 0.0),
        }
    }
    fn at(&self, p: (f32, f32)) -> Option<Part> {
        self.parts.iter().find(|(_, r)| p.0 >= r.x && p.0 < r.x + r.w && p.1 < TOP + PILL).map(|x| x.0)
    }
}

impl Surface for Status {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = 540.0;
        Rect::new(ctx.screen.0 - w, 0.0, w, TOP + PILL + PAD + 4.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let dt = dt * ctx.cfg.speed;
        self.glow.step(dt) | self.glow_x.step(dt) | self.glow_w.step(dt)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let hot = p.and_then(|p| self.at(p));
        if hot == self.hot {
            return false;
        }
        self.hot = hot;
        match self.parts.iter().find(|x| Some(x.0) == hot) {
            Some((_, r)) => {
                if self.glow.x < 0.05 {
                    self.glow_x.jump(r.x);
                    self.glow_w.jump(r.w);
                }
                self.glow_x.to(r.x);
                self.glow_w.to(r.w);
                self.glow.to(1.0);
            }
            None => self.glow.to(0.0),
        }
        true
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b == Button::Right {
            // Ses simgesine sag tik: uygulama basina ses.
            return Some(if self.at(p) == Some(Part::Volume) { Action::Panel(Panel::Mixer) } else { Action::MainMenu });
        }
        Some(match (self.at(p)?, b) {
            (Part::Volume, Button::Middle) => Action::VolumeMute,
            (_, Button::Middle) => return None,
            (Part::Tray, _) => Action::Tray,
            (Part::Bell, _) => Action::Notifications,
            (Part::Clock | Part::Weather, _) => Action::Panel(Panel::Calendar),
            (Part::Desk, _) => Action::ToggleDesk,
            (Part::Game, _) => Action::ToggleGame,
            (Part::Mic, _) => Action::ToggleMic,
            (Part::Notes, _) => Action::ToggleNotes,
            (Part::System, _) => Action::Panel(Panel::System),
            _ => Action::Panel(Panel::Quick),
        })
    }
    fn wheel(&mut self, _: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        (self.at(p)? == Part::Volume).then_some(Action::VolumeStep(steps))
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let s = &ctx.state;
        let clock = c.text.line_tabular(&s.clock.time(ctx.cfg.clock24), 14.0 * c.s, Weight::SemiBold);
        let bat = s.battery.map(|b| c.text.line_tabular(&format!("%{}", b.percent), 12.5 * c.s, Weight::SemiBold));

        let sky = s.weather.as_ref().map(|w| {
            (weather::look(w.code, w.day), c.text.line_tabular(&weather::degrees(w.temp), 13.5 * c.s, Weight::SemiBold))
        });

        // Sagdan sola yerlestir.
        let b = self.bounds(ctx);
        let right = b.w - SIDE;
        let mut x = right - 5.0;
        self.parts.clear();
        let mut put = |p: Part, w: f32| {
            x -= w;
            self.parts.push((p, Rect::new(x, TOP + 4.0, w, PILL - 8.0)));
        };
        put(Part::Bell, 30.0);
        put(Part::Clock, clock.width / c.s + 18.0);
        if let Some((_, l)) = &sky {
            put(Part::Weather, l.width / c.s + 40.0);
        }
        put(Part::Net, 29.0);
        if s.volume.is_some() {
            put(Part::Volume, 29.0);
        }
        if let Some(l) = &bat {
            put(Part::Battery, l.width / c.s + 40.0);
        }
        put(Part::System, 29.0);
        put(Part::Notes, 28.0);
        put(Part::Desk, 28.0);
        if s.game {
            put(Part::Game, 29.0);
        }
        if s.mic_off || s.mic_used() {
            put(Part::Mic, 29.0);
        }
        put(Part::Tray, 28.0);
        let r = Rect::new(x - 5.0, TOP, right - x + 5.0, PILL);
        c.glass(r, PILL / 2.0, &ctx.back, &ctx.glass());
        if self.glow.x > 0.01 {
            c.fill(
                Rect::new(self.glow_x.x, TOP + 4.0, self.glow_w.x, PILL - 8.0),
                (PILL - 8.0) / 2.0,
                WHITE.a(0.16 * self.glow.x),
            );
        }
        let ink = WHITE.a(0.94);
        for (p, q) in &self.parts {
            let m = (q.cx(), q.cy());
            match p {
                Part::Tray => c.icon(Icon::Caret, m, 13.0, ink),
                Part::Game => c.icon(Icon::Gamepad, m, 18.0, ctx.cfg.accent),
                Part::Mic => {
                    let (i, k) = if s.mic_off { (Icon::MicOff, MIC_OFF) } else { (Icon::Mic, MIC) };
                    c.icon(i, m, 17.0, k);
                }
                Part::Notes => c.icon(Icon::Notes, m, 17.0, if s.notes.open { ctx.cfg.accent } else { ink }),
                // Simgeler gizliyken soluk durur.
                Part::Desk => c.icon(Icon::Grid, m, 17.0, if s.desk_icons { ink } else { WHITE.a(0.4) }),
                Part::Weather => {
                    if let Some(((icon, col), l)) = &sky {
                        c.icon(*icon, (q.x + 18.0, q.cy()), 18.0, *col);
                        c.draw(l, q.x + 31.0, q.cy(), WHITE);
                    }
                }
                Part::System => c.icon(Icon::Gauge, m, 17.0, ink),
                Part::Bell => c.icon(Icon::Bell, m, 16.0, ink),
                Part::Clock => c.draw(&clock, q.x + 9.0, q.cy(), WHITE),
                Part::Net => {
                    let (i, z, k) = match s.net {
                        Net::Wifi => (Icon::Wifi, 17.0, ink),
                        Net::Wired => (Icon::Lan, 16.0, ink),
                        Net::Off => (Icon::NoNet, 17.0, WHITE.a(0.5)),
                    };
                    c.icon(i, m, z, k);
                }
                Part::Volume => {
                    let v = s.volume.unwrap();
                    let i = if v.muted || v.level < 0.005 {
                        Icon::VolMute
                    } else if v.level < 0.45 {
                        Icon::VolLow
                    } else {
                        Icon::VolHigh
                    };
                    c.icon(i, m, 17.0, if v.muted { WHITE.a(0.55) } else { ink });
                }
                Part::Battery => {
                    let b = s.battery.unwrap();
                    let i = match b {
                        b if b.charging => Icon::BatCharge,
                        b if b.percent > 80 => Icon::BatFull,
                        b if b.percent > 50 => Icon::BatHigh,
                        b if b.percent > 20 => Icon::BatMid,
                        _ => Icon::BatLow,
                    };
                    let k = if b.percent <= 20 && !b.charging { Rgba(255, 120, 120, 1.0) } else { ink };
                    c.icon(i, (q.x + 17.0, q.cy()), 19.0, k);
                    if let Some(l) = &bat {
                        c.draw(l, q.x + 32.0, q.cy(), k);
                    }
                }
            }
        }
    }
}
