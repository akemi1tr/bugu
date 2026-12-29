//! Dock'un ustunde yasayan kucuk penguen ve biriken kar. Kar fareyle supurulur, tiklayinca savrulur;
//! penguen karda yuvarlanir, kartopu atar, buyuyen simgelerin ustune tirmanir, sikilinca uyur.
//! Yalnizca dock gorunurken ve saniyede otuz kez oynar.

use super::decor::{Kind, Rand};
use crate::gfx::{Canvas, Rect, Rgba, BLACK, WHITE};
use std::f32::consts::PI;
use tiny_skia::PathBuilder;

/// Penguenin boyu
pub const TALL: f32 = 25.0;
/// Karin tutuldugu sutun sayisi; dock'un eni degisse de kar yerinde kalir.
const COLS: usize = 180;
const DEEP: f32 = 7.5;
/// Fare dock'a bu kadar sure ugramazsa penguen uyur, saniye.
const BORED: f32 = 45.0;

struct Flake {
    at: (f32, f32),
    v: (f32, f32),
    r: f32,
    age: f32,
    /// Savrulan toz mu? Oyleyse kisa surede kaybolur, yere degince birikmez.
    dust: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Stand,
    Walk,
    /// Kartopu yuvarlar; top buyur
    Roll,
    /// Kartopu atar
    Throw,
    /// Gobeginin ustunde kayar
    Slide,
    Jump,
    Wave,
    Sleep,
}

/// Bir kareye giren her sey. Yerler dock govdesinin sol ust kosesine goredir; yukarisi eksi.
pub struct World<'a> {
    pub w: f32,
    pub radius: f32,
    pub mouse: Option<(f32, f32)>,
    /// Buyuyup govdeden tasan simgeler: (sol, sag, tepe)
    pub tops: &'a [(f32, f32, f32)],
    pub kind: Option<Kind>,
}

pub struct Pal {
    snow: Vec<f32>,
    air: Vec<Flake>,
    x: f32,
    y: f32,
    vy: f32,
    dir: f32,
    act: Do,
    /// Bu isin basindan beri gecen ve toplam sure
    t: f32,
    len: f32,
    ball: f32,
    step: f32,
    lonely: f32,
    /// Sevilince cikan kalpler: yer ve yas
    hearts: Vec<(f32, f32, f32)>,
    last: Option<(f32, f32)>,
    rand: Rand,
    born: bool,
}

impl Pal {
    pub fn new() -> Self {
        Self {
            snow: vec![0.0; COLS], air: Vec::new(), x: 0.0, y: 0.0, vy: 0.0, dir: 1.0, act: Do::Stand, t: 0.0, len: 1.0, ball: 0.0, step: 0.0,
            lonely: 0.0, hearts: Vec::new(), last: None, rand: Rand::new(41), born: false,
        }
    }

    /// Fare bir suredir ugramadi mi? Oyleyse daha seyrek oynar.
    pub fn calm(&self) -> bool {
        self.lonely > 5.0
    }

    pub fn asleep(&self) -> bool {
        self.act == Do::Sleep && self.air.iter().all(|f| !f.dust)
    }

    fn snowy(w: &World) -> bool {
        matches!(w.kind, Some(Kind::Snow | Kind::NewYear))
    }
    fn col(w: &World, x: f32) -> usize {
        ((x / w.w.max(1.0) * COLS as f32) as isize).clamp(0, COLS as isize - 1) as usize
    }
    /// Kosede kar tutunamaz.
    fn hold(w: &World, x: f32) -> f32 {
        ((x.min(w.w - x) - w.radius * 0.45) / 14.0).clamp(0.0, 1.0)
    }
    /// Govdenin kose kivrimi: kenarin kac birim asagida oldugu
    fn bend(w: &World, x: f32) -> f32 {
        let d = (w.radius - x.min(w.w - x)).clamp(0.0, w.radius);
        w.radius - (w.radius * w.radius - d * d).max(0.0).sqrt()
    }
    fn floor(&self, w: &World, x: f32) -> f32 {
        let snow = if Self::snowy(w) { self.snow[Self::col(w, x)] * 0.6 } else { 0.0 };
        let body = Self::bend(w, x) - snow;
        w.tops.iter().filter(|t| x > t.0 - 3.0 && x < t.1 + 3.0).map(|t| t.2).fold(body, f32::min)
    }

    fn begin(&mut self, a: Do, len: f32) {
        (self.act, self.t, self.len) = (a, 0.0, len);
        if a != Do::Roll {
            self.ball = 0.0;
        }
    }

