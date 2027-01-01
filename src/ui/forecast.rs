//! Ayrintili hava durumu. Hava widget'ina basinca ekranin ortasinda acilir: simdiki hava, 24 saatlik
//! egri, on gun ve ruzgar, nem, gunes gibi ayrintilar.

use super::{center, mark, panel_glass, Button, Key, Surface, PAD};
use crate::anim::Spring;
use crate::date;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel, Sky};
use crate::text::Weight;
use crate::weather::{clock, degrees, describe, look, uv_name, wind_name, Weather};

const W: f32 = 800.0;
const IN: f32 = 14.0;
const GAP: f32 = 10.0;
const HERO: f32 = 122.0;
const HOURS: f32 = 158.0;
const ROW: f32 = 27.0;
const DAYS: usize = 10;
const LOW: f32 = 34.0 + DAYS as f32 * ROW + 6.0;
const H: f32 = 2.0 * IN + HERO + HOURS + LOW + 2.0 * GAP;
/// On gunluk listenin eni; kalani ayrintilar
const LIST: f32 = 400.0;
const RAIN: Rgba = Rgba(120, 190, 255, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    City,
    Close,
    Hour(usize),
}

pub struct Forecast {
    mouse: Option<(f32, f32)>,
    /// Acilirken egri ve cubuklar 0'dan 1'e buyur.
    grow: Spring,
}

/// Sicakligin rengi: soguk mavi, ilik yesil, sicak turuncu
fn heat(t: f32) -> Rgba {
    const S: [(f32, Rgba); 6] = [
        (-10.0, Rgba(120, 140, 255, 1.0)),
        (2.0, Rgba(90, 190, 255, 1.0)),
        (12.0, Rgba(90, 220, 190, 1.0)),
        (20.0, Rgba(190, 220, 90, 1.0)),
        (28.0, Rgba(255, 190, 70, 1.0)),
        (38.0, Rgba(255, 96, 70, 1.0)),
    ];
    let n = S.iter().rposition(|s| s.0 <= t).unwrap_or(0).min(S.len() - 2);
    let ((a, x), (b, y)) = (S[n], S[n + 1]);
    crate::theme::mix(x, y, ((t - a) / (b - a)).clamp(0.0, 1.0))
}

/// Ust kartin gok rengi: ustu, alti
fn heaven(w: &Weather) -> (Rgba, Rgba) {
    let k = |a: (u8, u8, u8), b: (u8, u8, u8)| (Rgba(a.0, a.1, a.2, 0.92), Rgba(b.0, b.1, b.2, 0.92));
    match (w.code, w.day) {
        (95..=99, _) => k((44, 42, 74), (84, 78, 122)),
        (71..=77 | 85 | 86, true) => k((104, 134, 172), (158, 184, 212)),
        (0..=2, true) => k((34, 112, 206), (104, 176, 238)),
        (0..=2, false) => k((16, 20, 58), (54, 56, 116)),
        (_, true) => k((74, 98, 130), (120, 144, 172)),
        (_, false) => k((28, 34, 56), (62, 72, 100)),
    }
}

impl Forecast {
    pub fn new(_: &Ctx) -> Self {
        let mut grow = Spring::new(0.0, 0.55, 0.0);
        grow.to(1.0);
        Self { mouse: None, grow }
    }
    fn panel() -> Rect {
        Rect::new(PAD, PAD, W, H)
    }
    fn hero(r: Rect) -> Rect {
        Rect::new(r.x + IN, r.y + IN, W - 2.0 * IN, HERO)
    }
    fn hours(r: Rect) -> Rect {
        Rect::new(r.x + IN, r.y + IN + HERO + GAP, W - 2.0 * IN, HOURS)
    }
    fn button(r: Rect, n: usize) -> Rect {
        let h = Self::hero(r);
        Rect::new(h.x + h.w - 38.0 - n as f32 * 34.0, h.y + 10.0, 28.0, 28.0)
    }
    /// `n`. saatin egrideki yatay yeri
    fn hour_x(q: Rect, n: usize, all: usize) -> f32 {
        q.x + 30.0 + n as f32 * (q.w - 60.0) / (all.max(2) - 1) as f32
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = Self::panel();
        for (n, h) in [Hit::Close, Hit::City].into_iter().enumerate() {
            if Self::button(r, n).inset(-2.0).has(p) {
                return Some(h);
            }
        }
        let (q, all) = (Self::hours(r), ctx.state.weather.as_ref()?.hours.len());
        if !q.has(p) || all < 2 {
            return None;
        }
        let step = (q.w - 60.0) / (all - 1) as f32;
        Some(Hit::Hour((((p.0 - q.x - 30.0) / step).round().max(0.0) as usize).min(all - 1)))
    }

