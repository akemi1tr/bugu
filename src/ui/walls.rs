//! Arka planlar: Buğu'nun sahneleri, kendi resmin ya da hareketli video.

use super::field::{hint, Field, Ink, Typed};
use super::{center, corner, mark, panel_glass, squeeze, Button, Key, Spot, Surface, PAD};
use crate::gallery::{Query, COLORS, TOPICS};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::scene::Scene;
use crate::state::{Action, Ctx};
use crate::text::Weight;

const W: f32 = 372.0;
const IN: f32 = 14.0;
const HEAD: f32 = 42.0;
const GAP: f32 = 10.0;
/// Kucuk resmin boyu
pub const SHOT: (f32, f32) = (167.0, 94.0);
const CARD: f32 = SHOT.1 + 24.0;
const LINE: f32 = 44.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Scene(usize),
    Picture,
    Video,
    Old,
    Stop,
    /// Sahneler / Galeri
    Tab(bool),
    Search,
    Topic(usize),
    Shot(usize),
    Page(bool),
    Color(usize),
    /// Gorunen resmin kalbi
    Like(usize),
    /// Yalnizca favoriler
    Liked,
    One,
}

/// Galeride bir sayfada gorunen resim
pub const VIEW: usize = 8;
const DARK: Rgba = Rgba(20, 16, 30, 1.0);

pub struct Walls {
    mouse: Option<(f32, f32)>,
    online: bool,
    text: Field,
}