    fn choose(&mut self, w: &World) {
        let near = w.mouse.is_some_and(|m| (m.0 - self.x).abs() < 160.0);
        if self.lonely > BORED {
            return self.begin(Do::Sleep, f32::MAX);
        }
        // Kenarda duruyorsa icerı doner.
        if self.x < w.w * 0.12 {
            self.dir = 1.0;
        } else if self.x > w.w * 0.88 {
            self.dir = -1.0;
        } else if self.rand.f() < 0.35 {
            self.dir = -self.dir;
        }
        let r = self.rand.f();
        let snowy = Self::snowy(w) && w.tops.is_empty();
        let (a, len) = match r {
            _ if snowy && near && r < 0.40 => (Do::Throw, 0.9),
            _ if snowy && r < 0.30 => (Do::Roll, self.rand.of(2.4, 4.2)),
            _ if snowy && r < 0.46 => (Do::Slide, 1.5),
            _ if r < 0.56 => (Do::Jump, 0.8),
            _ if near && r < 0.68 => (Do::Wave, 1.4),
            _ if r < 0.88 => (Do::Walk, self.rand.of(1.4, 3.4)),
            _ => (Do::Stand, self.rand.of(0.8, 2.0)),
        };
        if a == Do::Throw {
            if let Some(m) = w.mouse {
                self.dir = if m.0 > self.x { 1.0 } else { -1.0 };
            }
        }
        self.begin(a, len);
    }

    fn dust(&mut self, at: (f32, f32), n: usize, push: f32, up: f32) {
        for _ in 0..n {
            let v = (push + self.rand.of(-34.0, 34.0), -self.rand.of(0.35, 1.0) * up);
            let r = self.rand.of(0.8, 2.0);
            self.air.push(Flake { at: (at.0 + self.rand.of(-5.0, 5.0), at.1 - self.rand.of(0.0, 3.0)), v, r, age: 0.0, dust: true });
        }
    }

    pub fn play(&mut self, w: &World, dt: f32) {
        let dt = dt.min(0.1);
        if !self.born {
            (self.born, self.x) = (true, w.w * 0.32);
            // Ilk gorundugunde ince bir kar zaten vardir.
            for i in 0..COLS {
                let x = i as f32;
                self.snow[i] = 2.2 + 1.1 * (x * 0.11).sin() + 0.7 * (x * 0.31 + 1.0).sin();
            }
        }
        self.x = self.x.clamp(w.radius * 0.6, (w.w - w.radius * 0.6).max(w.radius * 0.6));
        if Self::snowy(w) {
            self.weather(w, dt);
        } else {
            self.air.retain(|f| f.dust);
        }
        self.touch(w, dt);
        for f in &mut self.air {
            f.age += dt;
            f.at.0 += f.v.0 * dt;
            f.at.1 += f.v.1 * dt;
            f.v.1 += if f.dust { 150.0 * dt } else { 0.0 };
        }
        self.settle(w);
        self.live(w, dt);
        for h in &mut self.hearts {
            (h.1, h.2) = (h.1 - 16.0 * dt, h.2 + dt);
        }
        self.hearts.retain(|h| h.2 < 1.1);
        self.last = w.mouse;
    }

    fn weather(&mut self, w: &World, dt: f32) {
        let deep = self.snow.iter().sum::<f32>() / COLS as f32;
        // Birikince seyrekler; kimse yokken de gece boyu birikmez.
        let rate = w.w / 34.0 * (1.0 - deep / (DEEP * 0.62)).clamp(0.12, 1.0);
        if self.rand.f() < rate * dt && self.air.len() < 90 {
            let (x, vx, vy) = (self.rand.of(0.0, w.w), self.rand.of(-6.0, 6.0), self.rand.of(17.0, 30.0));
            let r = self.rand.of(0.9, 1.8);
            self.air.push(Flake { at: (x, -48.0), v: (vx, vy), r, age: 0.0, dust: false });
        }
        // Dik yiginlar yanlara akar.
        for i in 1..COLS - 1 {
            let mid = (self.snow[i - 1] + self.snow[i + 1]) / 2.0;
            let d = (self.snow[i] - mid) * (2.6 * dt).min(0.4);
            if d.abs() > 0.004 {
                self.snow[i] -= d;
                self.snow[i - 1] += d / 2.0;
                self.snow[i + 1] += d / 2.0;
            }
        }
        self.snow.iter_mut().for_each(|h| *h = h.clamp(0.0, DEEP) * (1.0 - 0.004 * dt));
    }

