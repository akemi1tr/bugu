//! Yapay zeka penceresi: soru, ekrandan kesilen parca ve cevaplar. Anahtar da buradan girilir.

use super::field::{hint, Field, Ink, Typed};
use super::{center, corner, mark, panel_glass, squeeze, Button, Key, Surface, PAD};
use crate::ask::{service, ALL};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::{Line, Weight};

const W: f32 = 440.0;
const IN: f32 = 14.0;
const HEAD: f32 = 46.0;
const INPUT: f32 = 46.0;
const SHOT: f32 = 74.0;
/// Konusmanin gorunen boyu
const TALK: f32 = 360.0;
const LINE: f32 = 19.0;
const SIZE: f32 = 13.5;
const DARK: Rgba = Rgba(20, 16, 30, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Shot,
    Clear,
    Gear,
    Service(usize),
    Site,
    Forget,
    NoShot,
    Send,
    Input,
    Copy(usize),
}

struct Block {
    me: bool,
    lines: Vec<Line>,
    h: f32,
}

pub struct Ask {
    text: Field,
    key: Field,
    /// Servis ve anahtar sayfasi
    setup: bool,
    /// Kullanici disliye kendisi bastiysa anahtar olsa da sayfa acik kalir.
    asked: bool,
    mouse: Option<(f32, f32)>,
    picking: bool,
    blocks: Vec<Block>,
    /// Alttan ne kadar yukari kaydirildi
    up: f32,
    /// Son cizimde cevaplarin yeri; kopyalama dugmesi buna bakar.
    seen: Vec<(usize, Rect)>,
    /// Az once kopyalanan cevap; dugmesi tike doner.
    copied: Option<usize>,
}

impl Ask {
    pub fn new(ctx: &Ctx) -> Self {
        let mut a = Self {
            text: Field::new(2000),
            key: Field::new(300),
            setup: false,
            asked: false,
            mouse: None,
            picking: false,
            blocks: Vec::new(),
            up: 0.0,
            seen: Vec::new(),
            copied: None,
        };
        a.setup = Self::needs_key(ctx);
        a
    }
    /// Kendi bilgisayarindaki servis anahtar istemez.
    fn needs_key(ctx: &Ctx) -> bool {
        !ctx.state.talk.has_key && ctx.cfg.ai != "kendi"
    }
    fn height(&self, ctx: &Ctx) -> f32 {
        if self.setup {
            return HEAD + 34.0 * 2.0 + 8.0 + 116.0 + INPUT + IN;
        }
        HEAD + TALK + if ctx.state.talk.shot.is_some() { SHOT } else { 0.0 } + INPUT + IN
    }
    fn panel(&self, ctx: &Ctx) -> Rect {
        Rect::new(PAD, 6.0, W, self.height(ctx))
    }
    fn button(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + r.w - 42.0 - n as f32 * 34.0, r.y + 9.0, 30.0, 28.0)
    }
    fn chip(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN - 16.0) / 3.0;
        Rect::new(r.x + IN + (n % 3) as f32 * (w + 8.0), r.y + HEAD + (n / 3) as f32 * 38.0, w, 32.0)
    }
    fn input(r: Rect) -> Rect {
        Rect::new(r.x + IN, r.y + r.h - INPUT - IN + 6.0, r.w - 2.0 * IN, INPUT - 4.0)
    }
    fn send(r: Rect) -> Rect {
        let q = Self::input(r);
        Rect::new(q.x + q.w - 38.0, q.y + 4.0, 34.0, q.h - 8.0)
    }
    fn site(r: Rect) -> Rect {
        Rect::new(r.x + IN, r.y + HEAD + 128.0, 168.0, 34.0)
    }
    fn forget(r: Rect) -> Rect {
        Rect::new(r.x + IN + 176.0, r.y + HEAD + 128.0, 130.0, 34.0)
    }
    fn shot_at(r: Rect) -> Rect {
        Rect::new(r.x + IN, r.y + r.h - INPUT - IN - SHOT + 6.0, r.w - 2.0 * IN, SHOT - 8.0)
    }
    fn view(r: Rect, shot: bool) -> Rect {
        let h = r.h - HEAD - INPUT - IN - if shot { SHOT } else { 0.0 };
        Rect::new(r.x + IN, r.y + HEAD, r.w - 2.0 * IN, h)
    }

    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel(ctx);
        let t = &ctx.state.talk;
        if Self::button(r, 0).has(p) {
            return Some(Hit::Gear);
        }
        if Self::send(r).has(p) {
            return Some(Hit::Send);
        }
        if Self::input(r).has(p) {
            return Some(Hit::Input);
        }
        if self.setup {
            if let Some(n) = (0..ALL.len()).find(|n| Self::chip(r, *n).has(p)) {
                return Some(Hit::Service(n));
            }
            if Self::site(r).has(p) {
                return Some(Hit::Site);
            }
            return (t.has_key && Self::forget(r).has(p)).then_some(Hit::Forget);
        }
        if Self::button(r, 1).has(p) {
            return Some(Hit::Shot);
        }
        if !t.turns.is_empty() && Self::button(r, 2).has(p) {
            return Some(Hit::Clear);
        }
        if t.shot.is_some() {
            let q = Self::shot_at(r);
            if Rect::new(q.x + q.w - 34.0, q.y, 34.0, q.h).has(p) {
                return Some(Hit::NoShot);
            }
        }
        self.seen.iter().find(|s| s.1.has(p)).map(|s| Hit::Copy(s.0))
    }

    fn go(&mut self, ctx: &Ctx) -> Option<Action> {
        if self.setup {
            if self.key.text().trim().is_empty() {
                // Anahtari zaten var ya da gerekmiyor: konusmaya don.
                (self.setup, self.asked) = (Self::needs_key(ctx), false);
                return None;
            }
            self.asked = false;
            return Some(Action::AskKey(self.key.take().trim().to_string()));
        }
        let t = &ctx.state.talk;
        if t.busy || (self.text.text().trim().is_empty() && t.shot.is_none()) {
            return None;
        }
        self.up = 0.0;
        let q = self.text.take();
        Some(Action::AskSend(if q.trim().is_empty() { "Bu görselde ne var?".into() } else { q.trim().into() }))
    }

    fn layout(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let turns = &ctx.state.talk.turns;
        if self.blocks.len() > turns.len() {
            self.blocks.clear();
            self.copied = None;
        }
        for t in &turns[self.blocks.len()..] {
            let max = (W - 2.0 * IN - if t.me { 90.0 } else { 34.0 }) * c.s;
            let mut lines = Vec::new();
            for l in t.text.lines() {
                for (a, b) in c.text.breaks(l, SIZE * c.s, Weight::Medium, max) {
                    lines.push(c.own(|c| c.text.line(l[a..b].trim_end(), SIZE * c.s, Weight::Medium)));
                }
            }
            let h = lines.len() as f32 * LINE + 18.0;
            self.blocks.push(Block { me: t.me, lines, h });
        }
    }
}