impl Walls {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, online: false, text: Field::new(60) }
    }
    fn tall(&self, ctx: &Ctx) -> f32 {
        let h = if self.online { HEAD + 118.0 + 4.0 * (SHOT.1 + GAP) + 58.0 } else { Self::height(ctx) };
        h + if ctx.state.screens > 1 { 34.0 } else { 0.0 }
    }
    fn height(ctx: &Ctx) -> f32 {
        HEAD + 4.0 * (CARD + 6.0) + if Self::buttons(ctx).len() > 2 { 2.0 } else { 1.0 } * (LINE + GAP) + 4.0
    }
    fn panel(&self, ctx: &Ctx) -> Rect {
        Rect::new(PAD, 6.0, W, self.tall(ctx))
    }
    fn card(n: usize) -> Rect {
        let r = Rect::new(PAD, 6.0, W, 0.0);
        Rect::new(r.x + IN + (n % 2) as f32 * (SHOT.0 + GAP), r.y + HEAD + (n / 2) as f32 * (CARD + 6.0), SHOT.0, CARD)
    }
    fn button(n: usize) -> Rect {
        let r = Rect::new(PAD, 6.0, W, 0.0);
        let w = (W - 2.0 * IN - GAP) / 2.0;
        let y = r.y + HEAD + 4.0 * (CARD + 6.0) + 4.0;
        Rect::new(r.x + IN + (n % 2) as f32 * (w + GAP), y + (n / 2) as f32 * (LINE + GAP), w, LINE)
    }
    /// Alt siradaki dugmeler; ise yaramayan gorunmez.
    fn buttons(ctx: &Ctx) -> Vec<(Hit, Icon, &'static str)> {
        let mut v = vec![(Hit::Picture, Icon::Files, "Kendi resmim"), (Hit::Video, Icon::Play, "Video seç")];
        if ctx.state.old_wall {
            v.push((Hit::Old, Icon::Undo, "Eskisine dön"));
        }
        if !ctx.cfg.video.is_empty() {
            v.push((Hit::Stop, Icon::Close, "Videoyu kapat"));
        }
        v
    }
    fn tab(on: bool) -> Rect {
        Rect::new(PAD + W - IN - 172.0 + if on { 86.0 } else { 0.0 }, 6.0 + 8.0, 86.0, 27.0)
    }
    fn search() -> Rect {
        Rect::new(PAD + IN, 6.0 + HEAD, W - 2.0 * IN - 46.0, 38.0)
    }
    fn liked() -> Rect {
        Rect::new(PAD + W - IN - 38.0, 6.0 + HEAD, 38.0, 38.0)
    }
    fn color(n: usize) -> Rect {
        let mid = PAD + W / 2.0 + (n as f32 - 3.5) * 27.0;
        Rect::new(mid - 11.0, Self::page(false).y + 6.0, 22.0, 22.0)
    }
    fn heart(n: usize) -> Rect {
        let q = Self::shot(n);
        Rect::new(q.x + q.w - 31.0, q.y + 5.0, 26.0, 26.0)
    }
    /// Birden cok ekran varsa: arka plan hepsine mi, yalnizca bu ekrana mi?
    fn one(&self, ctx: &Ctx) -> Option<Rect> {
        (ctx.state.screens > 1).then(|| Rect::new(PAD + IN, 6.0 + self.tall(ctx) - 34.0, W - 2.0 * IN, 26.0))
    }
    fn topic(n: usize) -> Rect {
        let w = (W - 2.0 * IN - 18.0) / 4.0;
        Rect::new(PAD + IN + (n % 4) as f32 * (w + 6.0), 6.0 + HEAD + 46.0 + (n / 4) as f32 * 34.0, w, 28.0)
    }
    fn shot(n: usize) -> Rect {
        Rect::new(PAD + IN + (n % 2) as f32 * (SHOT.0 + GAP), 6.0 + HEAD + 118.0 + (n / 2) as f32 * (SHOT.1 + GAP), SHOT.0, SHOT.1)
    }
    fn page(next: bool) -> Rect {
        Rect::new(if next { PAD + W - IN - 60.0 } else { PAD + IN }, 6.0 + HEAD + 118.0 + 4.0 * (SHOT.1 + GAP) + 4.0, 60.0, 34.0)
    }

    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        if let Some(on) = [false, true].into_iter().find(|on| Self::tab(*on).has(p)) {
            return Some(Hit::Tab(on));
        }
        if self.one(ctx).is_some_and(|q| q.has(p)) {
            return Some(Hit::One);
        }
        if self.online {
            let o = &ctx.state.online;
            if Self::liked().has(p) {
                return Some(Hit::Liked);
            }
            if let Some(n) = (0..COLORS.len()).find(|n| Self::color(*n).inset(-2.0).has(p)) {
                return Some(Hit::Color(n));
            }
            if let Some(n) = (0..o.shots.len()).find(|n| Self::heart(*n).has(p)) {
                return Some(Hit::Like(n));
            }
            if Self::search().has(p) {
                return Some(Hit::Search);
            }
            if let Some(n) = (0..TOPICS.len()).find(|n| Self::topic(*n).has(p)) {
                return Some(Hit::Topic(n));
            }
            if let Some(n) = (0..o.shots.len()).find(|n| Self::shot(*n).has(p)) {
                return Some(Hit::Shot(n));
            }
            let ok = |next: bool| !o.busy && if next { o.more } else { o.view > 0 };
            return [false, true].into_iter().find(|n| ok(*n) && Self::page(*n).has(p)).map(Hit::Page);
        }
        if let Some(n) = (0..Scene::ALL.len()).find(|n| Self::card(*n).has(p)) {
            return Some(Hit::Scene(n));
        }
        Self::buttons(ctx).into_iter().enumerate().find(|(n, _)| Self::button(*n).has(p)).map(|b| b.1 .0)
    }
}