    /// Fare kari onune katip surer.
    fn touch(&mut self, w: &World, dt: f32) {
        let Some(m) = w.mouse else {
            self.lonely += dt;
            return;
        };
        let moved = self.last.map_or((0.0, 0.0), |l| (m.0 - l.0, m.1 - l.1));
        if moved != (0.0, 0.0) {
            self.lonely = 0.0;
            if self.act == Do::Sleep {
                self.begin(Do::Jump, 0.8);
            }
        } else {
            self.lonely += dt;
        }
        if !Self::snowy(w) || !(-16.0..12.0).contains(&m.1) || moved.0.abs() < 0.6 {
            return;
        }
        let (a, b) = (Self::col(w, m.0 - moved.0), Self::col(w, m.0));
        let ahead = (b as isize + moved.0.signum() as isize * 6).clamp(0, COLS as isize - 1) as usize;
        let mut took = 0.0;
        for i in a.min(b).saturating_sub(2)..=(a.max(b) + 2).min(COLS - 1) {
            let t = self.snow[i] * 0.75;
            self.snow[i] -= t;
            took += t;
        }
        for k in 0..8 {
            let i = (ahead as isize + (k as isize - 3)).clamp(0, COLS as isize - 1) as usize;
            self.snow[i] = (self.snow[i] + took * 0.075).min(DEEP);
        }
        if took > 3.0 {
            let n = ((took / 5.0) as usize).clamp(1, 5);
            self.dust((m.0, Self::bend(w, m.0) - 2.0), n, moved.0 * 3.0, 46.0);
        }
    }

    fn settle(&mut self, w: &World) {
        let snow = &mut self.snow;
        self.air.retain(|f| {
            let floor = Self::bend(w, f.at.0) - snow[Self::col(w, f.at.0)];
            if f.at.0 < 0.0 || f.at.0 > w.w || f.age > if f.dust { 0.9 } else { 9.0 } {
                return false;
            }
            if f.at.1 < floor || f.v.1 < 0.0 {
                return true;
            }
            // Yere dusen tane birikir.
            let (c, add) = (Self::col(w, f.at.0) as isize, f.r * if f.dust { 0.16 } else { 0.42 } * Self::hold(w, f.at.0));
            for (d, k) in [(-2, 0.35), (-1, 0.8), (0, 1.0), (1, 0.8), (2, 0.35)] {
                let i = (c + d).clamp(0, COLS as isize - 1) as usize;
                snow[i] = (snow[i] + add * k).min(DEEP);
            }
            false
        });
    }

    fn live(&mut self, w: &World, dt: f32) {
        self.t += dt;
        let before = self.t - dt;
        match self.act {
            Do::Walk => {
                self.x += self.dir * 24.0 * dt;
                self.step += dt * 11.0;
            }
            Do::Roll => {
                self.x += self.dir * 17.0 * dt;
                self.step += dt * 9.0;
                self.ball = (self.ball + dt * 2.4).min(9.0);
                // Top gectigi yerdeki kari toplar.
                let c = Self::col(w, self.x + self.dir * 15.0);
                (c.saturating_sub(2)..(c + 3).min(COLS)).for_each(|i| self.snow[i] *= 1.0 - (3.0 * dt).min(0.8));
            }
            Do::Slide => {
                let v = 95.0 * (1.0 - self.t / self.len).max(0.0);
                self.x += self.dir * v * dt;
                if v > 25.0 && self.t > 0.2 {
                    let c = Self::col(w, self.x);
                    (c.saturating_sub(2)..(c + 3).min(COLS)).for_each(|i| self.snow[i] *= 1.0 - (6.0 * dt).min(0.8));
                    if self.rand.f() < 14.0 * dt {
                        self.dust((self.x + self.dir * 9.0, self.y), 2, self.dir * 40.0, 40.0);
                    }
                }
            }
            Do::Throw if before < 0.45 && self.t >= 0.45 => {
                let to = w.mouse.unwrap_or((self.x + self.dir * 90.0, -20.0));
                let far = (to.0 - self.x).clamp(-190.0, 190.0);
                self.air.push(Flake { at: (self.x + self.dir * 7.0, self.y - 17.0), v: (far * 1.7, -52.0), r: 3.0, age: 0.0, dust: true });
            }
            Do::Jump if before < 0.12 && self.t >= 0.12 => self.vy = -92.0,
            _ => {}
        }
        if self.x < w.radius * 0.7 || self.x > w.w - w.radius * 0.7 {
            self.dir = if self.x < w.w / 2.0 { 1.0 } else { -1.0 };
        }
        // Zemine iner; buyuyen simgenin tepesine yumusakca tirmanir.
        let floor = self.floor(w, self.x);
        self.vy += 330.0 * dt;
        self.y += self.vy * dt;
        if self.y >= floor {
            if self.vy > 60.0 && Self::snowy(w) && w.tops.is_empty() {
                self.dust((self.x, floor), 5, 0.0, 38.0);
            }
            self.y += (floor - self.y) * (18.0 * dt).min(1.0);
            self.vy = 0.0;
        }
        if self.t >= self.len {
            if self.act == Do::Roll && self.ball > 4.0 {
                // Yaptigi topu birakir, top dagilip yigin olur.
                let at = (self.x + self.dir * (8.0 + self.ball), self.y - self.ball * 0.5);
                let c = Self::col(w, at.0) as isize;
                (-4..=4).for_each(|d| {
                    let i = (c + d).clamp(0, COLS as isize - 1) as usize;
                    self.snow[i] = (self.snow[i] + self.ball * 0.4 * (1.0 - d.abs() as f32 / 5.0)).min(DEEP);
                });
                self.dust(at, 7, self.dir * 20.0, 50.0);
            }
            self.choose(w);
        } else if self.act != Do::Sleep && self.lonely > BORED * 1.5 {
            self.begin(Do::Sleep, f32::MAX);
        }
    }