    fn head(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, w: &Weather) {
        let (top, low) = heaven(w);
        c.fill_gradient(q, 18.0, top, low);
        let (icon, col) = look(w.code, w.day);
        if w.code <= 2 {
            c.glow_in(q, 18.0, (q.x + 70.0, q.cy()), 150.0, col.a(if w.day { 0.42 } else { 0.22 }));
        }
        c.on_dark(|c| {
            c.sky(icon, (q.x + 70.0, q.cy()), 92.0, col);
            let t = c.text.line_tabular(&degrees(w.temp), 68.0 * c.s, Weight::Bold);
            c.draw(&t, q.x + 132.0, q.cy(), WHITE);
            let x = q.x + 132.0 + t.width / c.s + 20.0;
            let room = q.x + q.w - 90.0 - x;
            let city = ctx.cfg.city.as_ref().map_or("", |c| &c.name);
            c.own(|c| c.label_fit(city, x, q.y + 34.0, 21.0, Weight::Bold, WHITE, room));
            c.label_fit(describe(w.code), x, q.y + 60.0, 15.0, Weight::SemiBold, WHITE.a(0.95), room);
            let mut t = format!("Hissedilen {}", degrees(w.feels));
            if let Some(d) = w.days.first() {
                t = format!("En yüksek {}   En düşük {}   {t}", degrees(d.hi), degrees(d.lo));
            }
            c.label_fit(&t, x, q.y + 85.0, 13.0, Weight::Medium, WHITE.a(0.85), q.x + q.w - 16.0 - x);
        });
    }