impl Surface for Walls {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, self.tall(ctx) + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, self.tall(ctx) + 30.0)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let old = self.mouse.and_then(|p| self.hit(ctx, p));
        self.mouse = p;
        old != p.and_then(|p| self.hit(ctx, p))
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        match k {
            Key::Esc => return Some(Action::Back),
            Key::Enter if self.online => {
                let q = Query { text: self.text.text().trim().into(), liked: false, ..ctx.state.online.query.clone() };
                return Some(Action::Browse(q, 0));
            }
            k if self.online => {
                if let Some(Typed::Copy(t, _)) = self.text.key(k) {
                    return Some(Action::Clip(t));
                }
            }
            _ => {}
        }
        None
    }
    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        let o = &ctx.state.online;
        let ok = self.online && !o.busy && if steps < 0 { o.more } else { o.view > 0 };
        ok.then(|| Action::Browse(o.query.clone(), if steps < 0 { o.view + 1 } else { o.view - 1 }))
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn spots(&self, ctx: &Ctx) -> Vec<Spot> {
        if self.online {
            // Harfler arama kutusuna gider; yalnizca resimler ve basliklar gezilir.
            return (0..TOPICS.len()).map(Self::topic).chain((0..ctx.state.online.shots.len()).map(Self::shot)).map(Spot::button).collect();
        }
        (0..Scene::ALL.len()).map(Self::card).chain((0..Self::buttons(ctx).len()).map(Self::button)).map(Spot::button).collect()
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        let at = self.panel(ctx);
        if super::backs(ctx, at, at.y + 22.0, p, b) {
            return Some(Action::Back);
        }
        if b != Button::Left {
            return None;
        }
        Some(match self.hit(ctx, p)? {
            Hit::Tab(on) => {
                self.online = on;
                let o = &ctx.state.online;
                return (on && o.shots.is_empty() && !o.busy).then(|| Action::Browse(Query::default(), 0));
            }
            Hit::Search => return None,
            Hit::Topic(n) => {
                self.text = Field::new(60);
                // Secili renk kalir: "kirmizi arabalar" gibi daraltilabilsin.
                Action::Browse(Query { text: TOPICS[n].1.into(), liked: false, ..ctx.state.online.query.clone() }, 0)
            }
            Hit::Color(n) => {
                let q = &ctx.state.online.query;
                let new = Some(COLORS[n]).filter(|c| q.color != Some(*c));
                Action::Browse(Query { color: new, liked: false, ..q.clone() }, 0)
            }
            Hit::Liked => {
                let on = !ctx.state.online.query.liked;
                self.text = Field::new(60);
                Action::Browse(Query { liked: on, ..Default::default() }, 0)
            }
            Hit::Like(n) => Action::Like(n),
            Hit::One => Action::WallOne(!ctx.state.wall_one),
            Hit::Shot(n) => Action::UseShot(n),
            Hit::Page(next) => {
                let o = &ctx.state.online;
                Action::Browse(o.query.clone(), if next { o.view + 1 } else { o.view.saturating_sub(1) })
            }
            Hit::Scene(n) => Action::SetScene(n),
            Hit::Picture => Action::PickWall(false),
            Hit::Video => Action::PickWall(true),
            Hit::Old => Action::OldWall,
            Hit::Stop => Action::StopVideo,
        })
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        let accent = ctx.cfg.accent;
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 22.0, self.mouse);
        c.label("Arka planlar", r.x + IN + 4.0 + back, r.y + 22.0, 15.0, Weight::Bold, WHITE);
        if ctx.state.wall_busy {
            c.label("Hazırlanıyor…", r.x + IN + 104.0 + back, r.y + 22.5, 12.0, Weight::SemiBold, accent);
        }
        let (a, b) = (Self::tab(false), Self::tab(true));
        c.fill(Rect::new(a.x - 3.0, a.y - 2.0, a.w + b.w + 6.0, a.h + 4.0), 11.0, WHITE.a(0.08));
        for (on, name) in [(false, "Sahneler"), (true, "Galeri")] {
            let q = Self::tab(on);
            if on == self.online {
                c.fill(q, 9.5, WHITE.a(0.18));
            }
            center(c, name, q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE.a(if on == self.online { 1.0 } else { 0.62 }));
        }
        if let Some(q) = self.one(ctx) {
            c.icon(Icon::Monitor, (q.x + 12.0, q.cy()), 14.0, accent);
            c.label(if ctx.state.wall_one { "Yalnızca bu ekrana koy" } else { "Bütün ekranlara koy" }, q.x + 27.0, q.cy(), 12.0, Weight::SemiBold, WHITE.a(if hot == Some(Hit::One) { 1.0 } else { 0.8 }));
            let l = c.text.line("değiştir", 11.5 * c.s, Weight::Medium);
            c.draw(&l, q.x + q.w - 6.0 - l.width / c.s, q.cy(), WHITE.a(0.5));
        }
        if self.online {
            return self.paint_online(ctx, c, hot);
        }
        for (n, (_, name)) in Scene::ALL.into_iter().enumerate() {
            let q = Self::card(n);
            let s = Rect { h: SHOT.1, ..q };
            let on = ctx.cfg.scene == name && ctx.cfg.video.is_empty();
            match ctx.state.walls.get(n) {
                Some(p) => c.image(p.as_ref().as_ref(), s, 12.0),
                None => c.fill(s, 12.0, WHITE.a(0.09)),
            }
            if on || hot == Some(Hit::Scene(n)) {
                c.outline(s.inset(1.0), 11.0, 2.0, if on { accent } else { WHITE.a(0.5) });
            }
            c.label_fit(name, q.x + 4.0, q.y + SHOT.1 + 12.0, 12.0, Weight::SemiBold, if on { accent } else { WHITE.a(0.86) }, q.w - 8.0);
        }
        for (n, (h, icon, name)) in Self::buttons(ctx).into_iter().enumerate() {
            let q = Self::button(n);
            c.fill(q, 14.0, WHITE.a(if hot == Some(h) { 0.16 } else { 0.09 }));
            c.icon(icon, (q.x + 22.0, q.cy()), 15.0, accent);
            center(c, name, q.cx() + 10.0, q.cy(), 12.5, Weight::SemiBold, WHITE);
        }
    }
}