    /// Penguene ya da kara tiklandi mi?
    pub fn click(&mut self, w: &World, p: (f32, f32)) -> bool {
        self.lonely = 0.0;
        if (p.0 - self.x).abs() < 13.0 && p.1 < self.y + 4.0 && p.1 > self.y - TALL - 8.0 {
            self.begin(Do::Jump, 0.9);
            for d in [-7.0, 0.0, 7.0] {
                self.hearts.push((self.x + d, self.y - TALL - 2.0 - self.rand.of(0.0, 5.0), -self.rand.of(0.0, 0.25)));
            }
            return true;
        }
        if !Self::snowy(w) || p.1 > 5.0 || p.1 < -DEEP - 12.0 {
            return false;
        }
        let c = Self::col(w, p.0);
        let mut took = 0.0;
        for i in c.saturating_sub(7)..(c + 8).min(COLS) {
            took += self.snow[i];
            self.snow[i] *= 0.12;
        }
        self.dust((p.0, Self::bend(w, p.0) - 2.0), (took / 2.2) as usize + 3, 0.0, 88.0);
        // Yakindaysa karsilik verir.
        if (p.0 - self.x).abs() < 170.0 {
            self.dir = if p.0 > self.x { 1.0 } else { -1.0 };
            self.begin(Do::Throw, 0.9);
        }
        true
    }

    /// Dock'un kenarindaki kar; `r` govdenin o anki yeri.
    pub fn paint_snow(&self, c: &mut Canvas, r: Rect, w: &World) {
        if !Self::snowy(w) {
            return;
        }
        let v = World { w: r.w, radius: w.radius, mouse: None, tops: &[], kind: w.kind };
        let at = |i: usize| (i as f32 + 0.5) / COLS as f32 * r.w;
        let (mut top, mut low) = (Vec::with_capacity(COLS * 2), Vec::with_capacity(COLS));
        for (i, h) in self.snow.iter().enumerate() {
            let x = at(i);
            let y = r.y + Self::bend(&v, x);
            top.push((r.x + x, y - h * Self::hold(&v, x)));
            low.push((r.x + x, y + 1.6 * Self::hold(&v, x)));
        }
        let line = top.clone();
        low.reverse();
        top.extend(low);
        c.area(&top, WHITE, Rgba(196, 220, 246, 1.0));
        c.line(&line, 0.9, WHITE.a(0.85));
        // Karda pariltilar
        for i in (3..COLS).step_by(11) {
            if self.snow[i] > 1.6 {
                let y = r.y + Self::bend(&v, at(i)) - self.snow[i] * 0.45;
                c.fill(Rect::new(r.x + at(i), y, 1.1, 1.1), 0.5, Rgba(130, 176, 232, 0.8));
            }
        }
    }

    /// Havadaki kar, kalpler ve penguen; `o` govdenin sol ust kosesi, buyutmeden onceki haliyle.
    pub fn paint(&self, c: &mut Canvas, o: (f32, f32), w: &World) {
        for f in &self.air {
            let a = if f.dust { (1.0 - f.age / 0.9).clamp(0.0, 1.0) } else { (f.age / 0.4).min(1.0) };
            let r = f.r;
            c.fill(Rect::new(o.0 + f.at.0 - r, o.1 + f.at.1 - r, 2.0 * r, 2.0 * r), r, WHITE.a(0.95 * a));
        }
        self.penguin(c, (o.0 + self.x, o.1 + self.y), w);
        for h in self.hearts.iter().filter(|h| h.2 > 0.0) {
            let a = (1.0 - h.2 / 1.1).clamp(0.0, 1.0);
            super::decor::heart(c, (o.0 + h.0 + (h.2 * 7.0).sin() * 1.6, o.1 + h.1), 7.0 * (h.2 * 6.0).min(1.0), Rgba(255, 82, 116, a));
        }
    }

