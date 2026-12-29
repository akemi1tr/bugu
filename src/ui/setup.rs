//! Kurulum ve kaldirma penceresinin gorunusu. Isi `win/setup.rs` yapar.

use super::center;
use super::decor::Kind;
use super::pal::{Pal, World};
use crate::anim::Spring;
use crate::gfx::{Backdrop, Canvas, Glass, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::text::Weight;
use tiny_skia::Pixmap;

pub const W: f32 = 620.0;
pub const H: f32 = 430.0;
/// Golge icin cevrede kalan bosluk
pub const PAD: f32 = 26.0;
const BLUE: Rgba = Rgba(64, 156, 255, 1.0);
const RED: Rgba = Rgba(236, 72, 84, 1.0);
const INK: Rgba = Rgba(18, 20, 34, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Install,
    /// Zaten kurulu: ustune yenisi konur
    Again,
    Remove,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Stage {
    Ask,
    /// Yapilan is ve ne kadari bitti
    Work(String, f32),
    Done,
    Fail(String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Close,
    Go,
    Switch(usize),
}

pub struct Setup {
    pub mode: Mode,
    pub stage: Stage,
    /// Kurulumda: Windows ile baslat, masaustu kisayolu. Kaldirmada ilki: ayarlar da silinsin.
    pub on: [bool; 2],
    knobs: [Spring; 2],
    bar: Spring,
    fade: Spring,
    pal: Pal,
    mouse: Option<(f32, f32)>,
    icon: Pixmap,
}

impl Setup {
    pub fn new(mode: Mode, on: [bool; 2], icon: Pixmap) -> Self {
        Self {
            mode,
            stage: Stage::Ask,
            on,
            knobs: on.map(|o| Spring::new(o as u8 as f32, 0.28, 0.1)),
            bar: Spring::new(0.0, 0.5, 0.0),
            fade: Spring::new(1.0, 0.3, 0.0),
            pal: Pal::new(),
            mouse: None,
            icon,
        }
    }

    fn body() -> Rect {
        Rect::new(PAD, PAD, W, H)
    }
    fn card() -> Rect {
        let r = Self::body();
        Rect::new(r.x + 28.0, r.y + 194.0, r.w - 56.0, 208.0)
    }
    fn row(n: usize) -> Rect {
        let q = Self::card();
        Rect::new(q.x + 12.0, q.y + 12.0 + n as f32 * 44.0, q.w - 24.0, 42.0)
    }
    fn go() -> Rect {
        let q = Self::card();
        Rect::new(q.x + 16.0, q.y + 112.0, q.w - 32.0, 48.0)
    }
    fn close() -> Rect {
        let r = Self::body();
        Rect::new(r.x + r.w - 44.0, r.y + 14.0, 30.0, 30.0)
    }
    fn rows(&self) -> usize {
        match (&self.stage, self.mode) {
            (Stage::Ask, Mode::Remove) => 1,
            (Stage::Ask, _) => 2,
            _ => 0,
        }
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Work(..))
    }
    pub fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        if self.busy() {
            return None;
        }
        if Self::close().has(p) {
            return Some(Hit::Close);
        }
        if Self::go().has(p) {
            return Some(Hit::Go);
        }
        (0..self.rows()).find(|n| Self::row(*n).has(p)).map(Hit::Switch)
    }
    pub fn switch(&mut self, n: usize) {
        self.on[n] = !self.on[n];
        self.knobs[n].to(self.on[n] as u8 as f32);
    }
    pub fn go_to(&mut self, s: Stage) {
        if std::mem::discriminant(&s) != std::mem::discriminant(&self.stage) {
            self.fade.jump(0.0);
            self.fade.to(1.0);
        }
        if let Stage::Work(_, f) = &s {
            self.bar.to(*f);
        }
        self.stage = s;
    }
    pub fn hover(&mut self, p: Option<(f32, f32)>) {
        self.mouse = p;
    }
    fn world(&self) -> World<'static> {
        let q = Self::card();
        World { w: q.w, radius: 22.0, mouse: self.mouse.map(|p| (p.0 - q.x, p.1 - q.y)), tops: &[], kind: Some(Kind::Snow) }
    }
    /// Penguene tiklandiysa sevinir.
    pub fn pet(&mut self, p: (f32, f32)) -> bool {
        let (q, w) = (Self::card(), self.world());
        self.pal.click(&w, (p.0 - q.x, p.1 - q.y))
    }
    pub fn tick(&mut self, dt: f32) {
        let w = self.world();
        self.pal.play(&w, dt);
        self.knobs.iter_mut().for_each(|k| drop_bool(k.step(dt)));
        drop_bool(self.bar.step(dt));
        drop_bool(self.fade.step(dt));
    }

    fn texts(&self) -> (&'static str, &'static str) {
        match self.mode {
            Mode::Remove => ("Buğu'yu kaldır", "Windows'un kendi görünümü geri gelir."),
            _ => ("Buğu", "Windows 11 için sıvı camlı masaüstü"),
        }
    }

    pub fn paint(&mut self, c: &mut Canvas, back: &Backdrop, scene: &Pixmap) {
        let (r, q) = (Self::body(), Self::card());
        let g = Glass { tint: Rgba(28, 28, 30, 0.45), dye: BLUE, clear: 0.72, blur: 0.35, bezel: 16.0, shine: 0.8, shadow: 0.0, adapt: false, ..Default::default() };
        // Ilk cam yalnizca pencerenin golgesi icindir; uzerini resim kaplar.
        c.glass(r, 28.0, back, &Glass { shadow: 1.6, ..g });
        c.image(scene.as_ref(), r, 28.0);
        c.outline(r.inset(0.5), 27.5, 1.0, WHITE.a(0.26));
        c.image(self.icon.as_ref(), Rect::new(r.x + 36.0, r.y + 40.0, 96.0, 96.0), 0.0);
        let (title, sub) = self.texts();
        let x = r.x + 156.0;
        c.label(title, x, r.y + 68.0, if self.mode == Mode::Remove { 32.0 } else { 44.0 }, Weight::Bold, WHITE);
        c.label(sub, x, r.y + 104.0, 15.5, Weight::SemiBold, WHITE.a(0.92));
        c.label(concat!("Sürüm ", env!("CARGO_PKG_VERSION")), x, r.y + 127.0, 12.5, Weight::Medium, WHITE.a(0.66));

        c.glass(q, 22.0, back, &g);
        let w = self.world();
        self.pal.paint_snow(c, q, &w);
        let a = self.fade.x.clamp(0.0, 1.0);
        c.with_alpha(a, |c| match &self.stage {
            Stage::Ask => self.ask(c),
            Stage::Work(t, _) => self.work(c, t),
            Stage::Done => {
                let (big, small, go) = match self.mode {
                    Mode::Remove => ("Kaldırıldı", "Görev çubuğun geri geldi. Yine beklerim.", "Kapat"),
                    _ => ("Buğu hazır", "Dock'ta boş yere sağ tık: ayarlar, temalar ve kapatma", "Buğu'yu aç"),
                };
                self.say(c, Icon::Check, Rgba(62, 200, 110, 1.0), big, small);
                self.button(c, go, BLUE);
            }
            Stage::Fail(why) => {
                self.say(c, Icon::Close, RED, "Olmadı", why);
                self.button(c, "Yeniden dene", BLUE);
            }
        });
        self.pal.paint(c, (q.x, q.y), &w);
        if !self.busy() {
            let k = Self::close();
            let hot = self.mouse.is_some_and(|p| k.has(p));
            c.fill(k, 15.0, Rgba(0, 0, 0, if hot { 0.46 } else { 0.24 }));
            c.icon(Icon::Close, (k.cx(), k.cy()), 12.5, WHITE);
        }
    }

    fn ask(&self, c: &mut Canvas) {
        let rows: &[(&str, &str)] = match self.mode {
            Mode::Remove => &[("Ayarlarım ve notlarım da silinsin", "Kapalıysa bilgisayarında kalır, yeniden kurunca geri gelir")],
            _ => &[("Windows ile başlat", "Bilgisayarı açınca Buğu da açılsın"), ("Masaüstüne kısayol koy", "Başlat menüsüne zaten eklenir")],
        };
        for (n, (name, note)) in rows.iter().enumerate() {
            let q = Self::row(n);
            if self.mouse.is_some_and(|p| q.has(p)) {
                c.fill(q, 13.0, WHITE.a(0.07));
            }
            c.label(name, q.x + 12.0, q.cy() - 8.0, 14.5, Weight::Bold, WHITE);
            c.label(note, q.x + 12.0, q.cy() + 10.0, 12.0, Weight::Medium, WHITE.a(0.72));
            let k = self.knobs[n].x.clamp(0.0, 1.0);
            let t = Rect::new(q.x + q.w - 56.0, q.cy() - 12.5, 44.0, 25.0);
            let full = if self.mode == Mode::Remove { RED } else { BLUE };
            c.fill(t, 12.5, crate::theme::mix(WHITE.a(0.20), full, k));
            c.fill(Rect::new(t.x + 2.5 + k * 19.0, t.y + 2.5, 20.0, 20.0), 10.0, WHITE);
        }
        let (go, col, note) = match self.mode {
            Mode::Install => ("Kur", BLUE, "Yönetici izni istemez, yalnızca senin hesabına kurulur"),
            Mode::Again => ("Güncelle", BLUE, "Zaten kurulu: açıksa kapanır, ayarların durur"),
            Mode::Remove => ("Kaldır", RED, "Açıksa önce kapatılır"),
        };
        self.button(c, go, col);
        let q = Self::card();
        center(c, note, q.cx(), q.y + 183.0, 12.0, Weight::Medium, WHITE.a(0.66));
    }

    fn button(&self, c: &mut Canvas, text: &str, col: Rgba) {
        let q = Self::go();
        let hot = self.mouse.is_some_and(|p| q.has(p));
        let up = |k: f32| crate::theme::mix(col, WHITE, k);
        c.fill_gradient(q, 16.0, up(if hot { 0.30 } else { 0.18 }), up(if hot { 0.10 } else { 0.0 }));
        c.outline(q.inset(0.5), 15.5, 1.0, WHITE.a(0.30));
        center(c, text, q.cx(), q.cy(), 17.0, Weight::Bold, WHITE);
    }

    fn say(&self, c: &mut Canvas, i: Icon, col: Rgba, big: &str, small: &str) {
        let q = Self::card();
        let at = (q.x + 48.0, q.y + 58.0);
        c.fill(Rect::new(at.0 - 22.0, at.1 - 22.0, 44.0, 44.0), 22.0, col);
        c.icon(i, at, 20.0, WHITE);
        c.label(big, q.x + 86.0, q.y + 47.0, 21.0, Weight::Bold, WHITE);
        c.label_fit(small, q.x + 86.0, q.y + 72.0, 13.0, Weight::Medium, WHITE.a(0.80), q.w - 104.0);
    }

    fn work(&self, c: &mut Canvas, t: &str) {
        let q = Self::card();
        let f = self.bar.x.clamp(0.0, 1.0);
        center(c, if self.mode == Mode::Remove { "Kaldırılıyor" } else { "Kuruluyor" }, q.cx(), q.y + 62.0, 21.0, Weight::Bold, WHITE);
        let b = Rect::new(q.x + 40.0, q.y + 100.0, q.w - 80.0, 10.0);
        c.fill(b, 5.0, INK.a(0.45));
        c.fill_gradient(Rect::new(b.x, b.y, (b.w * f).max(10.0), b.h), 5.0, crate::theme::mix(BLUE, WHITE, 0.35), BLUE);
        center(c, t, q.cx(), q.y + 138.0, 13.0, Weight::Medium, WHITE.a(0.80));
    }
}