impl Walls {
    fn paint_online(&mut self, ctx: &Ctx, c: &mut Canvas, hot: Option<Hit>) {
        let o = &ctx.state.online;
        let accent = ctx.cfg.accent;
        let q = Self::search();
        c.fill(q, 12.0, WHITE.a(0.09));
        c.icon(Icon::Search, (q.x + 19.0, q.cy()), 15.0, WHITE.a(0.8));
        let k = Ink { size: 13.5, weight: Weight::Medium, col: WHITE, accent, focus: true };
        if self.text.is_empty() {
            hint(c, &k, "Ara, örnek: knight, bmw, japan", q.x + 36.0, q.cy(), q.w - 48.0);
        } else {
            self.text.paint(c, &k, q.x + 36.0, q.cy(), q.w - 50.0);
        }
        for (n, (name, what)) in TOPICS.into_iter().enumerate() {
            let q = Self::topic(n);
            let on = o.query.text == what && self.text.is_empty() && !o.query.liked;
            c.fill(q, 10.0, if on { accent } else { WHITE.a(if hot == Some(Hit::Topic(n)) { 0.17 } else { 0.08 }) });
            center(c, name, q.cx(), q.cy(), 12.0, Weight::SemiBold, if on { DARK } else { WHITE });
        }
        for n in 0..VIEW {
            let q = Self::shot(n);
            match o.shots.get(n).filter(|_| !o.busy) {
                Some((s, p)) => {
                    c.image(p.as_ref().as_ref(), q, 12.0);
                    let liked = ctx.state.liked.iter().any(|l| l.id == s.id);
                    let near = matches!(hot, Some(Hit::Shot(k) | Hit::Like(k)) if k == n);
                    if liked || near {
                        let k = Self::heart(n);
                        c.fill(k, 13.0, Rgba(0, 0, 0, if hot == Some(Hit::Like(n)) { 0.75 } else { 0.5 }));
                        c.on_dark(|c| c.icon(if liked { Icon::Heart } else { Icon::HeartOff }, (k.cx(), k.cy() + 0.5), 14.0, if liked { super::quick::RED } else { WHITE }));
                    }
                    if near {
                        c.outline(q.inset(1.0), 11.0, 2.0, accent);
                        let t = format!("{}×{}", s.size.0, s.size.1);
                        let l = c.text.line(&t, 11.0 * c.s, Weight::Bold);
                        let b = Rect::new(q.x + 7.0, q.y + q.h - 25.0, l.width / c.s + 14.0, 18.0);
                        c.fill(b, 6.0, Rgba(0, 0, 0, 0.62));
                        c.on_dark(|c| c.draw(&l, b.x + 7.0, b.cy(), WHITE));
                    }
                }
                None if o.busy => c.fill(q, 12.0, WHITE.a(0.07)),
                None => {}
            }
        }
        if !o.busy && o.shots.is_empty() {
            let q = Self::shot(2);
            let t = match (o.fail, o.query.liked) {
                (true, _) => "Galeriye ulaşılamadı, internete bak",
                (_, true) => "Henüz favorin yok, resimdeki kalbe bas",
                _ => "Bir şey bulamadım, İngilizce dene",
            };
            center(c, t, PAD + W / 2.0, q.cy(), 13.0, Weight::SemiBold, WHITE.a(0.7));
        }
        for (next, i, ok) in [(false, Icon::CaretLeft, o.view > 0), (true, Icon::CaretRight, o.more)] {
            let q = Self::page(next);
            c.fill(q, 12.0, WHITE.a(if hot == Some(Hit::Page(next)) { 0.17 } else { 0.08 }));
            c.icon(i, (q.cx(), q.cy()), 13.0, WHITE.a(if ok { 0.95 } else { 0.25 }));
        }
        for (n, v) in COLORS.into_iter().enumerate() {
            let q = Self::color(n);
            let on = o.query.color == Some(v);
            if on || hot == Some(Hit::Color(n)) {
                c.outline(q.inset(-2.5), 13.5, 2.0, WHITE.a(if on { 1.0 } else { 0.45 }));
            }
            c.fill(q, 11.0, Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 1.0));
            c.outline(q.inset(0.5), 10.5, 1.0, WHITE.a(0.25));
        }
        let q = Self::liked();
        c.fill(q, 12.0, if o.query.liked { accent } else { WHITE.a(if hot == Some(Hit::Liked) { 0.17 } else { 0.09 }) });
        c.icon(Icon::Heart, (q.cx(), q.cy() + 0.5), 16.0, if o.query.liked { DARK } else { WHITE.a(0.9) });
        let q = Self::page(false);
        center(c, if o.busy { "Yükleniyor…" } else { "Resimler: wallhaven.cc" }, PAD + W / 2.0, q.y + q.h + 9.0, 11.0, Weight::Medium, WHITE.a(0.5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dugmeler_duruma_gore() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let mut w = Walls::new(&c);
        let at = |q: Rect| (q.cx(), q.cy());
        assert_eq!(w.click(&c, at(Walls::card(3)), Button::Left), Some(Action::SetScene(3)));
        assert_eq!(w.click(&c, at(Walls::button(1)), Button::Left), Some(Action::PickWall(true)));
        assert_eq!(w.click(&c, at(Walls::button(2)), Button::Left), None);
        // Galeri ilk acilista kendisi arar; sayfa yoksa oklar calismaz.
        assert_eq!(w.click(&c, at(Walls::tab(true)), Button::Left), Some(Action::Browse(Query::default(), 0)));
        assert_eq!(w.click(&c, at(Walls::color(4)), Button::Left), Some(Action::Browse(Query { color: Some(0x0066cc), ..Default::default() }, 0)));
        assert_eq!(w.click(&c, at(Walls::liked()), Button::Left), Some(Action::Browse(Query { liked: true, ..Default::default() }, 0)));
        assert_eq!(w.click(&c, at(Walls::page(true)), Button::Left), None);
        "bmw".chars().for_each(|k| drop(w.key(&c, Key::Char(k))));
        assert_eq!(w.key(&c, Key::Enter), Some(Action::Browse(Query { text: "bmw".into(), ..Default::default() }, 0)));
        assert!(Walls::page(true).y + 34.0 <= w.panel(&c).y + w.panel(&c).h);
        w.click(&c, at(Walls::tab(false)), Button::Left);
        c.cfg.video = "C:\\a.mp4".into();
        assert_eq!(w.click(&c, at(Walls::button(2)), Button::Left), Some(Action::StopVideo));
        c.state.old_wall = true;
        assert_eq!(w.click(&c, at(Walls::button(2)), Button::Left), Some(Action::OldWall));
        let q = Walls::button(3);
        assert!(q.y + q.h < w.panel(&c).y + w.panel(&c).h);
    }
}
