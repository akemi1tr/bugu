use super::{Button, Surface, PAD};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, App, Ctx, Panel};
use crate::text::Weight;
use crate::theme::mix;
use std::sync::Arc;
use tiny_skia::Pixmap;

pub const MARGIN: f32 = 10.0;
const GAP: f32 = 9.0;
const PADX: f32 = 12.0;
const SEP: f32 = 13.0;
const TIP: f32 = 28.0;
/// Bir ziplama kac saniye surer.
const HOP: f32 = 0.46;

pub fn height(ctx: &Ctx) -> f32 {
    ctx.cfg.icon + 20.0
}

/// Dock'un yerlesmis eni; durum cubugu yanina sigip sigmadigini bununla bilir.
pub fn width(ctx: &Ctx) -> f32 {
    let (all, pins) = (ctx.state.apps.len(), ctx.state.apps.iter().filter(|a| a.pinned).count());
    let seps = (all > 0) as u8 + (pins > 0 && all > pins) as u8;
    2.0 * PADX - GAP + (all + 2) as f32 * (ctx.cfg.icon + GAP) + seps as f32 * SEP
}

#[derive(Clone, PartialEq)]
enum Id {
    Start,
    Search,
    App(String),
}

struct Item {
    id: Id,
    x: Spring,
    /// Dock'a giren simge buyuyerek gelir, cikan kuculerek gider.
    grow: Spring,
    /// Program acilirken ziplama: (gecen sure, bitis).
    hop: Option<(f32, f32)>,
    attention: bool,
    icon: Option<Arc<Pixmap>>,
    zoom: Spring,
    dot: Spring,
    /// Tiklayinca kisa bir basilma hissi.
    press: Spring,
}

pub struct Dock {
    items: Vec<Item>,
    leaving: Vec<Item>,
    seps: Vec<f32>,
    width: Spring,
    mouse: Option<(f32, f32)>,
    tip: Spring,
    tip_text: String,
    tip_x: Spring,
}

impl Dock {
    pub fn new(ctx: &Ctx) -> Self {
        let mut d = Self {
            items: Vec::new(),
            leaving: Vec::new(),
            seps: Vec::new(),
            width: Spring::new(0.0, 0.32, 0.1),
            mouse: None,
            tip: Spring::new(0.0, 0.16, 0.0),
            tip_text: String::new(),
            tip_x: Spring::new(0.0, 0.18, 0.0),
        };
        d.changed(ctx);
        d.width.jump(d.width.target);
        for i in &mut d.items {
            i.dot.jump(i.dot.target);
            i.grow.jump(1.0);
        }
        d
    }

    #[cfg(test)]
    pub fn wide(&self) -> f32 {
        self.width.target
    }

    fn app<'a>(ctx: &'a Ctx, id: &Id) -> Option<&'a App> {
        match id {
            Id::App(k) => ctx.state.apps.iter().find(|a| &a.key == k),
            _ => None,
        }
    }

    /// Pencere icinde dock panelinin yeri.
    fn panel(&self, ctx: &Ctx) -> Rect {
        let b = self.bounds(ctx);
        let h = height(ctx);
        Rect::new((b.w - self.width.x) / 2.0, b.h - MARGIN - h, self.width.x, h)
    }

    fn item_at(&self, ctx: &Ctx, p: (f32, f32)) -> Option<usize> {
        let r = self.panel(ctx);
        // Ekranin en altina vurulan fare de saysin diye alt bosluk dahil.
        if p.1 < r.y || p.0 < r.x || p.0 > r.x + r.w {
            return None;
        }
        self.items.iter().position(|i| {
            let x = r.x + i.x.target;
            p.0 >= x - GAP / 2.0 && p.0 < x + ctx.cfg.icon + GAP / 2.0
        })
    }

    fn retarget(&mut self, ctx: &Ctx) {
        let hot = self.mouse.and_then(|p| self.item_at(ctx, p));
        // Onizleme karti aciksa ad zaten orada yaziyor.
        let card = ctx.state.peek.is_some();
        let panel = self.panel(ctx);
        let icon = ctx.cfg.icon;
        for i in &mut self.items {
            let near = match (hot, self.mouse) {
                (Some(_), Some(p)) => {
                    let d = ((panel.x + i.x.target + icon / 2.0 - p.0) / (icon * 1.9)).abs().min(1.0);
                    (d * std::f32::consts::FRAC_PI_2).cos().powi(2)
                }
                _ => 0.0,
            };
            i.zoom.to(1.0 + (ctx.cfg.zoom - 1.0) * near);
        }
        match hot {
            Some(h) if !card => {
                let it = &self.items[h];
                self.tip_text = match &it.id {
                    Id::Start => "Başlat".into(),
                    Id::Search => "Ara".into(),
                    id => Self::app(ctx, id).map(|a| a.name.clone()).unwrap_or_default(),
                };
                let x = it.x.target + icon / 2.0;
                if self.tip.x < 0.05 {
                    self.tip_x.jump(x);
                }
                self.tip_x.to(x);
                self.tip.to(1.0);
            }
            _ => self.tip.to(0.0),
        }
    }
}