    fn penguin(&self, c: &mut Canvas, at: (f32, f32), w: &World) {
        let (t, d) = (self.t, self.dir);
        let walk = matches!(self.act, Do::Walk | Do::Roll);
        let swing = if walk { self.step.sin() } else { 0.0 };
        let near = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
        // Egilme, yatma ve esneme
        let lie = match self.act {
            Do::Slide => near(0.0, 0.18) * (1.0 - near(self.len - 0.25, self.len)),
            _ => 0.0,
        };
        let crouch = match self.act {
            Do::Jump => (near(0.0, 0.1) * (1.0 - near(0.1, 0.2))) * 0.2,
            Do::Sleep => 0.16 + 0.03 * (t * 1.8).sin(),
            Do::Stand | Do::Wave => 0.02 * (t * 3.2).sin(),
            _ => 0.0,
        } - (self.vy.abs() / 900.0).min(0.1);
        let lean = swing * 0.09 + d * (if self.act == Do::Roll { 0.16 } else { 0.0 } + lie * PI * 0.46);
        let (sy, sx) = (1.0 - crouch, 1.0 + crouch * 0.6);
        let (sin, cos) = lean.sin_cos();
        // Yatinca govdenin ortasi alcalir.
        let base = (at.0, at.1 - lie * 5.0);
        let place = |x: f32, y: f32| {
            let (x, y) = (x * sx, y * sy);
            (base.0 + x * cos - y * sin, base.1 + x * sin + y * cos)
        };
        let oval = |c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, turn: f32, col: Rgba| {
            let r = tiny_skia::Rect::from_xywh(-rx * sx, -ry * sy, 2.0 * rx * sx, 2.0 * ry * sy);
            if let Some(p) = r.and_then(PathBuilder::from_oval) {
                c.shape(&p, place(x, y), 1.0, lean + turn, col);
            }
        };
        let poly = |c: &mut Canvas, v: &[(f32, f32)], col: Rgba| {
            let mut b = PathBuilder::new();
            v.iter().enumerate().for_each(|(i, p)| {
                let p = place(p.0, p.1);
                if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
            });
            b.close();
            if let Some(p) = b.finish() {
                c.shape(&p, (0.0, 0.0), 1.0, 0.0, col);
            }
        };
        let (ink, soft, foot) = (Rgba(38, 44, 62, 1.0), Rgba(66, 76, 104, 1.0), Rgba(255, 158, 46, 1.0));
        // Yerdeki golge
        if lie < 0.1 && self.vy.abs() < 1.0 {
            c.fill(Rect::new(at.0 - 8.0, at.1 - 1.2, 16.0, 2.6), 1.3, BLACK.a(0.22));
        }
        for s in [-1.0, 1.0] {
            let up = if walk { (self.step + if s > 0.0 { PI } else { 0.0 }).sin().max(0.0) * 2.4 } else { 0.0 };
            oval(c, s * 4.0 + d * 0.8, -1.2 - up, 3.6, 1.7, 0.0, foot);
        }
        // Arkadaki kanat
        let flap = |s: f32| match self.act {
            Do::Wave if s == d => -2.3 + 0.45 * (t * 13.0).sin(),
            Do::Throw if s == d => -2.7 + near(0.35, 0.5) * 2.9,
            Do::Jump if self.vy.abs() > 4.0 => -1.5 - 0.3 * (t * 24.0).sin(),
            Do::Roll => -1.25,
            Do::Slide => -0.5,
            _ => -0.28 - 0.16 * swing.abs(),
        };
        let wing = |c: &mut Canvas, s: f32| {
            let a = flap(s) * s;
            let (x, y) = (s * 7.4, -14.6);
            // Omuzdan asagi sarkar, omzun cevresinde doner.
            let (dx, dy) = (-(a.sin()) * 4.6, a.cos() * 4.6);
            oval(c, x + dx, y + dy, 2.2, 5.4, a, soft);
        };
        wing(c, -d);
        oval(c, 0.0, -11.2, 8.6, 10.6, 0.0, ink);
        oval(c, -d * 2.6, -14.0, 4.6, 6.6, 0.0, soft.a(0.55));
        oval(c, d * 1.0, -8.9, 6.2, 7.6, 0.0, Rgba(250, 252, 255, 1.0));
        // Yuz
        for s in [-1.0, 1.0] {
            oval(c, s * 2.9 + d * 1.6, -16.6, 3.3, 3.5, 0.0, Rgba(250, 252, 255, 1.0));
        }
        let asleep = self.act == Do::Sleep;
        let blink = asleep || (t * 0.9 + 0.3).fract() > 0.955;
        let look = w.mouse.map_or((d * 0.5, 0.0), |m| (((m.0 - self.x) / 60.0).clamp(-0.9, 0.9), ((m.1 - self.y + 16.0) / 60.0).clamp(-0.7, 0.7)));
        for s in [-1.0, 1.0] {
            let (x, y) = (s * 2.9 + d * 1.6, -17.0);
            if blink {
                oval(c, x, y + 0.5, 1.6, 0.45, 0.0, ink);
            } else {
                oval(c, x + look.0, y + look.1, 1.45, 1.75, 0.0, Rgba(18, 22, 34, 1.0));
                oval(c, x + look.0 + 0.45, y + look.1 - 0.65, 0.55, 0.55, 0.0, WHITE);
            }
            oval(c, s * 4.8 + d * 1.6, -14.2, 1.4, 0.9, 0.0, Rgba(255, 140, 150, 0.75));
        }
        poly(c, &[(d * 1.6 - 1.9, -15.2), (d * 1.6 + 1.9, -15.2), (d * 3.0, -12.8)], Rgba(255, 176, 58, 1.0));
        // Atki
        let red = Rgba(230, 60, 72, 1.0);
        let wave = (t * 5.0).sin() * 0.8 + swing;
        poly(c, &[(-d * 4.0, -12.6), (-d * 7.0, -12.2), (-d * 10.4, -7.4 + wave), (-d * 7.6, -6.4 + wave)], Rgba(202, 42, 58, 1.0));
        oval(c, 0.0, -12.2, 7.9, 1.9, 0.0, red);
        oval(c, d * 1.5, -12.7, 5.2, 0.6, 0.0, Rgba(255, 130, 134, 0.7));
        wing(c, d);
        // Yilbasinda kirmizi sapka, karda bere
        match w.kind {
            Some(Kind::NewYear) => {
                poly(c, &[(-6.0, -20.0), (6.0, -20.0), (-d * 1.0, -28.4), (-d * 6.4, -25.6 + wave * 0.6)], red);
                oval(c, 0.0, -20.0, 6.9, 1.7, 0.0, WHITE);
                oval(c, -d * 6.6, -25.4 + wave * 0.6, 1.9, 1.9, 0.0, WHITE);
            }
            Some(Kind::Snow) => {
                oval(c, 0.0, -20.6, 6.4, 3.6, 0.0, Rgba(74, 134, 232, 1.0));
                oval(c, 0.0, -19.2, 6.9, 1.6, 0.0, Rgba(166, 204, 255, 1.0));
                oval(c, 0.0, -24.6, 1.8, 1.8, 0.0, WHITE);
            }
            _ => {}
        }
        if self.ball > 0.5 {
            let (r, x) = (self.ball, at.0 + d * (8.0 + self.ball));
            let y = at.1 - r + 0.8;
            c.fill(Rect::new(x - r, y - r, 2.0 * r, 2.0 * r), r, Rgba(214, 230, 248, 1.0));
            c.fill(Rect::new(x - r * 0.92, y - r * 0.98, 1.7 * r, 1.7 * r), r * 0.85, WHITE);
            let a = self.step * 0.8 * d;
            c.fill(Rect::new(x + a.cos() * r * 0.5 - 0.8, y + a.sin() * r * 0.5 - 0.8, 1.6, 1.6), 0.8, Rgba(170, 200, 236, 0.9));
        }
        if self.act == Do::Throw && t < 0.45 {
            c.fill(Rect::new(at.0 + d * 8.0 - 2.6, at.1 - 26.0, 5.2, 5.2), 2.6, WHITE);
        }
        if asleep {
            for i in 0..2 {
                let k = (t * 0.45 + i as f32 * 0.5).fract();
                let l = c.text.line("z", (7.0 + 3.0 * k) * c.s, crate::text::Weight::Bold);
                c.draw(&l, at.0 + 8.0 + k * 7.0, at.1 - 24.0 - k * 12.0, WHITE.a((k * PI).sin() * 0.9));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world<'a>(mouse: Option<(f32, f32)>, tops: &'a [(f32, f32, f32)]) -> World<'a> {
        World { w: 500.0, radius: 24.0, mouse, tops, kind: Some(Kind::NewYear) }
    }

    #[test]
    fn kar_birikir_ama_tasmaz() {
        let mut p = Pal::new();
        (0..30 * 120).for_each(|_| p.play(&world(None, &[]), 1.0 / 30.0));
        let deep = p.snow.iter().sum::<f32>() / COLS as f32;
        assert!(deep > 1.5 && deep < DEEP * 0.9 && p.snow.iter().all(|h| (0.0..=DEEP).contains(h)), "{deep}");
        assert!(p.air.len() <= 120);
        assert_eq!(p.act, Do::Sleep, "kimse yokken uyur");
    }

    #[test]
    fn fare_kari_supurur() {
        let mut p = Pal::new();
        p.play(&world(None, &[]), 0.03);
        let sum = |p: &Pal, a: usize, b: usize| p.snow[a..b].iter().sum::<f32>();
        let before = sum(&p, 60, 100);
        for x in (150..300).step_by(6) {
            p.play(&world(Some((x as f32, -3.0)), &[]), 0.016);
        }
        assert!(sum(&p, 60, 100) < before * 0.75, "gectigi yer acilir");
        assert!(p.lonely < 0.1);
    }

    #[test]
    fn tiklamaya_karsilik_verir() {
        let mut p = Pal::new();
        let w = world(None, &[]);
        (0..20).for_each(|_| p.play(&w, 0.03));
        let at = (p.x, p.y - 10.0);
        assert!(p.click(&w, at) && p.act == Do::Jump && !p.hearts.is_empty());
        assert!(p.click(&w, (p.x + 80.0, -2.0)) && p.act == Do::Throw && p.dir == 1.0);
        assert!(!p.click(&w, (p.x + 80.0, 30.0)), "simgeye tiklama ona gelmez");
    }

    /// Buyuyen simgenin ustune cikar, simge kuculunce iner.
    #[test]
    fn simgeye_tirmanir() {
        let mut p = Pal::new();
        p.play(&world(None, &[]), 0.03);
        let x = p.x;
        let tops = [(x - 60.0, x + 60.0, -14.0)];
        for _ in 0..40 {
            p.x = x;
            p.play(&world(None, &tops), 0.03);
        }
        assert!(p.y < -10.0, "{}", p.y);
        for _ in 0..60 {
            p.x = x;
            p.play(&world(None, &[]), 0.03);
        }
        assert!(p.y > -DEEP - 26.0 && p.x > 0.0 && p.x < 500.0);
    }

    /// `BUGU_RESIM`: dock'un birkac ani ve buyuk pencerenin ustundeki serit (1800x1640 BGRA)
    #[test]
    #[ignore]
    fn oyun_resmi() {
        use crate::gfx::{Backdrop, GlassCache};
        use crate::state::{App, Ctx};
        use crate::ui::{self, Surface};
        let (w, h, k) = (1800usize, 1640usize, 2.0f32);
        // Mavi tepeler gibi bir duvar kagidi
        let mut px: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let (x, y) = ((i % w) as f32 / 1800.0, (i / w) as f32 / 1640.0);
                let v = 0.5 + 0.3 * (x * 9.0 + (y * 17.0).sin()).sin() + 0.2 * (y * 23.0 + x * 5.0).sin();
                [(90.0 + 130.0 * v) as u8, (60.0 + 90.0 * v * (1.0 - x)) as u8, (50.0 + 150.0 * v * x) as u8, 255]
            })
            .collect();
        let wall = tiny_skia::Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(w as u32, h as u32).unwrap()).unwrap();
        let mut c = Ctx::empty((900.0, 820.0));
        (c.scale, c.cfg.zoom, c.cfg.icon) = (k, 1.6, 34.0);
        c.back = Backdrop::part(wall, 1, (0.0, 0.0), None);
        (c.state.clock.year, c.state.clock.month, c.state.clock.day, c.state.clock.hour) = (2026, 12, 29, 19);
        c.state.apps = (0..7).map(|n| App { key: n.to_string(), name: "Uygulama".into(), target: String::new(), icon: None, pinned: true, windows: vec![1], active: false, attention: false }).collect();
        let mut text = crate::text::Text::new(&[], |_| None);
        let mut blit = |s: &mut dyn Surface, c: &Ctx, dy: i32, text: &mut crate::text::Text| {
            let b = s.bounds(c);
            let (bw, bh, x0, y0) = ((b.w * k) as usize, (b.h * k) as usize, (b.x * k) as i32, (b.y * k) as i32 + dy);
            let mut buf = vec![0u8; bw * bh * 4];
            let mut cache = GlassCache::default();
            s.paint(c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, k, (x0 as f32, y0 as f32), text, &mut cache).unwrap());
            for (n, q) in buf.chunks_exact(4).enumerate() {
                let (x, y) = (x0 + (n % bw) as i32, y0 + (n / bw) as i32);
                if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                    let i = (y as usize * w + x as usize) * 4;
                    (0..3).for_each(|j| px[i + j] = (q[j] as u32 + px[i + j] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                }
            }
        };
        let acts = [(Do::Walk, 0.6, None), (Do::Roll, 2.6, None), (Do::Slide, 0.7, None), (Do::Throw, 0.4, Some(560.0)), (Do::Wave, 0.7, None), (Do::Jump, 0.35, None), (Do::Sleep, 2.0, None)];
        for (n, (act, t, mouse)) in acts.into_iter().enumerate() {
            let mut d = ui::dock::Dock::new(&c);
            d.changed(&c);
            for _ in 0..200 {
                d.tick(&c, 0.016);
            }
            blit(&mut d, &c, -4000, &mut text);
            let b = d.bounds(&c);
            if let Some(x) = mouse {
                d.hover(&c, Some((x - b.x, b.h - 30.0)));
            }
            for _ in 0..60 + n * 40 {
                d.tick(&c, 0.03);
                d.play(&c, 0.03);
            }
            d.pal().begin(act, 5.0);
            (d.pal().dir, d.pal().x) = (1.0, 170.0);
            (0..(t / 0.03) as usize).for_each(|_| d.play(&c, 0.03));
            blit(&mut d, &c, -1400 + n as i32 * 230, &mut text);
        }
        // Serit
        c.strip = true;
        c.state.active_name = "Brave".into();
        let mut all: Vec<Box<dyn Surface>> = vec![Box::new(ui::strip::Strip), Box::new(ui::bar::Status::new()), Box::new(ui::bar::Active::new()), Box::new(ui::island::Island::new(&c))];
        for s in &mut all {
            s.changed(&c);
            blit(s.as_mut(), &c, -4000, &mut text);
            for _ in 0..100 {
                s.tick(&c, 0.03);
            }
            blit(s.as_mut(), &c, 0, &mut text);
        }
        std::fs::write(std::env::var("BUGU_RESIM").unwrap(), px).unwrap();
    }

    /// Dock'un ve adanin bir karesi ne kadar surer? Cam hazirken (yalnizca susler oynarken) ve arkasi degisince.
    #[test]
    #[ignore]
    fn sure() {
        use crate::gfx::{Backdrop, GlassCache};
        use crate::state::{App, Ctx};
        use crate::ui::{self, Surface};
        use std::time::Instant;
        let mut c = Ctx::empty((1920.0, 1080.0));
        (c.cfg.zoom, c.cfg.icon, c.state.clock.month, c.state.clock.day) = (1.6, 28.0, 12, 29);
        let icon = std::sync::Arc::new({ let mut m = tiny_skia::Pixmap::new(256, 256).unwrap(); m.data_mut().fill(180); m });
        c.state.apps = (0..14).map(|n| App { key: n.to_string(), name: "U".into(), target: String::new(), icon: Some(icon.clone()), pinned: true, windows: vec![1], active: false, attention: false }).collect();
        let back = |n: u8| Backdrop::part({ let mut m = tiny_skia::Pixmap::new(1100, 200).unwrap(); m.data_mut().chunks_exact_mut(4).enumerate().for_each(|(i, p)| p.copy_from_slice(&[(i % 251) as u8, n, (i / 1100) as u8, 255])); m }, 1, (420.0, 880.0), None);
        let mut text = crate::text::Text::new(&[], |_| None);
        let all: Vec<(&str, Box<dyn Surface>)> = vec![("dock", Box::new(ui::dock::Dock::new(&c))), ("ada", Box::new(ui::island::Island::new(&c)))];
        for (name, mut s) in all {
            c.back = back(1);
            s.changed(&c);
            let b = s.bounds(&c);
            let (w, h) = (b.w.ceil() as u32, b.h.ceil() as u32);
            let (mut px, mut cache) = (vec![0u8; (w * h * 4) as usize], GlassCache::default());
            let mut go = |s: &mut Box<dyn Surface>, c: &Ctx| s.paint(c, &mut Canvas::new(&mut px, w, h, 1.0, (b.x.round(), b.y.round()), &mut text, &mut cache).unwrap());
            for _ in 0..200 {
                s.tick(&c, 0.02);
            }
            go(&mut s, &c);
            let mut ms = |fresh: bool, s: &mut Box<dyn Surface>, c: &mut Ctx| {
                let (mut play, mut draw) = (0.0, 0.0);
                for n in 0..60 {
                    if fresh {
                        c.back = back(n);
                    }
                    let t = Instant::now();
                    s.play(c, 0.03);
                    play += t.elapsed().as_secs_f64();
                    let t = Instant::now();
                    go(s, c);
                    draw += t.elapsed().as_secs_f64();
                }
                (play / 0.06, draw / 0.06)
            };
            let (a, b) = (ms(false, &mut s, &mut c), ms(true, &mut s, &mut c));
            println!("sure {name} {w}x{h}: oyun {:.3} ms, cizim {:.2} ms, cam da degisince {:.2} ms, aralik {:?}", a.0, a.1, b.1, s.plays(&c));
        }
    }
}
