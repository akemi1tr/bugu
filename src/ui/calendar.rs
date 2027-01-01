//! Takvim ve hava durumu paneli. Ust bardaki saate basinca acilir.

use super::field::{hint, Field, Ink, Typed};
use super::{center, corner, mark, panel_glass, squeeze, Button, Key, Surface, PAD};
use crate::remind;
use crate::anim::Spring;
use crate::date;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Places, Sky};
use crate::text::Weight;
use crate::weather::{degrees, describe, look};

const W: f32 = 326.0;
const IN: f32 = 13.0;
const NAMES: f32 = 72.0;
const GRID: f32 = 90.0;
const CELL: f32 = 33.0;
/// Takvimin bittigi, hava durumunun basladigi yer.
const SKY: f32 = GRID + 6.0 * CELL + 9.0;
const ROW: f32 = 40.0;
const MAX_H: f32 = SKY + 24.0 + 44.0 + 6.0 * ROW;
const DARK: Rgba = Rgba(20, 16, 30, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Prev,
    Next,
    Today,
    Day(usize),
    Edit,
    Row(usize),
}

pub struct Calendar {
    /// Gosterilen ay
    at: (i32, u8),
    old: (i32, u8),
    /// Ay degisirken 1 ya da -1'den 0'a kayar.
    slide: Spring,
    height: Spring,
    mouse: Option<(f32, f32)>,
    /// Sehir yaziliyorsa metin.
    edit: Option<Field>,
    /// Yazida fareyle seciliyor
    picking: bool,
    sel: usize,
    /// Son arama hangi metinle yapildi.
    asked: String,
}

impl Calendar {
    pub fn new(ctx: &Ctx) -> Self {
        let k = &ctx.state.clock;
        let at = (k.year as i32, k.month.clamp(1, 12));
        let mut c = Self {
            at,
            old: at,
            slide: Spring::new(0.0, 0.34, 0.08),
            height: Spring::new(0.0, 0.3, 0.08),
            mouse: None,
            edit: None,
            picking: false,
            sel: 0,
            asked: String::new(),
        };
        c.height.jump(c.want(ctx));
        c
    }

    fn today(ctx: &Ctx) -> (i32, u8) {
        (ctx.state.clock.year as i32, ctx.state.clock.month)
    }

    fn go(&mut self, by: i32) {
        let to = date::shift(self.at.0, self.at.1, by);
        if by == 0 || !(1900..=2199).contains(&to.0) {
            return;
        }
        self.old = self.at;
        self.at = to;
        self.slide.jump(by.signum() as f32);
        self.slide.to(0.0);
    }