impl Surface for Ask {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, self.height(ctx) + 30.0)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.setup = self.asked || Self::needs_key(ctx);
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, self.height(ctx) + 30.0)
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        let old = self.mouse.and_then(|p| self.hit(ctx, p));
        self.mouse = p;
        old != p.and_then(|p| self.hit(ctx, p))
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        self.up = (self.up + steps as f32 * 48.0).max(0.0);
        None
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.picking = !self.setup && !self.text.is_empty() && self.hit(ctx, p) == Some(Hit::Input);
        if self.picking {
            self.text.point(p, false);
        }
        None
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        if self.picking {
            self.text.point(p, true);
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
        let at = self.panel(ctx);
        if super::backs(ctx, at, at.y + 23.0, p, b) {
            return Some(Action::Back);
        }
        if std::mem::take(&mut self.picking) || b != Button::Left {
            return None;
        }
        Some(match self.hit(ctx, p)? {
            Hit::Gear => {
                self.asked = !self.setup;
                self.setup = self.asked || Self::needs_key(ctx);
                return None;
            }
            Hit::Service(n) => {
                self.asked = true;
                self.key.clear();
                Action::AskWith(ALL[n].key)
            }
            Hit::Site => Action::Open(service(&ctx.cfg.ai).site.into()),
            Hit::Forget => Action::AskKey(String::new()),
            Hit::Shot => Action::AskShot,
            Hit::Clear => Action::AskClear,
            Hit::NoShot => Action::AskNoShot,
            Hit::Copy(n) => {
                self.copied = Some(n);
                Action::Clip(ctx.state.talk.turns.get(n)?.text.clone())
            }
            Hit::Send => return self.go(ctx),
            Hit::Input => return None,
        })
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        match k {
            Key::Esc => return Some(Action::Back),
            Key::Enter => return self.go(ctx),
            Key::Up => self.up += 48.0,
            Key::Down => self.up = (self.up - 48.0).max(0.0),
            k => {
                let f = if self.setup { &mut self.key } else { &mut self.text };
                if let Some(Typed::Copy(t, _)) = f.key(k) {
                    // Anahtar panoya geri kopyalanmaz.
                    return (!self.setup).then_some(Action::Clip(t));
                }
            }
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        let t = &ctx.state.talk;
        let s = service(&ctx.cfg.ai);
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        let back = super::back(ctx, c, r, r.y + 23.0, self.mouse);
        c.icon(Icon::Sparkle, (r.x + IN + 12.0 + back, r.y + 23.0), 18.0, accent);
        let w = c.label("Yapay zeka", r.x + IN + 28.0 + back, r.y + 23.0, 15.0, Weight::Bold, WHITE);
        c.label(s.name, r.x + IN + 37.0 + back + w, r.y + 23.5, 12.5, Weight::SemiBold, WHITE.a(0.55));
        let button = |c: &mut Canvas, n: usize, i: Icon, h: Hit, on: bool| {
            let q = Self::button(r, n);
            if hot == Some(h) || on {
                c.fill(q, 9.0, WHITE.a(0.14));
            }
            c.icon(i, (q.cx(), q.cy()), 15.0, if on { accent } else { WHITE.a(0.85) });
        };
        button(c, 0, Icon::Gear, Hit::Gear, self.setup);
        let q = Self::input(r);
        c.fill(q, 13.0, WHITE.a(0.09));
        let k = Ink { size: 14.0, weight: Weight::Medium, col: WHITE, accent, focus: true };
        if self.setup {
            for (n, s) in ALL.iter().enumerate() {
                let q = Self::chip(r, n);
                let on = s.key == service(&ctx.cfg.ai).key;
                c.fill(q, 11.0, if on { accent } else { WHITE.a(if hot == Some(Hit::Service(n)) { 0.17 } else { 0.09 }) });
                center(c, s.name, q.cx(), q.cy(), 13.0, Weight::SemiBold, if on { DARK } else { WHITE });
            }
            let y = r.y + HEAD + 94.0;
            c.label_fit(s.note, r.x + IN + 4.0, y, 13.0, Weight::Medium, WHITE.a(0.85), r.w - 2.0 * IN - 8.0);
            let free = s.key == "kendi";
            let q = Self::site(r);
            c.fill(q, 11.0, WHITE.a(if hot == Some(Hit::Site) { 0.2 } else { 0.12 }));
            c.icon(Icon::Key, (q.x + 20.0, q.cy()), 14.0, accent);
            center(c, if free { "Ollama'yı indir" } else { "Anahtar al" }, q.cx() + 8.0, q.cy(), 12.5, Weight::SemiBold, WHITE);
            if t.has_key {
                let q = Self::forget(r);
                c.fill(q, 11.0, WHITE.a(if hot == Some(Hit::Forget) { 0.2 } else { 0.09 }));
                center(c, "Anahtarı sil", q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE.a(0.9));
            }
            let q = Self::input(r);
            let x = q.x + 14.0;
            if self.key.is_empty() {
                let h = match (t.has_key, free) {
                    (true, _) => "Anahtarın kayıtlı, değiştirmek için yapıştır",
                    (_, true) => "Anahtar gerekmez, konuşmaya dönmek için Enter",
                    _ => "Anahtarını buraya yapıştır (Ctrl+V), Enter'a bas",
                };
                hint(c, &k, h, x, q.cy(), q.w - 60.0);
            } else {
                // Anahtar ekranda okunmaz.
                let n = self.key.text().chars().count().min(34);
                c.label(&"•".repeat(n), x, q.cy(), 14.0, Weight::Bold, WHITE);
            }
        } else {
            button(c, 1, Icon::Scan, Hit::Shot, false);
            if !t.turns.is_empty() {
                button(c, 2, Icon::Trash, Hit::Clear, false);
            }
            self.layout(ctx, c);
            self.paint_talk(ctx, c, Self::view(r, t.shot.is_some()), hot);
            if let Some(p) = &t.shot {
                let q = Self::shot_at(r);
                c.fill(q, 13.0, WHITE.a(0.07));
                let k = ((q.h - 12.0) / p.height() as f32).min(170.0 / p.width() as f32);
                let (w, h) = (p.width() as f32 * k, p.height() as f32 * k);
                c.image(p.as_ref().as_ref(), Rect::new(q.x + 8.0, q.cy() - h / 2.0, w, h), 7.0);
                c.label("Ekran parçası soruyla gidecek", q.x + 20.0 + w, q.cy(), 12.5, Weight::Medium, WHITE.a(0.72));
                c.icon(Icon::Close, (q.x + q.w - 18.0, q.cy()), 12.0, WHITE.a(if hot == Some(Hit::NoShot) { 1.0 } else { 0.6 }));
            }
            let x = q.x + 14.0;
            if self.text.is_empty() {
                hint(c, &k, if t.shot.is_some() { "Bu görsel hakkında sor…" } else { "Bir şey sor…" }, x, q.cy(), q.w - 60.0);
            } else {
                self.text.paint(c, &k, x, q.cy(), q.w - 62.0);
            }
        }
        let q = Self::send(r);
        c.fill(q, 10.0, accent.a(if hot == Some(Hit::Send) { 1.0 } else { 0.88 }));
        c.icon(if self.setup { Icon::Check } else { Icon::Send }, (q.cx(), q.cy()), 15.0, DARK);
    }
}