fn drop_bool(_: bool) {}

/// Programin simgesi: karin ustunde penguen. `size` piksel; kucuk boylarda yalnizca penguen buyur.
pub fn logo(size: u32, text: &mut crate::text::Text) -> Pixmap {
    let mut m = Pixmap::new(size, size).unwrap();
    let s = size as f32 / 64.0;
    let mut cache = Default::default();
    let mut c = Canvas::new(m.data_mut(), size, size, s, (0.0, 0.0), text, &mut cache).unwrap();
    let r = Rect::new(2.0, 2.0, 60.0, 60.0);
    c.fill_gradient(r, 15.0, Rgba(74, 92, 214, 1.0), Rgba(56, 206, 186, 1.0));
    c.glow_in(r, 15.0, (46.0, 12.0), 34.0, Rgba(170, 255, 230, 0.55));
    drop(c);
    // Kar ve penguen govdenin kosesinden tasmasin: ayri cizilip govdeyle kesilir.
    let mut lay = |s: f32, f: &mut dyn FnMut(&mut Canvas)| {
        let mut top = Pixmap::new(size, size).unwrap();
        let mut cache = Default::default();
        f(&mut Canvas::new(top.data_mut(), size, size, s, (0.0, 0.0), text, &mut cache).unwrap());
        for (o, t) in m.data_mut().chunks_exact_mut(4).zip(top.data().chunks_exact(4)) {
            let (a, k) = (o[3] as u32, 255 - t[3] as u32);
            (0..3).for_each(|i| o[i] = (t[i] as u32 * a / 255 + o[i] as u32 * k / 255).min(255) as u8);
        }
    };
    let hill: Vec<(f32, f32)> = (0..=32).map(|i| (i as f32 * 2.0, 50.0 - 4.0 * (i as f32 / 32.0 * std::f32::consts::PI).sin())).chain([(64.0, 64.0), (0.0, 64.0)]).collect();
    lay(s, &mut |c| c.area(&hill, WHITE, Rgba(190, 218, 246, 1.0)));
    let k = if size <= 32 { 2.15 } else { 1.75 };
    let w = World { w: 400.0, radius: 0.0, mouse: None, tops: &[], kind: Some(Kind::Snow) };
    lay(s * k, &mut |c| Pal::new().paint(c, (32.0 / k, 49.5 / k), &w));
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(m: &Pixmap, name: &str) {
        let mut v = [m.width().to_le_bytes(), m.height().to_le_bytes()].concat();
        v.extend_from_slice(m.data());
        std::fs::write(format!("{}/{name}.ham", std::env::var("BUGU_RESIM").unwrap()), v).unwrap();
    }

    #[test]
    fn dugmeler_asamaya_gore_calisir() {
        let mut s = Setup::new(Mode::Install, [true, false], Pixmap::new(8, 8).unwrap());
        let mid = |r: Rect| (r.cx(), r.cy());
        assert_eq!((s.hit(mid(Setup::go())), s.hit(mid(Setup::row(1))), s.hit(mid(Setup::close()))), (Some(Hit::Go), Some(Hit::Switch(1)), Some(Hit::Close)));
        s.switch(1);
        assert_eq!(s.on, [true, true]);
        s.go_to(Stage::Work("x".into(), 0.5));
        assert_eq!((s.hit(mid(Setup::go())), s.hit(mid(Setup::close()))), (None, None), "is surerken kapatilamaz");
        s.go_to(Stage::Done);
        assert_eq!((s.hit(mid(Setup::go())), s.hit(mid(Setup::row(0)))), (Some(Hit::Go), None));
        let s = Setup::new(Mode::Remove, [false; 2], Pixmap::new(8, 8).unwrap());
        assert_eq!(s.hit(mid(Setup::row(1))), None, "kaldirmada tek secenek vardir");
    }

    /// `BUGU_RESIM=klasor`: simgenin boylari ve pencerenin halleri (BGRA)
    #[test]
    #[ignore]
    fn kurulum_resmi() {
        let mut text = crate::text::Text::new(&[], |_| None);
        for n in [16, 20, 24, 32, 40, 48, 64, 128, 256] {
            raw(&logo(n, &mut text), &format!("simge-{n}"));
        }
        let s = 1.5;
        let (w, h) = ((W * s) as u32, (H * s) as u32);
        let tone = crate::scene::Tone { dark: INK, accent: BLUE };
        let scene = Pixmap::from_vec(crate::scene::Scene::Aurora.render(w, h, &tone), tiny_skia::IntSize::from_wh(w, h).unwrap()).unwrap();
        let back = Backdrop::part(scene.clone(), 1, (PAD * s, PAD * s), None);
        let stages = [(Mode::Install, Stage::Ask), (Mode::Install, Stage::Work("Dosyalar kopyalanıyor".into(), 0.6)), (Mode::Install, Stage::Done), (Mode::Remove, Stage::Ask)];
        for (n, (mode, stage)) in stages.into_iter().enumerate() {
            let mut p = Setup::new(mode, [mode == Mode::Install, false], logo(256, &mut text));
            p.go_to(stage);
            (0..900).for_each(|_| p.tick(0.03));
            let (bw, bh) = (((W + 2.0 * PAD) * s) as u32, ((H + 2.0 * PAD) * s) as u32);
            let mut m = Pixmap::new(bw, bh).unwrap();
            p.paint(&mut Canvas::new(m.data_mut(), bw, bh, s, (0.0, 0.0), &mut text, &mut Default::default()).unwrap(), &back, &scene);
            raw(&m, &format!("kurulum-{n}"));
        }
    }
}