impl Surface for Dock {
    fn each_screen(&self) -> bool {
        true
    }
    fn bounds(&self, ctx: &Ctx) -> Rect {
        // Genislik uygulama sayisiyla degisir; her acilista pencereyi yeniden
        // boyutlandirmamak icin 160'lik adimlarla buyur.
        let need = self.width.target.max(self.width.x) + 2.0 * PAD + 120.0;
        let w = ((need / 160.0).ceil() * 160.0).min(ctx.screen.0);
        let h = height(ctx) * ctx.cfg.zoom.max(1.0) + MARGIN + TIP + 22.0;
        Rect::new((ctx.screen.0 - w) / 2.0, ctx.screen.1 - h, w, h)
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let speed = ctx.cfg.speed;
        let mut ids = vec![Id::Start, Id::Search];
        let pins = ctx.state.apps.iter().filter(|a| a.pinned);
        let rest = ctx.state.apps.iter().filter(|a| !a.pinned);
        ids.extend(pins.clone().map(|a| Id::App(a.key.clone())));
        let first_rest = ids.len();
        ids.extend(rest.map(|a| Id::App(a.key.clone())));

        let mut old = std::mem::take(&mut self.items);
        self.seps.clear();
        let mut x = PADX;
        for (n, id) in ids.iter().enumerate() {
            if n == 2 || (n == first_rest && n > 2) {
                self.seps.push(x + (SEP - GAP) / 2.0 - 0.5);
                x += SEP;
            }
            let mut it = match old.iter().position(|o| &o.id == id) {
                Some(p) => old.swap_remove(p),
                None => Item {
                    id: id.clone(),
                    x: Spring::new(x, 0.32 / speed, 0.1),
                    grow: {
                        let mut g = Spring::new(0.0, 0.34 / speed, 0.25);
                        g.to(1.0);
                        g
                    },
                    hop: None,
                    attention: false,
                    icon: None,
                    zoom: Spring::new(1.0, 0.22 / speed, 0.12),
                    dot: Spring::new(0.0, 0.3 / speed, 0.1),
                    press: Spring::new(0.0, 0.18 / speed, 0.3),
                },
            };
            it.x.to(x);
            if let Some(a) = Self::app(ctx, id) {
                it.icon = a.icon.clone();
                // Pencere geldi: havadaki ziplamayi tamamlayip dur.
                if let Some((t, end)) = &mut it.hop {
                    if !a.windows.is_empty() && !a.attention {
                        *end = end.min((*t / HOP).ceil() * HOP);
                    }
                }
                if a.attention && !it.attention {
                    it.hop = Some((0.0, 3.0 * HOP));
                }
                it.attention = a.attention;
            }
            it.dot.to(match Self::app(ctx, id) {
                Some(a) if a.active => 2.0,
                Some(a) if !a.windows.is_empty() => 1.0,
                _ => 0.0,
            });
            x += ctx.cfg.icon + GAP;
            self.items.push(it);
        }
        self.width.to(x - GAP + PADX);
        for mut o in old {
            if matches!(o.id, Id::App(_)) {
                o.grow.to(0.0);
                self.leaving.push(o);
            }
        }
        self.retarget(ctx);
        true
    }

    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let mut m = self.width.step(dt * ctx.cfg.speed);
        m |= self.tip.step(dt * ctx.cfg.speed);
        m |= self.tip_x.step(dt * ctx.cfg.speed);
        self.leaving.retain_mut(|i| {
            i.zoom.to(1.0);
            i.zoom.step(dt);
            i.grow.step(dt) && i.grow.x > 0.03
        });
        m |= !self.leaving.is_empty();
        for i in &mut self.items {
            m |= i.x.step(dt) | i.grow.step(dt);
            if let Some((t, end)) = &mut i.hop {
                *t += dt * ctx.cfg.speed;
                if *t >= *end {
                    i.hop = None;
                }
                m = true;
            }
            m |= i.zoom.step(dt);
            m |= i.dot.step(dt);
            m |= i.press.step(dt);
            if !i.press.moving() && i.press.x > 0.5 {
                i.press.to(0.0);
                m = true;
            }
        }
        m
    }

    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        self.retarget(ctx);
        self.items.iter().any(|i| i.zoom.moving()) || self.tip.moving() || self.tip_x.moving()
    }
    fn over_app(&self, ctx: &Ctx) -> Option<Option<(String, f32)>> {
        let hot = self.mouse.and_then(|p| self.item_at(ctx, p)).map(|n| &self.items[n]);
        Some(hot.and_then(|i| {
            let a = Self::app(ctx, &i.id).filter(|a| !a.windows.is_empty())?;
            let x = self.bounds(ctx).x + self.panel(ctx).x + i.x.target + ctx.cfg.icon / 2.0;
            Some((a.key.clone(), x))
        }))
    }

    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let Some(n) = self.item_at(ctx, p) else {
            return (b == Button::Right).then_some(Action::MainMenu);
        };
        let it = &mut self.items[n];
        if b == Button::Left {
            it.press.to(1.0);
            if Self::app(ctx, &it.id).is_some_and(|a| a.windows.is_empty()) {
                it.hop = Some((0.0, 6.0 * HOP));
            }
        }
        Some(match (&it.id, b) {
            (Id::App(k), Button::Left) => Action::App(k.clone()),
            (Id::App(k), Button::Middle) => Action::AppNew(k.clone()),
            (Id::App(k), Button::Right) => Action::AppMenu(k.clone()),
            (_, Button::Right) => Action::MainMenu,
            (Id::Start, _) => Action::Panel(Panel::Start),
            (Id::Search, _) => Action::Panel(Panel::Launcher),
        })
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let icon = ctx.cfg.icon;
        c.glass(r, ctx.cfg.radius, &ctx.back, &ctx.glass());
        for x in &self.seps {
            c.fill(Rect::new(r.x + x, r.y + 14.0, 1.0, r.h - 28.0), 0.5, WHITE.a(0.18));
        }
        let base = r.y + 8.0 + icon; // simgelerin oturdugu cizgi
        for it in &self.leaving {
            if let Some(img) = &it.icon {
                let sz = icon * it.grow.x.clamp(0.0, 1.1);
                let cx = r.x + it.x.x + icon / 2.0;
                let q = Rect::new(cx - sz / 2.0, base - (icon + sz) / 2.0, sz, sz);
                c.with_alpha(it.grow.x.clamp(0.0, 1.0), |c| c.image(img.as_ref().as_ref(), q, 0.0));
            }
        }
        for it in &self.items {
            let g = it.grow.x;
            if g < 0.02 {
                continue;
            }
            let z = it.zoom.x * (1.0 - 0.12 * it.press.x) * g;
            let sz = icon * z;
            let cx = r.x + it.x.x + icon / 2.0;
            let up = it.hop.map_or(0.0, |(t, _)| (t / HOP * std::f32::consts::PI).sin().abs() * icon * 0.42)
                + (1.0 - g.min(1.0)) * icon / 2.0;
            let q = Rect::new(cx - sz / 2.0, base - sz - up, sz, sz);
            match &it.id {
                Id::Start => c.icon(Icon::Windows, (q.cx(), q.cy()), sz * 0.72, WHITE.a(0.95)),
                Id::Search => c.icon(Icon::Search, (q.cx(), q.cy()), sz * 0.68, WHITE.a(0.92)),
                id => {
                    let Some(a) = Self::app(ctx, id) else { continue };
                    match &a.icon {
                        Some(img) => c.image(img.as_ref().as_ref(), q, 0.0),
                        None => {
                            c.fill(q, sz * 0.24, WHITE.a(0.14));
                            c.icon(Icon::App, (q.cx(), q.cy()), sz * 0.6, WHITE.a(0.8));
                        }
                    }
                    let d = it.dot.x;
                    if d > 0.02 {
                        // Acik: nokta. Etkin: vurgu renginde cizgi.
                        let w = 4.0 + 10.0 * (d - 1.0).clamp(0.0, 1.0);
                        let col = if a.attention {
                            Rgba(255, 170, 90, 1.0)
                        } else if d > 1.02 {
                            mix(WHITE.a(0.75), ctx.cfg.accent, (d - 1.0).min(1.0))
                        } else {
                            WHITE.a(0.75 * d.min(1.0))
                        };
                        c.fill(Rect::new(cx - w / 2.0, r.y + r.h - 7.0, w, 3.5), 1.75, col);
                    }
                }
            }
        }
        let t = self.tip.x;
        if t > 0.01 && !self.tip_text.is_empty() {
            let l = c.text.line_fit(&self.tip_text, 13.0 * c.s, Weight::SemiBold, 260.0 * c.s);
            let w = l.width / c.s + 22.0;
            let top = r.y - icon * (ctx.cfg.zoom - 1.0) - TIP - 4.0 + (1.0 - t) * 5.0;
            let b = self.bounds(ctx);
            let x = (r.x + self.tip_x.x - w / 2.0).clamp(PAD, (b.w - w - PAD).max(PAD));
            let q = Rect::new(x, top.max(1.0), w, TIP);
            let g = crate::gfx::Glass { shadow: 0.0, ..ctx.glass() };
            c.with_alpha(t, |c| {
                c.glass(q, 10.0, &ctx.back, &g);
                c.draw(&l, x + 11.0, q.cy(), WHITE);
            });
        }
    }
}