impl Ask {
    fn paint_talk(&mut self, ctx: &Ctx, c: &mut Canvas, v: Rect, hot: Option<Hit>) {
        let t = &ctx.state.talk;
        let accent = ctx.cfg.accent;
        self.seen.clear();
        if t.turns.is_empty() {
            c.icon(Icon::Sparkle, (v.cx(), v.cy() - 34.0), 34.0, accent.a(0.9));
            center(c, "Ne sormak istersin?", v.cx(), v.cy() + 6.0, 16.0, Weight::Bold, WHITE);
            center(c, "Köşedeki çerçeveyle ekrandan bir yer seçip onu da sorabilirsin", v.cx(), v.cy() + 28.0, 12.0, Weight::Medium, WHITE.a(0.6));
            return;
        }
        let tail = if t.busy || t.fail.is_some() { 40.0 } else { 0.0 };
        let all: f32 = self.blocks.iter().map(|b| b.h + 8.0).sum::<f32>() + tail;
        self.up = self.up.min((all - v.h).max(0.0));
        // Kisa konusma ustten baslar, uzunu alta yaslanir.
        let mut y = if all <= v.h { v.y } else { v.y + v.h - all + self.up };
        for (n, b) in self.blocks.iter().enumerate() {
            let w = b.lines.iter().map(|l| l.width / c.s).fold(0.0, f32::max) + 26.0;
            let q = Rect::new(if b.me { v.x + v.w - w } else { v.x }, y, w, b.h);
            y += b.h + 8.0;
            let (top, end) = (q.y.max(v.y), (q.y + q.h).min(v.y + v.h));
            if end - top < 6.0 {
                continue;
            }
            // Kenardan tasan balon kesilir; yazinin gorunmeyen satirlari cizilmez.
            c.fill(Rect::new(q.x, top, q.w, end - top), 13.0, if b.me { accent.a(0.9) } else { WHITE.a(0.09) });
            for (i, l) in b.lines.iter().enumerate() {
                let cy = q.y + 9.0 + (i as f32 + 0.5) * LINE;
                if cy > v.y + 7.0 && cy < v.y + v.h - 7.0 {
                    c.draw(l, q.x + 13.0, cy, if b.me { DARK } else { WHITE.a(0.94) });
                }
            }
            if !b.me {
                let k = Rect::new(q.x + q.w + 2.0, top, 26.0, 26.0);
                self.seen.push((n, k));
                let on = hot == Some(Hit::Copy(n));
                if self.copied == Some(n) {
                    c.icon(Icon::Check, (k.cx(), k.cy()), 13.0, accent);
                } else {
                    c.icon(Icon::Copy, (k.cx(), k.cy()), 13.0, WHITE.a(if on { 1.0 } else { 0.42 }));
                }
            }
        }
        let cy = y + 14.0;
        if cy < v.y + v.h {
            if t.busy {
                c.label("Düşünüyor…", v.x + 6.0, cy, 13.0, Weight::SemiBold, accent);
            } else if let Some(f) = &t.fail {
                c.label_fit(f, v.x + 6.0, cy, 12.5, Weight::SemiBold, super::quick::RED, v.w - 12.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_anahtar_sonra_soru() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let mut a = Ask::new(&c);
        assert!(a.setup && a.key(&c, Key::Enter).is_none());
        " abc ".chars().for_each(|x| drop(a.key(&c, Key::Char(x))));
        assert_eq!(a.key(&c, Key::Edit(super::super::Edit::All)), None);
        assert_eq!(a.key(&c, Key::Edit(super::super::Edit::Copy)), None, "anahtar panoya cikmaz");
        assert_eq!(a.key(&c, Key::Enter), Some(Action::AskKey("abc".into())));
        c.state.talk.has_key = true;
        a.changed(&c);
        assert!(!a.setup);
        assert_eq!(a.key(&c, Key::Enter), None, "bos soru gitmez");
        "ne?".chars().for_each(|x| drop(a.key(&c, Key::Char(x))));
        assert_eq!(a.key(&c, Key::Enter), Some(Action::AskSend("ne?".into())));
        c.state.talk.busy = true;
        a.key(&c, Key::Char('x'));
        assert_eq!(a.key(&c, Key::Enter), None, "cevap gelmeden ikinci soru gitmez");
    }
}