    fn curve(&self, ctx: &Ctx, c: &mut Canvas, q: Rect, w: &Weather, hot: Option<usize>) {
        c.fill(q, 16.0, WHITE.a(0.07));
        let all = w.hours.len();
        if all < 2 {
            return center(c, "Saatlik tahmin alınamadı", q.cx(), q.cy(), 13.0, Weight::Medium, WHITE.a(0.6));
        }
        let title = match hot.and_then(|n| w.hours.get(n)) {
            Some(h) => {
                let rain = h.rain.map_or(String::new(), |r| format!(", yağış ihtimali %{r}"));
                format!("{:02}:00   {}, {}{rain}, rüzgâr {} km/sa", h.hour, degrees(h.temp), describe(h.code), h.wind.round() as i32)
            }
            None => "Önümüzdeki 24 saat".into(),
        };
        c.label_fit(&title, q.x + 14.0, q.y + 17.0, 12.0, Weight::SemiBold, WHITE.a(if hot.is_some() { 0.95 } else { 0.62 }), q.w - 28.0);
        let (lo, hi) = w.hours.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.temp), m.1.max(h.temp)));
        // Butun gun ayni sicaklikta kalirsa duz cizgi ortada dursun.
        let (mid, wide) = ((lo + hi) / 2.0, (hi - lo).max(4.0));
        let (top, low) = (q.y + 86.0, q.y + 112.0);
        let y = |t: f32| (top + low) / 2.0 - (t - mid) / wide * (low - top) * self.grow.x;
        let pts: Vec<_> = w.hours.iter().enumerate().map(|(n, h)| (Self::hour_x(q, n, all), y(h.temp))).collect();
        let mut under = pts.clone();
        under.extend([(pts[all - 1].0, q.y + 128.0), (pts[0].0, q.y + 128.0)]);
        c.area(&under, heat(hi).a(0.30), heat(lo).a(0.02));
        for (n, p) in pts.windows(2).enumerate() {
            c.line(p, 2.5, heat((w.hours[n].temp + w.hours[n + 1].temp) / 2.0));
        }
        if let Some(p) = hot.and_then(|n| pts.get(n)) {
            c.fill(Rect::new(p.0 - 0.5, q.y + 30.0, 1.0, 98.0), 0.0, WHITE.a(0.35));
            c.fill(Rect::new(p.0 - 4.5, p.1 - 4.5, 9.0, 9.0), 4.5, WHITE);
        }
        for (n, h) in w.hours.iter().enumerate().step_by(2) {
            let x = pts[n].0;
            let (icon, col) = look(h.code, h.day);
            c.sky(icon, (x, q.y + 44.0), 22.0, col);
            center(c, &degrees(h.temp), x, pts[n].1 - 13.0, 12.5, Weight::Bold, WHITE);
            if let Some(p) = h.rain.filter(|p| *p >= 20) {
                center(c, &format!("%{p}"), x, q.y + 125.0, 10.0, Weight::SemiBold, RAIN);
            }
            let name = if n == 0 { "Şimdi".into() } else if ctx.cfg.clock24 { format!("{:02}", h.hour) } else { clock(h.hour as u16 * 60, false) };
            center(c, &name, x, q.y + 143.0, 11.0, Weight::SemiBold, WHITE.a(if n == 0 { 0.95 } else { 0.62 }));
        }
    }

    fn list(&self, c: &mut Canvas, q: Rect, w: &Weather) {
        c.fill(q, 16.0, WHITE.a(0.07));
        c.label(&format!("{} günlük tahmin", w.days.len().min(DAYS)), q.x + 14.0, q.y + 18.0, 12.0, Weight::SemiBold, WHITE.a(0.62));
        let days = || w.days.iter().take(DAYS);
        let (lo, hi) = days().fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.lo), m.1.max(d.hi)));
        let (x0, wide) = (q.x + 204.0, 138.0);
        let at = |t: f32| x0 + (t - lo) / (hi - lo).max(1.0) * wide;
        for (n, d) in days().enumerate() {
            let y = q.y + 34.0 + (n as f32 + 0.5) * ROW;
            let name = if n == 0 { "Bugün" } else { match date::day(d.weekday as usize) {
                // Azericede iki kelimelik gunler sigmaz.
                long if long.contains(' ') => date::short(d.weekday as usize),
                day => day,
            } };
            c.label_fit(name, q.x + 14.0, y, 13.0, if n == 0 { Weight::Bold } else { Weight::SemiBold }, WHITE.a(0.94), 78.0);
            let (icon, col) = look(d.code, true);
            c.sky(icon, (q.x + 108.0, y), 21.0, col);
            if let Some(p) = d.rain.filter(|p| *p >= 10) {
                c.label(&format!("%{p}"), q.x + 125.0, y, 11.0, Weight::SemiBold, RAIN);
            }
            center(c, &degrees(d.lo), q.x + 180.0, y, 12.5, Weight::SemiBold, WHITE.a(0.6));
            center(c, &degrees(d.hi), q.x + q.w - 28.0, y, 12.5, Weight::Bold, WHITE);
            c.fill(Rect::new(x0, y - 2.5, wide, 5.0), 2.5, WHITE.a(0.10));
            let (a, b) = (at(d.lo), at(d.hi).max(at(d.lo) + 5.0));
            let b = a + (b - a) * self.grow.x;
            // Renk soldan saga degistigi icin cubuk kisa parcalarla cizilir.
            let parts = 12;
            for i in 0..parts {
                let f = i as f32 / (parts - 1) as f32;
                let p = |f: f32| a + 2.5 + (b - a - 5.0).max(0.0) * f;
                let to = (i + 1).min(parts - 1) as f32 / (parts - 1) as f32;
                c.line(&[(p(f), y), (p(to) + 0.01, y)], 5.0, heat(d.lo + (d.hi - d.lo) * f));
            }
            if n == 0 {
                let x = at(w.temp.clamp(d.lo, d.hi)).clamp(a + 2.5, b.max(a + 2.5));
                c.fill(Rect::new(x - 4.5, y - 4.5, 9.0, 9.0), 4.5, Rgba(20, 16, 30, 0.75));
                c.fill(Rect::new(x - 3.0, y - 3.0, 6.0, 6.0), 3.0, WHITE);
            }
        }
    }

    /// Ayrinti kutusu: baslik, buyuk deger ve altinda kisa aciklama
    fn tile(c: &mut Canvas, q: Rect, name: &str, big: &str, note: &str) {
        c.fill(q, 16.0, WHITE.a(0.07));
        c.label(name, q.x + 13.0, q.y + 17.0, 11.5, Weight::SemiBold, WHITE.a(0.62));
        c.label_fit(big, q.x + 13.0, q.y + 43.0, 22.0, Weight::Bold, WHITE, q.w - 26.0);
        c.label_fit(note, q.x + 13.0, q.y + q.h - 17.0, 11.5, Weight::Medium, WHITE.a(0.72), q.w - 26.0);
    }

    fn details(&self, ctx: &Ctx, c: &mut Canvas, area: Rect, w: &Weather) {
        let (tw, th) = ((area.w - GAP) / 2.0, (area.h - 2.0 * GAP) / 3.0);
        let at = |n: usize| Rect::new(area.x + (n % 2) as f32 * (tw + GAP), area.y + (n / 2) as f32 * (th + GAP), tw, th);
        let today = w.days.first();

        let q = at(0);
        Self::tile(c, q, "Rüzgâr", &format!("{} km/sa", w.wind.round() as i32), &match (w.dir, w.gust) {
            (Some(d), Some(g)) => format!("{}, hamle {}", wind_name(d), g.round() as i32),
            (Some(d), None) => wind_name(d).into(),
            _ => String::new(),
        });
        if let Some(d) = w.dir {
            let m = (q.x + q.w - 26.0, q.y + 26.0);
            c.ring(m, 14.0, 1.5, 0.0, WHITE.a(0.25), WHITE);
            // Ok ruzgarin gittigi yonu gosterir.
            let a = (d as f32 + 180.0).to_radians();
            let p = |r: f32, t: f32| (m.0 + r * (a + t).sin(), m.1 - r * (a + t).cos());
            c.line(&[p(-9.0, 0.0), p(9.0, 0.0)], 2.0, ctx.cfg.accent);
            c.line(&[p(5.5, 0.75), p(9.0, 0.0), p(5.5, -0.75)], 2.0, ctx.cfg.accent);
        }

        let q = at(1);
        Self::tile(c, q, "Güneş", "", "");
        if let Some((up, down)) = today.and_then(|d| d.sun).filter(|s| s.1 > s.0) {
            let f = (w.minute as f32 - up as f32) / (down - up) as f32;
            let (m, rad) = ((q.cx(), q.y + 62.0), 33.0);
            let p = |f: f32| (m.0 - rad * 1.5 * (f * std::f32::consts::PI).cos(), m.1 - rad * (f * std::f32::consts::PI).sin());
            let arc = |to: f32| (0..=24).map(|i| p(to * i as f32 / 24.0)).collect::<Vec<_>>();
            c.line(&arc(1.0), 2.0, WHITE.a(0.22));
            if (0.0..=1.0).contains(&f) {
                let sun = Rgba(255, 206, 92, 1.0);
                let f = f * self.grow.x;
                c.line(&arc(f.max(0.01)), 2.5, sun);
                let s = p(f);
                c.fill(Rect::new(s.0 - 5.0, s.1 - 5.0, 10.0, 10.0), 5.0, sun);
            }
            for (x, t) in [(q.x + 32.0, up), (q.x + q.w - 32.0, down)] {
                center(c, &clock(t, ctx.cfg.clock24), x, q.y + q.h - 17.0, 12.0, Weight::Bold, WHITE);
            }
        }

        let q = at(2);
        Self::tile(c, q, "Nem", &format!("%{}", w.humidity), &w.dew.map_or(String::new(), |d| format!("Çiy noktası {}", degrees(d))));
        c.ring((q.x + q.w - 26.0, q.y + 26.0), 12.0, 4.0, w.humidity as f32 / 100.0 * self.grow.x, WHITE.a(0.14), RAIN);

        let q = at(3);
        let uv = today.and_then(|d| d.uv);
        Self::tile(c, q, "UV (en yüksek)", &uv.map_or("-".into(), |v| (v.round() as i32).to_string()), "");
        if let Some(v) = uv {
            c.label_fit(uv_name(v), q.x + 42.0, q.y + 44.0, 12.5, Weight::SemiBold, WHITE.a(0.8), q.w - 54.0);
            let b = Rect::new(q.x + 13.0, q.y + q.h - 20.0, q.w - 26.0, 5.0);
            c.fill(b, 2.5, WHITE.a(0.12));
            let to = (v / 11.0).clamp(0.05, 1.0) * self.grow.x;
            c.fill(Rect::new(b.x, b.y, (b.w * to).max(5.0), b.h), 2.5, heat(4.0 + v * 3.2));
        }

        let sum = today.and_then(|d| d.sum);
        let big = sum.map_or("-".into(), |v| if v < 0.05 { "0 mm".into() } else { format!("{v:.1} mm").replace('.', ",") });
        let note = today.and_then(|d| d.rain).map_or(String::new(), |r| format!("Bugün ihtimal %{r}"));
        Self::tile(c, at(4), "Yağış", &big, &note);

        let big = w.press.map_or("-".into(), |p| format!("{} hPa", p.round() as i32));
        let note = w.view.map_or(String::new(), |v| format!("Görüş {} km", if v < 10_000.0 { format!("{:.1}", v / 1000.0).replace('.', ",") } else { ((v / 1000.0).round() as i32).to_string() }));
        Self::tile(c, at(5), "Basınç", &big, &note);
    }
}

