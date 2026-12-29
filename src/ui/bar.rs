//! Ust bar: solda etkin uygulama, sagda durum simgeleri ve saat. Buyuk bir uygulama ekranin
//! ustunu kaplayinca durum cubugu dock'un hizasina, sag alta iner.

use super::{dock, edge, mark, Button, Hide, Surface, PAD, PILL, TOP};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, BLACK, WHITE};
use crate::icons::Icon;
use crate::date;
use crate::state::{Action, Battery, Ctx, Net, Panel};
use crate::text::Weight;
use crate::weather;
use std::sync::Arc;
use tiny_skia::Pixmap;

const SIDE: f32 = 12.0;
/// Mikrofon, kamera ve susturulmus mikrofonun renkleri; adada da ayni.
pub const MIC: Rgba = Rgba(255, 170, 60, 1.0);
pub const CAM: Rgba = Rgba(80, 220, 120, 1.0);
pub const MIC_OFF: Rgba = Rgba(255, 105, 115, 1.0);

/// Yazilarin zemini: cam, siyah seridin ustunde ise seridin kendisi.
fn plate(ctx: &Ctx, c: &mut Canvas, r: Rect) {
    if ctx.strip {
        c.solid(r, PILL / 2.0, BLACK);
    } else {
        c.glass(r, PILL / 2.0, &ctx.back, &ctx.glass());
    }
}

/// Sol ustteki yazi: ondeki uygulamanin simgesi ve adi.
pub struct Active {
    width: Spring,
    fade: Spring,
    /// Yazinin tamami; masaustune gecince kaybolur.
    show: Spring,
    name: String,
    /// Simge addan sonra gelebilir.
    icon: Option<Arc<Pixmap>>,
    measured: bool,
}

impl Active {
    pub fn new() -> Self {
        Self {
            width: Spring::new(0.0, 0.3, 0.1),
            fade: Spring::new(1.0, 0.2, 0.0),
            show: Spring::new(0.0, 0.2, 0.0),
            name: String::new(),
            icon: None,
            measured: false,
        }
    }
}