    fn found<'a>(&self, ctx: &'a Ctx) -> &'a [crate::weather::Place] {
        match &ctx.state.places {
            Places::Found(v) => v,
            _ => &[],
        }
    }
    /// Sehir secerken en altta "hava durumunu kapat" satiri dursun mu?
    fn can_clear(&self, ctx: &Ctx) -> bool {
        ctx.cfg.city.is_some() && self.found(ctx).is_empty()
    }
    fn rows(&self, ctx: &Ctx) -> usize {
        match self.edit {
            Some(_) => self.found(ctx).len() + self.can_clear(ctx) as usize,
            None => 0,
        }
    }
    fn want(&self, ctx: &Ctx) -> f32 {
        SKY + match (&self.edit, &ctx.cfg.city, &ctx.state.weather) {
            (Some(_), ..) => {
                let note = self.note(ctx).is_some() as u8 as f32 * 24.0;
                12.0 + 42.0 + 6.0 + note + self.rows(ctx) as f32 * ROW + 8.0
            }
            (None, Some(_), Some(_)) => 194.0,
            _ => 68.0,
        }
    }
    /// Arama kutusunun altindaki aciklama.
    fn note(&self, ctx: &Ctx) -> Option<&'static str> {
        match &ctx.state.places {
            Places::None => Some("Şehrini ya da ilçeni yaz, Enter'a bas."),
            Places::Searching => Some("Aranıyor…"),
            Places::Failed => Some("Bağlanamadım. Biraz sonra yine dene."),
            Places::Found(v) if v.is_empty() => Some("Bulamadım. Başka türlü yazmayı dene."),
            Places::Found(_) => None,
        }
    }

    fn panel(&self) -> Rect {
        Rect::new(PAD, 6.0, W, self.height.x)
    }
    fn arrow(r: Rect, next: bool) -> Rect {
        Rect::new(r.x + W - IN - 30.0 - if next { 0.0 } else { 32.0 }, r.y + 16.0, 30.0, 30.0)
    }
    fn cell(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN) / 7.0;
        Rect::new(r.x + IN + (n % 7) as f32 * w, r.y + GRID + (n / 7) as f32 * CELL, w, CELL)
    }
    /// Sehir sec dugmesi, arama kutusu ya da hava durumunun ust satiri.
    fn head(&self, ctx: &Ctx, r: Rect) -> Rect {
        let h = if self.edit.is_none() && ctx.state.weather.is_none() { 44.0 } else { 42.0 };
        Rect::new(r.x + IN, r.y + SKY + 12.0, W - 2.0 * IN, h)
    }
    fn row(&self, ctx: &Ctx, r: Rect, n: usize) -> Rect {
        let note = self.note(ctx).is_some() as u8 as f32 * 24.0;
        Rect::new(r.x + IN, r.y + SKY + 60.0 + note + n as f32 * ROW, W - 2.0 * IN, ROW)
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if !r.has(p) {
            return None;
        }
        if Self::arrow(r, false).has(p) {
            return Some(Hit::Prev);
        }
        if Self::arrow(r, true).has(p) {
            return Some(Hit::Next);
        }
        if Rect::new(r.x, r.y, W - 90.0, 60.0).has(p) {
            return Some(Hit::Today);
        }
        if let Some(n) = (0..42).find(|n| Self::cell(r, *n).has(p)) {
            return Some(Hit::Day(n));
        }
        if self.edit.is_some() {
            return (0..self.rows(ctx)).find(|n| self.row(ctx, r, *n).has(p)).map(Hit::Row);
        }
        self.head(ctx, r).has(p).then_some(Hit::Edit)
    }

    fn start_edit(&mut self) {
        self.edit = Some(Field::new(40));
        self.asked.clear();
        self.sel = 0;
    }
    fn pick(&mut self, ctx: &Ctx, n: usize) -> Option<Action> {
        let to = match self.found(ctx).get(n) {
            Some(p) => Some(p.city.clone()),
            None if self.can_clear(ctx) => None,
            None => return None,
        };
        self.edit = None;
        Some(Action::SetCity(to))
    }

    /// Bu gune yazilmis tarihli hatirlatmalar
    fn plans<'a>(ctx: &'a Ctx, y: i32, m: u8, d: u8) -> impl Iterator<Item = &'a str> {
        let v = ctx.state.notes.items.iter().filter(|i| !i.done);
        v.filter(move |i| remind::find(&i.text).is_some_and(|w| remind::on_day(w, y, m, d))).map(|i| i.text.as_str())
    }

    fn month(&self, ctx: &Ctx, c: &mut Canvas, r: Rect, (y, m): (i32, u8), hot: Option<usize>) {
        let k = &ctx.state.clock;
        let now = Self::today(ctx) == (y, m);
        for (n, (d, off)) in date::grid(y, m).into_iter().enumerate() {
            let q = Self::cell(r, n);
            let at = (q.cx(), q.cy());
            let today = now && off == 0 && d == k.day;
            let free = off == 0 && date::holiday(y, m, d).is_some();
            if today {
                c.fill(Rect::new(at.0 - 15.0, at.1 - 15.0, 30.0, 30.0), 15.0, ctx.cfg.accent);
            } else if hot == Some(n) {
                c.fill(Rect::new(at.0 - 15.0, at.1 - 15.0, 30.0, 30.0), 15.0, WHITE.a(0.12));
            }
            let (ink, w) = match off {
                0 if today => (DARK, Weight::Bold),
                0 if free => (ctx.cfg.accent, Weight::Bold),
                0 if n % 7 > 4 => (WHITE.a(0.62), Weight::SemiBold),
                0 => (WHITE.a(0.94), Weight::SemiBold),
                _ => (WHITE.a(0.24), Weight::Medium),
            };
            center(c, &d.to_string(), at.0, at.1, 13.0, w, ink);
            if off == 0 && Self::plans(ctx, y, m, d).next().is_some() {
                c.fill(Rect::new(at.0 - 2.0, at.1 + 9.0, 4.0, 4.0), 2.0, if today { DARK } else { ctx.cfg.accent });
            }
        }
    }

    /// Basligin altindaki satir: fare bir gunun ustundeyse o gun, degilse bugun.
    fn subtitle(&self, ctx: &Ctx, hot: Option<Hit>) -> String {
        if let Some(Hit::Day(n)) = hot {
            let (d, off) = date::grid(self.at.0, self.at.1)[n];
            let (y, m) = date::shift(self.at.0, self.at.1, off as i32);
            let name = date::day(date::weekday(y, m, d) as usize);
            let mut plans = Self::plans(ctx, y, m, d).filter(|_| off == 0);
            if let Some(t) = plans.next() {
                let more = match plans.count() {
                    0 => String::new(),
                    n => format!(" ve {n} iş daha"),
                };
                return format!("{}{more}", remind::title(t));
            }
            return match date::holiday(y, m, d) {
                Some(h) => format!("{d} {}, {h}", date::month(m)),
                None => format!("{d} {}, {name}", date::month(m)),
            };
        }
        let away = self.at != Self::today(ctx);
        if away { format!("Bugüne dön: {}", ctx.state.clock.date()) } else { format!("Bugün {}", ctx.state.clock.date()) }
    }

    fn search(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<Hit>) {
        let q = self.head(ctx, r);
        c.fill(q, 13.0, WHITE.a(0.10));
        c.icon(Icon::City, (q.x + 20.0, q.cy()), 17.0, ctx.cfg.accent);
        let x = q.x + 38.0;
        let k = Ink { size: 14.0, weight: Weight::SemiBold, col: WHITE, accent: ctx.cfg.accent, focus: true };
        match &mut self.edit {
            Some(f) if !f.is_empty() => drop(f.paint(c, &k, x, q.cy(), q.w - 52.0)),
            _ => hint(c, &k, "Şehir ya da ilçe", x, q.cy(), q.w - 52.0),
        }
        if let Some(t) = self.note(ctx) {
            c.label_fit(t, r.x + IN + 6.0, r.y + SKY + 68.0, 11.5, Weight::Medium, WHITE.a(0.62), W - 2.0 * IN - 8.0);
        }
        for n in 0..self.rows(ctx) {
            let q = self.row(ctx, r, n);
            if hot == Some(Hit::Row(n)) || (self.sel == n && !self.found(ctx).is_empty()) {
                c.fill(q, 12.0, WHITE.a(0.12));
            }
            match self.found(ctx).get(n) {
                Some(p) => {
                    c.own(|c| c.label_fit(&p.city.name, q.x + 12.0, q.cy() - 7.0, 13.0, Weight::SemiBold, WHITE, q.w - 24.0));
                    c.label_fit(&p.area, q.x + 12.0, q.cy() + 9.0, 11.0, Weight::Medium, WHITE.a(0.55), q.w - 24.0);
                }
                None => {
                    c.icon(Icon::CloudOff, (q.x + 20.0, q.cy()), 17.0, WHITE.a(0.6));
                    c.label("Hava durumunu kapat", q.x + 38.0, q.cy(), 13.0, Weight::SemiBold, WHITE.a(0.8));
                }
            }
        }
    }

    fn sky(&self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<Hit>) {
        let q = self.head(ctx, r);
        let over = hot == Some(Hit::Edit);
        let (Some(city), Some(w)) = (&ctx.cfg.city, &ctx.state.weather) else {
            c.fill(q, 14.0, WHITE.a(if over { 0.15 } else { 0.08 }));
            let t = match (&ctx.cfg.city, ctx.state.sky) {
                (None, _) => "Hava durumu için şehrini seç".to_string(),
                (Some(k), Sky::Failed) => format!("{}: alınamadı, birazdan yine denerim", k.name),
                (Some(k), _) => format!("{}: hava durumu alınıyor…", k.name),
            };
            c.sky(Icon::CloudSun, (q.x + 22.0, q.cy()), 20.0, ctx.cfg.accent);
            c.label_fit(&t, q.x + 42.0, q.cy(), 13.0, Weight::SemiBold, WHITE.a(0.92), q.w - 54.0);
            return;
        };
        if over {
            c.fill(Rect::new(q.x, q.y - 3.0, q.w, q.h + 6.0), 14.0, WHITE.a(0.08));
        }
        let (icon, col) = look(w.code, w.day);
        c.sky(icon, (q.x + 24.0, q.cy()), 36.0, col);
        let t = c.text.line_tabular(&degrees(w.temp), 30.0 * c.s, Weight::Bold);
        c.draw(&t, q.x + 52.0, q.cy(), WHITE);
        let x = q.x + 52.0 + t.width / c.s + 12.0;
        let room = q.x + q.w - 30.0 - x;
        c.label_fit(describe(w.code), x, q.cy() - 8.0, 14.0, Weight::SemiBold, WHITE, room);
        c.own(|c| c.label_fit(&city.name, x, q.cy() + 10.0, 12.0, Weight::Medium, WHITE.a(0.62), room));
        c.icon(Icon::Pencil, (q.x + q.w - 15.0, q.cy()), 14.0, WHITE.a(if over { 0.9 } else { 0.4 }));
        let info = format!("Hissedilen {}   Nem %{}   Rüzgâr {} km/sa", degrees(w.feels), w.humidity, w.wind.round() as i32);
        center(c, &info, r.cx(), q.y + q.h + 17.0, 11.5, Weight::Medium, WHITE.a(0.66));

        let n = w.days.len().min(6);
        let cw = (W - 2.0 * IN) / 6.0;
        let y = q.y + q.h + 32.0;
        for (i, d) in w.days.iter().take(n).enumerate() {
            let x = r.x + IN + (i as f32 + 0.5) * cw;
            let name = if i == 0 { "Bugün" } else { date::short(d.weekday as usize) };
            center(c, name, x, y + 8.0, 11.0, Weight::SemiBold, WHITE.a(if i == 0 { 0.95 } else { 0.62 }));
            let (icon, col) = look(d.code, true);
            c.sky(icon, (x, y + 28.0), 21.0, col);
            // Yagmur ihtimali yalnizca kayda degerse yazilir.
            if let Some(p) = d.rain.filter(|p| *p >= 20) {
                center(c, &format!("%{p}"), x, y + 45.0, 9.5, Weight::SemiBold, Rgba(140, 198, 255, 0.95));
            }
            center(c, &degrees(d.hi), x, y + 59.0, 12.5, Weight::Bold, WHITE);
            center(c, &degrees(d.lo), x, y + 74.0, 11.0, Weight::Medium, WHITE.a(0.5));
        }
        center(c, "Open-Meteo.com", r.cx(), y + 91.0, 8.5, Weight::Medium, WHITE.a(0.28));
    }
}