impl Surface for Forecast {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let (w, h) = (W + 2.0 * PAD, H + 2.0 * PAD);
        Rect::new((ctx.screen.0 - w) / 2.0, ((ctx.screen.1 - h) / 2.0).max(0.0), w, h)
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        ((ctx.screen.1 - 120.0) / (H + 2.0 * PAD)).min(ctx.screen.0 / (W + 2.0 * PAD)).min(super::compact(ctx)).clamp(0.6, 1.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.grow.step(dt * ctx.cfg.speed)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let was = self.mouse.and_then(|p| self.hit(ctx, p));
        self.mouse = p;
        was != p.and_then(|p| self.hit(ctx, p))
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        match self.hit(ctx, p).filter(|_| b == Button::Left)? {
            // Sehir takvim panelindeki aramadan secilir.
            Hit::City => Some(Action::Panel(Panel::Calendar)),
            Hit::Close => Some(Action::ClosePanel),
            Hit::Hour(_) => None,
        }
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::ClosePanel)
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        c.glass(r, 26.0, &ctx.back, &panel_glass(ctx));
        match &ctx.state.weather {
            Some(w) => {
                self.head(ctx, c, Self::hero(r), w);
                self.curve(ctx, c, Self::hours(r), w, if let Some(Hit::Hour(n)) = hot { Some(n) } else { None });
                let y = r.y + IN + HERO + HOURS + 2.0 * GAP;
                self.list(c, Rect::new(r.x + IN, y, LIST, LOW), w);
                let x = r.x + IN + LIST + GAP;
                self.details(ctx, c, Rect::new(x, y, r.x + W - IN - x, LOW), w);
            }
            None => {
                let t = match (&ctx.cfg.city, ctx.state.sky) {
                    (None, _) => "Önce şehrini seç",
                    (_, Sky::Failed) => "Alınamadı, birazdan yine denerim",
                    _ => "Hava durumu alınıyor…",
                };
                center(c, t, r.cx(), r.cy(), 16.0, Weight::SemiBold, WHITE.a(0.85));
            }
        }
        for (n, (icon, h)) in [(Icon::Close, Hit::Close), (Icon::Pencil, Hit::City)].into_iter().enumerate() {
            let q = Self::button(r, n);
            c.on_dark(|c| {
                c.fill(q, 14.0, Rgba(0, 0, 0, if hot == Some(h) { 0.42 } else { 0.22 }));
                c.icon(icon, (q.cx(), q.cy()), 12.5, WHITE.a(0.95));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{City, Day, Hour};

    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.cfg.city = Some(City { name: "Örnekşehir".into(), at: Some((1.0, 2.0)) });
        let codes = [3, 3, 61, 63, 80, 3, 2, 1, 0, 0, 1, 2, 3];
        let hours = (0..25).map(|n| Hour {
            hour: ((15 + n) % 24) as u8,
            temp: 9.0 + 5.0 * (n as f32 / 3.8).cos(),
            code: codes[n / 2],
            rain: Some([0, 10, 60, 85, 45, 15, 0][n / 4]),
            wind: 14.0,
            day: !(3..17).contains(&n),
        });
        let days = [(13, 5, 63, 85), (9, 2, 61, 60), (4, -3, 73, 75), (2, -6, 71, 40), (6, -2, 3, 5), (11, 1, 1, 0), (15, 4, 0, 0), (16, 7, 2, 5), (12, 6, 95, 70), (10, 3, 45, 15)];
        let days = days.iter().enumerate().map(|(n, d)| Day {
            weekday: ((n + 1) % 7) as u8, hi: d.0 as f32, lo: d.1 as f32, code: d.2, rain: Some(d.3), sun: Some((490, 1055)), uv: Some(2.4), sum: Some(6.4),
        });
        c.state.weather = Some(Weather {
            temp: 12.6, feels: 10.1, humidity: 71, wind: 14.0, code: 2, day: true, minute: 915,
            gust: Some(31.0), dir: Some(238), press: Some(1011.6), view: Some(24500.0), dew: Some(6.8),
            hours: hours.collect(), days: days.collect(),
        });
        c
    }

    #[test]
    fn saat_sehir_ve_kapat_bulunur() {
        let c = ctx();
        let mut f = Forecast::new(&c);
        let r = Forecast::panel();
        let mid = |q: Rect| (q.cx(), q.cy());
        assert_eq!(f.click(&c, mid(Forecast::button(r, 0)), Button::Left), Some(Action::ClosePanel));
        assert_eq!(f.click(&c, mid(Forecast::button(r, 1)), Button::Left), Some(Action::Panel(Panel::Calendar)));
        let q = Forecast::hours(r);
        for n in [0, 7, 24] {
            assert_eq!(f.hit(&c, (Forecast::hour_x(q, n, 25), q.cy())), Some(Hit::Hour(n)));
        }
        assert_eq!(f.hit(&c, (q.x + 1.0, q.cy())), Some(Hit::Hour(0)), "kenar en yakin saate duser");
        assert_eq!(f.hit(&Ctx::empty((800.0, 600.0)), mid(q)), None);
        // Dusuk ekranda kuculerek sigar.
        let small = Ctx::empty((1366.0, 768.0));
        assert!(f.shrink(&small) * (H + 2.0 * PAD) <= 768.0);
    }

    /// `BUGU_RESIM`: 1200x700 BGRA; sonucu yanina `.hava` ve eksik veriyle `.hava2` olarak yazar.
    #[test]
    #[ignore]
    fn hava_resmi() {
        use crate::gfx::{Backdrop, GlassCache};
        let file = std::env::var("BUGU_RESIM").unwrap();
        let src = std::fs::read(&file).unwrap();
        for (end, bare) in [("hava", false), ("hava2", true)] {
            let mut px = src.clone();
            let mut c = ctx();
            c.screen = (1200.0, 700.0);
            (c.cfg.clear, c.cfg.lens) = (0.85, 0.56);
            c.back = Backdrop::part(tiny_skia::Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(1200, 700).unwrap()).unwrap(), 1, (0.0, 0.0), None);
            if bare {
                let w = c.state.weather.as_mut().unwrap();
                (w.hours, w.dir, w.gust, w.press, w.view, w.dew, w.code, w.day) = (Vec::new(), None, None, None, None, None, 73, false);
                w.days.truncate(6);
                w.days.iter_mut().for_each(|d| (d.sun, d.uv, d.sum) = (None, None, None));
            }
            let mut f = Forecast::new(&c);
            while f.tick(&c, 0.02) {}
            let mut text = crate::text::Text::new(&[], |_| None);
            let (bw, bh) = ((W + 2.0 * PAD) as usize, (H + 2.0 * PAD) as usize);
            let at = ((1200 - bw) / 2, 0usize);
            if !bare {
                let q = Forecast::hours(Forecast::panel());
                f.hover(&c, Some((Forecast::hour_x(q, 9, 25), q.cy())));
            }
            let mut buf = vec![0u8; bw * bh * 4];
            f.paint(&c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, 1.0, (at.0 as f32, 0.0), &mut text, &mut GlassCache::default()).unwrap());
            for (n, q) in buf.chunks_exact(4).enumerate() {
                let (x, y) = (at.0 + n % bw, n / bw);
                if x < 1200 && y < 700 {
                    let i = (y * 1200 + x) * 4;
                    (0..3).for_each(|j| px[i + j] = (q[j] as u32 + px[i + j] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                }
            }
            std::fs::write(format!("{file}.{end}"), px).unwrap();
        }
    }
}