impl Surface for Active {
    fn bounds(&self, _ctx: &Ctx) -> Rect {
        Rect::new(0.0, 0.0, 300.0, TOP + PILL + PAD + 4.0)
    }
    /// Windows yeni dosyayi masaustunun sol ustune, tam bu yazinin altina koyar.
    fn passive(&self) -> bool {
        true
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        let s = &ctx.state;
        // Masaustundeyken ad yoktur: yazi dosyalarin onunden cekilir, solarken eski adi tasir.
        let want = if s.active_name.is_empty() { 0.0 } else { 1.0 };
        let turned = self.show.target != want;
        self.show.to(want);
        if want == 0.0 {
            return turned;
        }
        let icon = self.icon.as_ref().map(Arc::as_ptr) != s.active_icon.as_ref().map(Arc::as_ptr);
        if icon {
            self.icon = s.active_icon.clone();
        }
        if s.active_name == self.name {
            return turned || icon;
        }
        self.name = s.active_name.clone();
        self.measured = false;
        if self.show.x < 0.01 {
            // Gorunmezken degisen adin boyu kayarak gelmesin.
            self.width.jump(0.0);
            self.fade.jump(1.0);
        } else {
            self.fade.jump(0.0);
            self.fade.to(1.0);
        }
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let dt = dt * ctx.cfg.speed;
        self.width.step(dt) | self.fade.step(dt) | self.show.step(dt)
    }
    fn hover(&mut self, _: &Ctx, _: Option<(f32, f32)>) -> bool {
        false
    }
    fn click(&mut self, _: &Ctx, _: (f32, f32), _: Button) -> Option<Action> {
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        if self.show.x < 0.01 {
            return;
        }
        let l = c.text.line_fit(&self.name, 13.5 * c.s, Weight::SemiBold, 200.0 * c.s);
        if !self.measured {
            let w = 12.0 + 18.0 + 8.0 + l.width / c.s + 14.0;
            if self.width.x == 0.0 {
                self.width.jump(w);
            }
            self.width.to(w);
            self.measured = true;
        }
        let r = Rect::new(SIDE, TOP, self.width.x, PILL);
        c.with_alpha(self.show.x, |c| {
            plate(ctx, c, r);
            c.with_alpha(self.fade.x, |c| {
                let q = Rect::new(r.x + 12.0, r.cy() - 9.0, 18.0, 18.0);
                match &self.icon {
                    Some(i) => c.picture(i, q),
                    None => c.icon(Icon::App, (q.cx(), q.cy()), 17.0, WHITE.a(0.9)),
                }
                c.draw(&l, r.x + 38.0, r.cy(), WHITE.a(0.95));
            });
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
    Date,
    Clock,
    Bell,
}

/// Kapali adanin soz gosterirkenki en genis hali
const ISLAND: f32 = 420.0;

/// Dock'un ya da adanin yanina sigmazsa sirayla bunlar birakilir; saat ve zil hep kalir.
/// Hepsine sag tikla acilan menuden de ulasilir.
const DROP: [Part; 11] = [
    Part::Date, Part::Desk, Part::Notes, Part::System, Part::Net, Part::Battery, Part::Weather, Part::Game, Part::Volume, Part::Mic,
    Part::Tray,
];

/// Cubukta gorunen her sey. Degismedikce cubuk yeniden cizilmez.
#[derive(PartialEq)]
struct Look {
    clock: String,
    date: String,
    sky: Option<(Icon, String)>,
    battery: Option<Battery>,
    volume: Option<(Icon, bool)>,
    net: Net,
    /// oyun, mikrofon kapali, mikrofon kullaniliyor, notlar acik, simgeler gorunuyor
    on: [bool; 5],
    /// Alttayken dock'tan, ustteyken adadan kalan yer
    room: f32,
}

impl Look {
    fn of(ctx: &Ctx) -> Self {
        let s = &ctx.state;
        Self {
            clock: s.clock.time(ctx.cfg.clock24),
            date: format!("{} {}", s.clock.day, date::month(s.clock.month)),
            sky: s.weather.as_ref().map(|w| (weather::look(w.code, w.day).0, weather::degrees(w.temp))),
            battery: s.battery,
            volume: s.volume.map(|v| {
                let i = if v.muted || v.level < 0.005 {
                    Icon::VolMute
                } else if v.level < 0.45 {
                    Icon::VolLow
                } else {
                    Icon::VolHigh
                };
                (i, v.muted)
            }),
            net: s.net,
            on: [s.game, s.mic_off, s.mic_used(), s.notes.open, s.desk_icons],
            room: (ctx.screen.0 - if ctx.low { dock::width(ctx) } else { ISLAND }) / 2.0 - SIDE - 12.0,
        }
    }
}

pub struct Status {
    look: Option<Look>,
    parts: Vec<(Part, Rect)>,
    hot: Option<Part>,
    glow: Spring,
    glow_x: Spring,
    glow_w: Spring,
    hide: Hide,
    inside: bool,
}

impl Status {
    pub fn new() -> Self {
        Self {
            look: None,
            parts: Vec::new(),
            hot: None,
            glow: Spring::new(0.0, 0.18, 0.0),
            glow_x: Spring::new(0.0, 0.2, 0.0),
            glow_w: Spring::new(0.0, 0.2, 0.0),
            hide: Hide::new(),
            inside: false,
        }
    }
    /// Cubugun pencere icindeki ust kenari.
    fn y(&self, ctx: &Ctx) -> f32 {
        if ctx.low { PAD + self.hide.at() * (PILL + dock::MARGIN + 20.0) } else { TOP }
    }
    /// Ekranin kenarina vurulan fare de sayilir.
    fn at(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Part> {
        let y = if ctx.low { p.1 >= self.y(ctx) } else { p.1 < TOP + PILL };
        // Sag kosenin kendisi en sagdaki dugmedir.
        let x = p.0.min(self.parts.first().map_or(p.0, |f| f.1.x + f.1.w - 1.0));
        let p = self.parts.iter().find(|(_, r)| y && x >= r.x && x < r.x + r.w)?.0;
        // Tarih saatin parcasidir, ikisi tek dugme.
        Some(if p == Part::Date { Part::Clock } else { p })
    }
    /// Dugmenin parlayan yeri.
    fn cell(&self, p: Part) -> Option<Rect> {
        let of = |p| self.parts.iter().find(|x| x.0 == p).map(|x| x.1);
        let r = of(p)?;
        Some(match of(Part::Date).filter(|_| p == Part::Clock) {
            Some(d) => Rect::new(d.x, r.y, r.x + r.w - d.x, r.h),
            None => r,
        })
    }
}

impl Surface for Status {
    fn risen(&self, ctx: &Ctx) -> Option<bool> {
        (ctx.low && ctx.hides()).then(|| self.hide.risen())
    }
    fn bounds(&self, ctx: &Ctx) -> Rect {
        if ctx.low {
            // Dock ile ayni orta cizgide.
            let (w, h) = (640.0, PAD + PILL + dock::MARGIN + (dock::height(ctx) - PILL) / 2.0);
            return Rect::new(ctx.screen.0 - w, ctx.screen.1 - h, w, h);
        }
        let w = 640.0;
        Rect::new(ctx.screen.0 - w, 0.0, w, TOP + PILL + PAD + 4.0)
    }
    fn each_screen(&self) -> bool {
        true
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        // Sarki, bildirim, uygulama degisimi cubugu ilgilendirmez.
        let new = Some(Look::of(ctx));
        let other = new != self.look;
        self.look = new;
        other
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let keep = self.inside || ctx.state.menu == Some(ctx.at) || ctx.state.panel.is_some_and(|p| p.1 == ctx.at && p.0 != Panel::Start);
        let m = self.hide.step(ctx, ctx.low && ctx.hides(), keep, dt);
        let dt = dt * ctx.cfg.speed;
        m | self.glow.step(dt) | self.glow_x.step(dt) | self.glow_w.step(dt)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.inside = p.is_some();
        let hot = p.and_then(|p| self.at(ctx, p));
        if hot == self.hot {
            return false;
        }
        self.hot = hot;
        match hot.and_then(|p| self.cell(p)) {
            Some(r) => {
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
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.at(ctx, p))
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b == Button::Right {
            return Some(Action::MainMenu);
        }
        Some(match (self.at(ctx, p)?, b) {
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
            (Part::Volume, _) => Action::Panel(Panel::Mixer),
            _ => Action::Panel(Panel::Quick),
        })
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        (self.at(ctx, p)? == Part::Volume).then_some(Action::VolumeStep(steps))
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let look = Look::of(ctx);
        let s = &ctx.state;
        let clock = c.text.line_tabular(&look.clock, 14.0 * c.s, Weight::SemiBold);
        let day = c.text.line_tabular(&look.date, 13.0 * c.s, Weight::Medium);
        let bat = s.battery.map(|b| c.text.line_tabular(&format!("%{}", b.percent), 12.5 * c.s, Weight::SemiBold));
        let sky = s.weather.as_ref().zip(look.sky.as_ref()).map(|(w, l)| {
            (weather::look(w.code, w.day), c.text.line_tabular(&l.1, 13.5 * c.s, Weight::SemiBold))
        });

        // Sagdan sola yerlestir.
        let mut want = vec![(Part::Bell, 30.0), (Part::Clock, clock.width / c.s + 18.0)];
        let mut put = |on: bool, p: Part, w: f32| if on { want.push((p, w)) };
        let wide = |l: &Option<crate::text::Line>| l.as_ref().map_or(0.0, |l| l.width / c.s);
        put(true, Part::Date, day.width / c.s + 8.0);
        put(sky.is_some(), Part::Weather, sky.as_ref().map_or(0.0, |x| x.1.width / c.s) + 40.0);
        put(true, Part::Net, 29.0);
        put(s.volume.is_some(), Part::Volume, 29.0);
        put(bat.is_some(), Part::Battery, wide(&bat) + 40.0);
        put(true, Part::System, 29.0);
        put(true, Part::Notes, 28.0);
        put(true, Part::Desk, 28.0);
        put(s.game, Part::Game, 29.0);
        put(s.mic_off || s.mic_used(), Part::Mic, 29.0);
        put(true, Part::Tray, 28.0);
        for p in DROP {
            if want.iter().map(|x| x.1).sum::<f32>() + 10.0 <= look.room {
                break;
            }
            want.retain(|x| x.0 != p);
        }
        let top = self.y(ctx);
        let right = self.bounds(ctx).w - SIDE;
        let mut x = right - 5.0;
        self.parts.clear();
        for (p, w) in want {
            x -= w;
            self.parts.push((p, Rect::new(x, top + 4.0, w, PILL - 8.0)));
        }
        let r = Rect::new(x - 5.0, top, right - x + 5.0, PILL);
        // Kose ve kenar da tiklanir.
        let b = self.bounds(ctx);
        let y = if ctx.low { (top + PILL).min(b.h - 2.0) } else { 0.0 };
        plate(ctx, c, r);
        edge(c, Rect::new(r.x, y, b.w - r.x, if ctx.low { b.h - y } else { TOP }));
        if self.glow.x > 0.01 {
            c.fill(
                Rect::new(self.glow_x.x, top + 4.0, self.glow_w.x, PILL - 8.0),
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
                Part::Date => c.draw(&day, q.x + 9.0, q.cy(), WHITE.a(0.72)),
                Part::Net => {
                    let (i, z, k) = match s.net {
                        Net::Wifi => (Icon::Wifi, 17.0, ink),
                        Net::Wired => (Icon::Lan, 16.0, ink),
                        Net::Off => (Icon::NoNet, 17.0, WHITE.a(0.5)),
                    };
                    c.icon(i, m, z, k);
                }
                Part::Volume => {
                    if let Some((i, muted)) = look.volume {
                        c.icon(i, m, 17.0, if muted { WHITE.a(0.55) } else { ink });
                    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{App, Volume};

    fn ctx(screen: (f32, f32), apps: usize) -> Ctx {
        let mut c = Ctx::empty(screen);
        c.low = true;
        c.state.volume = Some(Volume { level: 0.5, muted: false });
        (c.state.clock.day, c.state.clock.month) = (27, 12);
        let app = |n: usize| App {
            key: n.to_string(), name: String::new(), target: String::new(), icon: None,
            pinned: n < 2, windows: vec![1], active: false, attention: false,
        };
        c.state.apps = (0..apps).map(app).collect();
        c
    }
    fn drawn(c: &Ctx) -> Status {
        let mut s = Status::new();
        let b = s.bounds(c);
        let mut px = vec![0; (b.w.ceil() * b.h.ceil() * 4.0) as usize];
        let mut text = crate::text::Text::new(&[], |_| None);
        let mut cache = Default::default();
        s.paint(c, &mut Canvas::new(&mut px, b.w.ceil() as u32, b.h.ceil() as u32, 1.0, (b.x, b.y), &mut text, &mut cache).unwrap());
        s
    }

    /// Masaustunde sol ustteki dosyanin onunde hicbir sey kalmaz.
    #[test]
    fn ad_masaustunde_cekilir() {
        let mut c = ctx((1920.0, 1080.0), 4);
        let mut a = Active::new();
        let dots = |a: &mut Active, c: &Ctx| {
            for _ in 0..200 {
                a.tick(c, 1.0 / 60.0);
            }
            let b = a.bounds(c);
            let mut px = vec![0; (b.w * b.h * 4.0) as usize];
            let (mut text, mut cache) = (crate::text::Text::new(&[], |_| None), Default::default());
            a.paint(c, &mut Canvas::new(&mut px, b.w as u32, b.h as u32, 1.0, (b.x, b.y), &mut text, &mut cache).unwrap());
            px.iter().filter(|v| **v != 0).count()
        };
        c.state.active_name = "Tarayıcı".into();
        assert!(a.changed(&c) && !a.changed(&c));
        assert!(dots(&mut a, &c) > 0, "uygulamada ad gorunur");
        c.state.active_name.clear();
        assert!(a.changed(&c) && !a.changed(&c));
        assert_eq!(dots(&mut a, &c), 0, "masaustunde hicbir sey cizilmez");
        c.state.active_name = "Tarayıcı".into();
        assert!(a.changed(&c), "ayni uygulamaya donunce geri gelir");
        assert!(dots(&mut a, &c) > 0);
        assert!(a.passive() && !Status::new().passive(), "ad tiklamayi gecirir, durum cubugu tutar");
    }

    #[test]
    fn alttayken_dock_hizasinda_ve_tiklanir() {
        let c = ctx((1920.0, 1080.0), 6);
        let mut s = drawn(&c);
        let b = s.bounds(&c);
        assert_eq!(b.y + b.h, 1080.0);
        let mid = b.y + PAD + PILL / 2.0;
        assert_eq!(mid, 1080.0 - dock::MARGIN - dock::height(&c) / 2.0, "dock ile ayni orta cizgi");
        assert!(b.y + PAD >= 1080.0 - crate::ui::reserved_bottom(&c), "uygulamanin ustune binmez");
        for (p, want) in [(Part::Clock, Panel::Calendar), (Part::Date, Panel::Calendar), (Part::Volume, Panel::Mixer), (Part::Net, Panel::Quick), (Part::System, Panel::System)] {
            let q = s.parts.iter().find(|x| x.0 == p).unwrap().1;
            assert_eq!(s.click(&c, (q.cx(), q.cy()), Button::Left), Some(Action::Panel(want)));
            // Ekranin en alt pikseli de dugmedir.
            assert_eq!(s.click(&c, (q.cx(), b.h - 1.0), Button::Left), Some(Action::Panel(want)));
            assert_eq!(s.click(&c, (q.cx(), 2.0), Button::Left), None);
        }
    }

    #[test]
    fn tarih_ve_saat_tek_dugme() {
        let c = ctx((1920.0, 1080.0), 6);
        let mut s = drawn(&c);
        let of = |s: &Status, p| s.parts.iter().find(|x| x.0 == p).unwrap().1;
        let (d, k) = (of(&s, Part::Date), of(&s, Part::Clock));
        assert!(s.hover(&c, Some((d.cx(), d.cy()))));
        assert_eq!((s.glow_x.target, s.glow_w.target), (d.x, k.x + k.w - d.x));
        assert!(!s.hover(&c, Some((k.cx(), k.cy()))), "tarihten saate gecince yeniden cizilmez");
    }

    #[test]
    fn dock_ile_cakismaz() {
        for (w, apps) in [(1920.0, 3), (1920.0, 18), (1366.0, 10), (1280.0, 12), (1024.0, 8)] {
            let c = ctx((w, 768.0), apps);
            let s = drawn(&c);
            assert_eq!(dock::width(&c), dock::Dock::new(&c).wide());
            let left = s.bounds(&c).x + s.parts.last().unwrap().1.x - 5.0;
            assert!(left > (w + dock::width(&c)) / 2.0, "{w} {apps}");
            assert!(s.parts.iter().any(|p| p.0 == Part::Clock) && s.parts.iter().any(|p| p.0 == Part::Bell));
        }
    }

    #[test]
    fn yalnizca_gorunen_degisince_cizilir() {
        let mut c = ctx((1920.0, 1080.0), 4);
        let mut s = Status::new();
        assert!(s.changed(&c) && !s.changed(&c));
        c.state.active_name = "Tarayıcı".into();
        c.state.volume = Some(Volume { level: 0.51, muted: false });
        assert!(!s.changed(&c), "simge ayni kaldi");
        c.state.clock.minute += 1;
        assert!(s.changed(&c));
        c.low = false;
        assert!(s.changed(&c), "yeri degisti");
    }

    #[test]
    fn paneller_cubugun_ustune_sigar() {
        for h in [720.0, 1080.0] {
            for p in [Panel::System, Panel::Quick, Panel::Calendar, Panel::Themes, Panel::Mixer] {
                let mut c = ctx((1920.0, h), 6);
                let voice = |n: usize| crate::state::Voice {
                    key: n.to_string(), mic: n % 3 == 0, name: String::new(), icon: None, level: 0.5, muted: false, live: true,
                };
                (c.state.mic, c.state.voices_ready, c.state.voices) = (Some(0.5), true, (0..20).map(voice).collect());
                let low = crate::ui::panel(p, &c).bounds(&c);
                let bar = Status::new().bounds(&c);
                assert!(low.y >= 0.0 && low.y + low.h <= bar.y + PAD + 1.0, "{p:?} {h}: {} {}", low.y + low.h, bar.y + PAD);
                assert!(low.y + low.h > bar.y - 10.0, "{p:?} cubuga yakin durur");
                c.low = false;
                assert_eq!(crate::ui::panel(p, &c).bounds(&c).y, TOP + PILL + 2.0);
            }
        }
    }
}