impl Surface for Calendar {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        // Alttan acilinca alt kenar sabit durur, panel yukari dogru uzar.
        corner(ctx, w, if ctx.low { self.height.x } else { MAX_H } + 30.0)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.sel = self.sel.min(self.rows(ctx).saturating_sub(1));
        self.height.to(self.want(ctx));
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.height.to(self.want(ctx));
        let dt = dt * ctx.cfg.speed;
        self.slide.step(dt) | self.height.step(dt)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let was = self.mouse.and_then(|p| self.hit(ctx, p));
        self.mouse = p;
        was != p.and_then(|p| self.hit(ctx, p))
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, MAX_H + 30.0)
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.picking = self.edit.is_some() && self.head(ctx, self.panel()).has(p);
        if let Some(f) = self.edit.as_mut().filter(|_| self.picking) {
            f.point(p, false);
        }
        None
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        if let Some(f) = self.edit.as_mut().filter(|_| self.picking) {
            f.point(p, true);
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.picking
    }
    fn cancel(&mut self, _: &Ctx) {
        self.picking = false;
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let at = self.panel();
        if super::backs(ctx, at, at.y + 25.0, p, b) {
            return Some(Action::Back);
        }
        if b != Button::Left || std::mem::take(&mut self.picking) {
            return None;
        }
        match self.hit(ctx, p)? {
            Hit::Prev => self.go(-1),
            Hit::Next => self.go(1),
            Hit::Today => {
                let (t, a) = (Self::today(ctx), self.at);
                self.go((t.0 - a.0) * 12 + t.1 as i32 - a.1 as i32);
            }
            // Soluk gunler o aya goturur; ayin gunune basinca o gune not yazilir.
            Hit::Day(n) => match date::grid(self.at.0, self.at.1)[n] {
                (d, 0) => return Some(Action::NoteFrom(format!("{d} {} 09:00 ", date::month(self.at.1)))),
                (_, by) => self.go(by as i32),
            },
            Hit::Edit => {
                self.start_edit();
                return Some(Action::FindCity(String::new()));
            }
            Hit::Row(n) => return self.pick(ctx, n),
        }
        None
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        self.go(-steps.signum());
        None
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        let n = self.found(ctx).len();
        let Some(text) = &mut self.edit else {
            match k {
                Key::Esc => return Some(Action::Back),
                Key::Left => self.go(-1),
                Key::Right => self.go(1),
                Key::Up => self.go(-12),
                Key::Down => self.go(12),
                Key::Enter => {
                    self.start_edit();
                    return Some(Action::FindCity(String::new()));
                }
                _ => {}
            }
            return None;
        };
        match k {
            Key::Esc => self.edit = None,
            Key::Up if n > 0 => self.sel = (self.sel + n - 1) % n,
            Key::Down if n > 0 => self.sel = (self.sel + 1) % n,
            // Metin son aramadan beri degismediyse Enter secili sonucu alir.
            Key::Enter if n > 0 && text.text() == self.asked => return self.pick(ctx, self.sel),
            Key::Enter if text.text().trim().chars().count() > 1 => {
                self.asked = text.text().into();
                self.sel = 0;
                return Some(Action::FindCity(self.asked.trim().to_string()));
            }
            k => {
                if let Some(Typed::Copy(t, _)) = text.key(k) {
                    return Some(Action::Clip(t));
                }
            }
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 25.0, self.mouse);
        let s = self.slide.x.clamp(-1.0, 1.0);
        let (x, sub) = (r.x + IN + 6.0 + back, self.subtitle(ctx, hot));
        // Eski ay kayip solar, yeni ay yerine gelir.
        for ((y, m), a, off) in [(self.old, s.abs(), s - s.signum()), (self.at, 1.0 - s.abs(), s)] {
            c.with_alpha(a, |c| {
                let t = format!("{} {y}", date::month(m));
                c.label(&t, x + off * 14.0, r.y + 25.0, 18.0, Weight::Bold, WHITE);
                let day = if let (Some(Hit::Day(n)), true) = (hot, s == 0.0) { Some(n) } else { None };
                let q = Rect::new(r.x + off * 26.0, r.y, r.w, r.h);
                self.month(ctx, c, q, (y, m), day);
            });
        }
        let away = self.at != Self::today(ctx) && !matches!(hot, Some(Hit::Day(_)));
        c.label_fit(&sub, x, r.y + 46.0, 11.5, Weight::Medium, if away { ctx.cfg.accent } else { WHITE.a(0.62) }, W - 96.0);
        for (next, icon, h) in [(false, Icon::CaretLeft, Hit::Prev), (true, Icon::CaretRight, Hit::Next)] {
            let q = Self::arrow(r, next);
            c.fill(q, 15.0, WHITE.a(if hot == Some(h) { 0.18 } else { 0.08 }));
            c.icon(icon, (q.cx(), q.cy()), 13.0, WHITE.a(0.9));
        }
        for (n, d) in (0..7).map(date::short).enumerate() {
            let q = Self::cell(r, n);
            center(c, d, q.cx(), r.y + NAMES + 6.0, 10.5, Weight::SemiBold, WHITE.a(0.42));
        }
        c.fill(Rect::new(r.x + 18.0, r.y + SKY, r.w - 36.0, 1.0), 0.0, WHITE.a(0.10));
        if self.edit.is_some() {
            // Panel boyu daha yeni uzuyorsa tasan satirlar gorunmesin.
            let a = 1.0 - ((self.want(ctx) - r.h).abs() / 60.0).min(1.0);
            c.with_alpha(a, |c| self.search(ctx, c, r, hot));
        } else {
            let a = 1.0 - ((self.want(ctx) - r.h).abs() / 60.0).min(1.0);
            c.with_alpha(a, |c| self.sky(ctx, c, r, hot));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Clock;
    use crate::weather::{City, Place};

    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.state.clock = Clock { hour: 9, minute: 0, weekday: 0, day: 27, month: 12, year: 2026 };
        c
    }
    fn at(r: Rect) -> (f32, f32) {
        (r.cx(), r.cy())
    }

    #[test]
    fn aylar_arasinda_gezilir() {
        let c = ctx();
        let mut p = Calendar::new(&c);
        let r = p.panel();
        p.click(&c, at(Calendar::arrow(r, true)), Button::Left);
        assert_eq!(p.at, (2027, 1));
        p.wheel(&c, (50.0, 50.0), 1);
        p.wheel(&c, (50.0, 50.0), 1);
        assert_eq!(p.at, (2026, 11));
        p.key(&c, Key::Up);
        assert_eq!(p.at, (2025, 11));
        p.click(&c, (r.x + 40.0, r.y + 25.0), Button::Left);
        assert_eq!(p.at, (2026, 12), "basliga basinca bugune doner");
        assert_eq!(p.click(&c, at(Calendar::cell(r, 28)), Button::Left), Some(Action::NoteFrom("28 Aralık 09:00 ".into())));
        // Tablonun ilk kutusu 30 Kasim
        p.click(&c, at(Calendar::cell(r, 0)), Button::Left);
        assert_eq!(p.at, (2026, 11));
        for _ in 0..3000 {
            p.key(&c, Key::Down);
        }
        assert_eq!(p.at.0, 2199);
    }

    #[test]
    fn sehir_secilir() {
        let mut c = ctx();
        let mut p = Calendar::new(&c);
        let h = p.head(&c, p.panel());
        assert_eq!(p.click(&c, at(h), Button::Left), Some(Action::FindCity(String::new())));
        assert_eq!(p.key(&c, Key::Enter), None, "bos arama gonderilmez");
        "van ".chars().for_each(|k| drop(p.key(&c, Key::Char(k))));
        assert_eq!(p.key(&c, Key::Enter), Some(Action::FindCity("van".into())));
        let place = |n: &str| Place { city: City { name: n.into(), at: Some((1.0, 2.0)) }, area: "Türkiye".into() };
        c.state.places = Places::Found(vec![place("Van"), place("Vanlı")]);
        p.changed(&c);
        p.key(&c, Key::Down);
        assert_eq!(p.key(&c, Key::Enter), Some(Action::SetCity(Some(place("Vanlı").city))));
        assert!(p.edit.is_none());
        // Sehir varken kapatma satiri cikar.
        c.cfg.city = Some(place("Van").city);
        c.state.places = Places::None;
        p.start_edit();
        p.height.jump(p.want(&c));
        let r = p.row(&c, p.panel(), 0);
        assert_eq!(p.click(&c, at(r), Button::Left), Some(Action::SetCity(None)));
        // Sonuclar en kalabalik haliyle bile pencereye sigar.
        c.state.places = Places::Found((0..5).map(|_| place("Van")).collect());
        p.start_edit();
        assert!(p.want(&c) <= MAX_H);
    }
}
