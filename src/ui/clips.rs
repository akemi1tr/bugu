//! Pano gecmisi: son kopyalanan yazi, resim ve dosyalar. Bir resme gelince kutu iki yana genisler, buyugu gorunur. Yaz, ara, Enter'a bas;
//! calistigin yere yapissin.
//! Liste yalnizca bellektedir; parola yoneticilerinin gizli isaretledigi yazilar hic alinmaz.

use super::flow::Flow;
use super::field::{hint, Field, Ink, Typed};
use super::launcher::fold;
use super::{mark, panel_glass, Button, Key, Surface, PAD};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::anim::Spring;
use crate::state::{Action, Clip, Ctx, Kept};
use crate::text::Weight;

const W: f32 = 860.0;
/// Soldaki listenin eni; gerisi onizlemedir.
const LEFT: f32 = 400.0;
/// Onizleme kapaliyken kutunun eni
const SLIM: f32 = LEFT + 8.0;
const HEAD: f32 = 58.0;
const ROW: f32 = 58.0;
const SHOW: usize = 8;
const FOOT: f32 = 34.0;

pub struct Clips {
    query: Field,
    /// Uyan kayitlarin `state.clips` icindeki sirasi
    found: Vec<usize>,
    sel: usize,
    top: usize,
    flow: Flow,
    /// Buyugu istenen resim
    asked: u64,
    /// Onizleme degisince yumusakca belirir.
    fade: Spring,
    seen: u64,
    /// 0 = dar, 1 = onizleme acik
    wide: Spring,
    /// Fare ya da oklarla gezildi mi? Acilista kendiliginden genislemez.
    used: bool,
}

/// Kaydin aramada bakilan yazisi
fn words(k: &Kept) -> String {
    let t = match &k.what {
        Clip::Text(t) => t.clone(),
        Clip::Files(f) => format!("dosya {}", f.join(" ")),
        Clip::Image(s) => format!("resim ekran görüntüsü fotoğraf {}x{}", s.size.0, s.size.1),
    };
    format!("{t} {}", k.app)
}

fn id(k: &Kept) -> u64 {
    match &k.what {
        Clip::Image(s) => s.mark,
        Clip::Text(t) => mark(t),
        Clip::Files(f) => mark(f),
    }
}

/// Ne kadar once kopyalandi?
fn ago(t: std::time::Instant, now: std::time::Instant) -> String {
    match now.saturating_duration_since(t).as_secs() {
        0..60 => "az önce".into(),
        s @ 60..3600 => format!("{} dk önce", s / 60),
        s @ 3600..86400 => format!("{} saat önce", s / 3600),
        s => format!("{} gün önce", s / 86400),
    }
}

fn name(path: &str) -> &str {
    path.trim_end_matches('\\').rsplit('\\').next().unwrap_or(path)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Row(usize),
    Drop(usize),
    Clear,
}

impl Clips {
    pub fn new(ctx: &Ctx) -> Self {
        let mut s = Self { query: Field::new(60), found: Vec::new(), sel: 0, top: 0, flow: Flow::new(), asked: 0, fade: Spring::new(1.0, 0.24, 0.0), seen: 0, wide: Spring::new(0.0, 0.32, 0.12), used: false };
        s.refresh(ctx);
        s
    }
    fn refresh(&mut self, ctx: &Ctx) {
        let q = fold(self.query.text().trim());
        self.found = (0..ctx.state.clips.len()).filter(|n| q.is_empty() || fold(&words(&ctx.state.clips[*n])).contains(&q)).collect();
        self.sel = self.sel.min(self.found.len().saturating_sub(1));
        self.follow();
        self.stretch(ctx);
    }
    /// Secili satir gorunur kalsin.
    fn follow(&mut self) {
        self.top = self.top.min(self.found.len().saturating_sub(SHOW)).min(self.sel).max((self.sel + 1).saturating_sub(SHOW));
    }
    fn shown(&self) -> usize {
        self.found.len().min(SHOW)
    }
    fn panel(&self) -> Rect {
        // Onizleme acikken kisa listede de belli bir boyun altina inmez.
        let open = self.wide.target > 0.5;
        let w = if open { W } else { SLIM };
        Rect::new(PAD + (W - w) / 2.0, PAD, w, HEAD + (self.shown().max(1) as f32 * ROW).max(if open { 6.0 * ROW } else { ROW }) + FOOT)
    }
    /// Resim seciliyse genisler, yaziya gecince toplanir.
    fn stretch(&mut self, ctx: &Ctx) {
        let pic = self.found.get(self.sel).and_then(|n| ctx.state.clips.get(*n)).is_some_and(|k| matches!(k.what, Clip::Image(_)));
        self.wide.to((self.used && pic) as u8 as f32);
    }
    fn row(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + 8.0, r.y + HEAD + n as f32 * ROW, LEFT - 8.0, ROW - 4.0)
    }
    /// Secilenin buyuk gorundugu yer
    fn view(r: Rect) -> Rect {
        Rect::new(r.x + LEFT + 12.0, r.y + HEAD, W - LEFT - 24.0, r.h - HEAD - FOOT - 4.0)
    }
    /// Onizlemede resme kalan yer
    fn frame(r: Rect) -> Rect {
        let v = Self::view(r);
        Rect { h: v.h - 46.0, ..v }.inset(10.0)
    }
    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if let Some(n) = (0..self.shown()).find(|n| Self::row(r, *n).has(p)) {
            let q = Self::row(r, n);
            return Some(if p.0 > q.x + q.w - 36.0 { Hit::Drop(n + self.top) } else { Hit::Row(n + self.top) });
        }
        (!self.found.is_empty() && Rect::new(r.x + r.w - 130.0, r.y + r.h - FOOT, 120.0, FOOT).has(p)).then_some(Hit::Clear)
    }
}

impl Surface for Clips {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let (w, h) = (W + 2.0 * PAD, HEAD + SHOW as f32 * ROW + FOOT + 2.0 * PAD);
        // Ortada durur, iki yana birden genisler.
        Rect::new((ctx.screen.0 - w) / 2.0, (ctx.screen.1 * 0.18).min((ctx.screen.1 - h).max(0.0)), w, h)
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        super::compact(ctx)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let dt = dt * ctx.cfg.speed;
        self.flow.tick(dt) | self.fade.step(dt) | self.wide.step(dt)
    }
    fn needs(&mut self, ctx: &Ctx) -> Option<Action> {
        if self.wide.target < 0.5 {
            return None;
        }
        let n = *self.found.get(self.sel)?;
        let Clip::Image(s) = &ctx.state.clips.get(n)?.what else { return None };
        if s.mark == self.asked {
            return None;
        }
        self.asked = s.mark;
        let q = Self::frame(self.panel());
        Some(Action::BigClip(n, (q.w * ctx.scale) as u32, (q.h * ctx.scale) as u32))
    }
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool {
        if let Some(Hit::Row(n) | Hit::Drop(n)) = p.and_then(|p| self.hit(p)) {
            let new = std::mem::replace(&mut self.sel, n) != n || !self.used;
            self.used = true;
            self.stretch(ctx);
            return new;
        }
        false
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(p))
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        let max = self.found.len().saturating_sub(SHOW) as i32;
        self.top = (self.top as i32 - steps).clamp(0, max) as usize;
        self.sel = self.sel.clamp(self.top, (self.top + SHOW).min(self.found.len()).saturating_sub(1).max(self.top));
        None
    }
    fn click(&mut self, _: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b != Button::Left {
            return None;
        }
        match self.hit(p)? {
            Hit::Row(n) => self.found.get(n).map(|i| Action::PasteClip(*i)),
            Hit::Drop(n) => self.found.get(n).map(|i| Action::DropClip(Some(*i))),
            Hit::Clear => Some(Action::DropClip(None)),
        }
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        let n = self.found.len();
        match k {
            Key::Esc => return Some(Action::ClosePanel),
            Key::Enter => return self.found.get(self.sel).map(|i| Action::PasteClip(*i)),
            Key::Down | Key::Tab(false) if n > 0 => self.sel = (self.sel + 1) % n,
            Key::Up | Key::Tab(true) if n > 0 => self.sel = (self.sel + n - 1) % n,
            k => match self.query.key(k) {
                Some(Typed::Copy(t, _)) => return Some(Action::Clip(t)),
                Some(Typed::Changed) => {
                    (self.sel, self.top) = (0, 0);
                    self.refresh(ctx);
                }
                _ => {}
            },
        }
        self.follow();
        self.used |= matches!(k, Key::Down | Key::Up | Key::Tab(_));
        self.stretch(ctx);
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let w = SLIM + (W - SLIM) * self.wide.x;
        let r = Rect { x: PAD + (W - w) / 2.0, w, ..self.panel() };
        let accent = ctx.cfg.accent;
        let body = self.flow.frame(r, HEAD);
        c.glass(body, 22.0, &ctx.back, &panel_glass(ctx));
        self.flow.sheen(c, body, 22.0);
        let low = body.y + body.h;
        let y = r.y + HEAD / 2.0;
        c.icon(Icon::Clipboard, (r.x + 30.0, y), 20.0, accent);
        let k = Ink { size: 17.0, weight: Weight::SemiBold, col: WHITE, accent, focus: true };
        if self.query.is_empty() {
            hint(c, &k, "Kopyaladıklarında ara…", r.x + 54.0, y, r.w - 80.0);
        } else {
            self.query.paint(c, &k, r.x + 54.0, y, r.w - 84.0);
        }
        if self.found.is_empty() {
            let t = match (ctx.cfg.clips, ctx.state.clips.is_empty()) {
                (false, _) => "Pano geçmişi kapalı, Ayarlar'dan açabilirsin",
                (_, true) => "Henüz bir şey kopyalamadın",
                _ => "Bulamadım",
            };
            c.label(t, r.x + 24.0, r.y + HEAD + ROW / 2.0 - 2.0, 13.5, Weight::Medium, WHITE.a(0.6));
        }
        if self.shown() > 0 {
            let q = self.flow.pick(Self::row(r, self.sel - self.top));
            c.fill(q, 13.0, WHITE.a(0.13 * ((low - q.y) / ROW).clamp(0.0, 1.0)));
        }
        let mut alive = Vec::new();
        for n in 0..self.shown() {
            let q = Self::row(r, n);
            let i = n + self.top;
            let clip = &ctx.state.clips[self.found[i]];
            let id = id(clip);
            alive.push(id);
            let (a, dy) = self.flow.row(id, n);
            c.with_alpha(a * ((low - q.y) / ROW).clamp(0.0, 1.0), |c| Self::paint_clip(ctx, c, clip, Rect { y: q.y + dy, ..q }, i == self.sel));
        }
        self.flow.done(&alive);
        if let Some(k) = self.found.get(self.sel).map(|n| &ctx.state.clips[*n]) {
            let v = Self::view(r);
            let open = ((low - v.y - 60.0) / 200.0).clamp(0.0, 1.0) * ((self.wide.x - 0.55) / 0.45).clamp(0.0, 1.0);
            if std::mem::replace(&mut self.seen, id(k)) != id(k) {
                self.fade.jump(0.0);
                self.fade.to(1.0);
            }
            c.with_alpha(open * (0.25 + 0.75 * self.fade.x), |c| self.paint_view(ctx, c, r, k));
        }
        if low < r.y + r.h - 14.0 {
            // Kutu daha acilmadi.
            return;
        }
        let y = r.y + r.h - FOOT / 2.0 - 1.0;
        if self.found.len() > SHOW {
            let (all, h) = (self.found.len() as f32, SHOW as f32 * ROW);
            let bar = (h * SHOW as f32 / all).max(28.0);
            c.fill(Rect::new(r.x + LEFT + 3.0, r.y + HEAD + (h - bar) * self.top as f32 / (all - SHOW as f32), 4.0, bar), 2.0, WHITE.a(0.42));
        }
        c.label("Enter ya da tıkla: yapıştır", r.x + 20.0, y, 11.5, Weight::Medium, WHITE.a(0.5));
        if self.found.len() > SHOW {
            // Devami oldugu belli olsun: hangileri gorunuyor, kac tane var.
            let t = format!("{}-{} / {}", self.top + 1, self.top + self.shown(), self.found.len());
            super::center(c, &t, r.x + SLIM / 2.0 + 30.0, y, 11.5, Weight::Bold, WHITE.a(0.85));
        }
        if !self.found.is_empty() {
            let l = c.text.line("Hepsini sil", 11.5 * c.s, Weight::SemiBold);
            c.draw(&l, r.x + r.w - 20.0 - l.width / c.s, y, WHITE.a(0.75));
        }
    }
}

fn size_text(b: usize) -> String {
    let kb = b as f32 / 1024.0;
    if kb >= 1000.0 { format!("{:.1} MB", kb / 1024.0).replace('.', ",") } else { format!("{:.0} KB", kb.max(1.0)) }
}

/// "#C4A0FF" gibi bir renk kodu mu?
fn color(t: &str) -> Option<Rgba> {
    let h = t.trim().strip_prefix('#').filter(|h| h.len() == 6)?;
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 1.0))
}

fn web(t: &str) -> bool {
    let t = t.trim();
    ["http://", "https://"].iter().any(|p| t.starts_with(p)) && !t.contains(char::is_whitespace)
}

impl Clips {
    fn paint_clip(ctx: &Ctx, c: &mut Canvas, k: &Kept, q: Rect, on: bool) {
        c.fill(q, 13.0, WHITE.a(0.05));
        let ink = WHITE.a(if on { 1.0 } else { 0.86 });
        // Hepsi ayni boyda bir kutuyla baslar; resim kutuyu doldurur.
        let b = Rect::new(q.x + 6.0, q.y + 6.0, 68.0, q.h - 12.0);
        let title = match &k.what {
            Clip::Image(s) => {
                c.image(s.small.as_ref().as_ref(), b, 9.0);
                c.outline(b.inset(0.5), 8.5, 1.0, WHITE.a(0.20));
                format!("Resim  {} × {}", s.size.0, s.size.1)
            }
            Clip::Files(f) => {
                c.fill(b, 9.0, WHITE.a(0.10));
                c.icon(if f.len() > 1 { Icon::Files } else { Icon::File }, (b.cx(), b.cy()), 21.0, ink);
                if f.len() > 1 { format!("{} ve {} dosya daha", name(&f[0]), f.len() - 1) } else { name(&f[0]).to_string() }
            }
            Clip::Text(t) => {
                c.fill(b, 9.0, color(t).unwrap_or(WHITE.a(0.10)));
                if web(t) {
                    c.icon(Icon::Lan, (b.cx(), b.cy()), 19.0, ink);
                } else if color(t).is_none() {
                    super::center(c, "Aa", b.cx(), b.cy(), 16.0, Weight::Bold, ink);
                }
                t.split_whitespace().take(40).collect::<Vec<_>>().join(" ")
            }
        };
        let x = b.x + b.w + 12.0;
        let room = q.x + q.w - 12.0 - x - if on { 26.0 } else { 0.0 };
        let head = |c: &mut Canvas| {
            c.label_fit(&title, x, q.cy() - 8.5, 13.5, Weight::SemiBold, ink, room);
        };
        if matches!(k.what, Clip::Text(_)) { c.own(head) } else { head(c) }
        let when = crate::lang::tr(&ago(k.at, ctx.now)).into_owned();
        let mut at = x;
        if let Some(i) = &k.icon {
            c.picture(i, Rect::new(x, q.cy() + 3.0, 14.0, 14.0));
            at += 19.0;
        }
        let sub = if k.app.is_empty() { when } else { format!("{}  ·  {when}", k.app) };
        c.label_fit(&sub, at, q.cy() + 10.0, 11.0, Weight::Medium, WHITE.a(0.55), room - (at - x));
        if on {
            c.icon(Icon::Close, (q.x + q.w - 19.0, q.cy()), 11.0, WHITE.a(0.6));
        }
    }

    /// Sagdaki buyuk onizleme ve altindaki bilgi
    fn paint_view(&self, ctx: &Ctx, c: &mut Canvas, r: Rect, k: &Kept) {
        let (v, q) = (Self::view(r), Self::frame(r));
        c.fill(v, 16.0, crate::gfx::BLACK.a(0.16));
        let info = match &k.what {
            Clip::Image(s) => {
                let (w, h) = (s.size.0 as f32 / ctx.scale, s.size.1 as f32 / ctx.scale);
                let z = (q.w / w).min(q.h / h).min(1.0);
                let b = Rect::new(q.cx() - w * z / 2.0, q.cy() - h * z / 2.0, w * z, h * z);
                match ctx.state.clip_big.as_ref().filter(|b| b.0 == s.mark) {
                    Some((_, m)) => c.image(m.as_ref().as_ref(), b, 8.0),
                    // Buyugu hazirlanirken yeri belli olsun.
                    None => c.fill(b, 8.0, WHITE.a(0.06)),
                }
                c.outline(b, 8.0, 1.0, WHITE.a(0.16));
                format!("{} × {} piksel  ·  {}", s.size.0, s.size.1, size_text(s.png.len()))
            }
            Clip::Files(f) => {
                for (n, p) in f.iter().take(9).enumerate() {
                    let y = q.y + 12.0 + n as f32 * 26.0;
                    c.icon(Icon::File, (q.x + 10.0, y), 15.0, WHITE.a(0.75));
                    c.label_fit(name(p), q.x + 26.0, y, 13.0, Weight::SemiBold, WHITE.a(0.95), q.w - 30.0);
                }
                let at = f[0].trim_end_matches(name(&f[0])).trim_end_matches('\\');
                format!("{} dosya  ·  {at}", f.len())
            }
            Clip::Text(t) => {
                if let Some(col) = color(t) {
                    c.fill(q, 12.0, col);
                    c.label(t.trim(), q.x + 16.0, q.y + q.h - 22.0, 20.0, Weight::Bold, if col.0 as u32 + col.1 as u32 + col.2 as u32 > 400 { Rgba(20, 20, 26, 1.0) } else { WHITE });
                } else {
                    let most = (q.h / 20.0) as usize;
                    // Satir sonlari korunur; uzun satir kirilir.
                    let mut y = q.y + 10.0;
                    'all: for l in t.lines().take(most) {
                        let l: String = l.replace('\t', "    ").chars().take(600).collect();
                        if l.trim().is_empty() {
                            y += 12.0;
                            continue;
                        }
                        for w in c.own(|c| c.text.wrap(&l, 13.5 * c.s, Weight::Medium, q.w * c.s, most)) {
                            if y > q.y + q.h - 4.0 {
                                break 'all;
                            }
                            c.draw(&w, q.x, y, WHITE.a(0.94));
                            y += 20.0;
                        }
                    }
                }
                let (n, lines) = (t.trim().chars().count(), t.lines().filter(|l| !l.trim().is_empty()).count());
                if lines > 1 { format!("{lines} satır, {n} harf") } else if web(t) { format!("Bağlantı, {n} harf") } else { format!("{n} harf") }
            }
        };
        let y = v.y + v.h - 26.0;
        c.fill(Rect::new(v.x + 12.0, v.y + v.h - 46.0, v.w - 24.0, 1.0), 0.0, WHITE.a(0.10));
        let mut x = v.x + 14.0;
        if let Some(i) = &k.icon {
            c.picture(i, Rect::new(x, y - 10.0, 20.0, 20.0));
            x += 28.0;
        }
        let who = if k.app.is_empty() { "Kopyalandı" } else { &k.app };
        c.label_fit(who, x, y - 7.5, 12.5, Weight::Bold, WHITE, 180.0);
        c.label_fit(&info, x, y + 8.5, 11.0, Weight::Medium, WHITE.a(0.58), v.x + v.w - 90.0 - x);
        let l = c.text.line(&ago(k.at, ctx.now), 11.5 * c.s, Weight::SemiBold);
        c.draw(&l, v.x + v.w - 14.0 - l.width / c.s, y, WHITE.a(0.6));
    }
}

/// Yeni kopyalanani basa koyar; ayni sey listede bir kez durur.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn remember(list: &mut Vec<Kept>, c: Kept) -> bool {
    const MOST: usize = 200;
    const LONG: usize = 100_000;
    /// Resimlerin bellekte tutabilecegi yer
    const HEAVY: usize = 48 << 20;
    let bad = match &c.what {
        Clip::Text(t) => t.trim().is_empty() || t.len() > LONG,
        Clip::Files(f) => f.is_empty(),
        Clip::Image(s) => s.png.len() > HEAVY,
    };
    if bad || list.first().is_some_and(|x| x.what == c.what) {
        return false;
    }
    // Windows'un gecmisinden sonradan gelen eski kayit, daha yenisi varsa alinmaz; yoksa kendi zamanina konur.
    if list.iter().any(|x| x.what == c.what && x.at >= c.at) {
        return false;
    }
    list.retain(|x| x.what != c.what);
    let to = list.iter().position(|x| x.at <= c.at).unwrap_or(list.len());
    list.insert(to, c);
    list.truncate(MOST);
    let mut sum = 0;
    list.retain(|c| match &c.what {
        Clip::Image(s) => {
            sum += s.png.len();
            sum <= HEAVY
        }
        _ => true,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(what: Clip) -> Kept {
        Kept { what, at: std::time::Instant::now(), app: String::new(), icon: None }
    }

    #[test]
    fn hatirlar_arar_yapistirir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        for t in ["bir", "iki", "bir", "", "  ", "üç"] {
            remember(&mut c.state.clips, kept(Clip::Text(t.into())));
        }
        assert_eq!(c.state.clips.iter().map(|k| words(k).trim().to_string()).collect::<Vec<_>>(), ["üç", "bir", "iki"]);
        let mut p = Clips::new(&c);
        p.key(&c, Key::Down);
        assert_eq!(p.key(&c, Key::Enter), Some(Action::PasteClip(1)));
        "UC".chars().for_each(|x| drop(p.key(&c, Key::Char(x))));
        assert_eq!(p.key(&c, Key::Enter), Some(Action::PasteClip(0)));
        for n in 0..300 {
            remember(&mut c.state.clips, kept(Clip::Text(format!("yazi {n}"))));
        }
        assert_eq!(c.state.clips.len(), 200);
        let mut p = Clips::new(&c);
        (0..12).for_each(|_| drop(p.key(&c, Key::Down)));
        assert!(p.top > 0 && p.sel == 12 && p.sel < p.top + SHOW);
    }
    #[test]
    fn resim_ve_dosya_durur_ama_sismez() {
        let shot = |mark: u64, size: usize| {
            let small = std::sync::Arc::new(tiny_skia::Pixmap::new(4, 4).unwrap());
            Clip::Image(std::sync::Arc::new(crate::state::Shot { png: vec![0; size], small, size: (1920, 1080), mark }))
        };
        let mut c = Ctx::empty((1920.0, 1080.0));
        remember(&mut c.state.clips, kept(Clip::Files(vec!["C:\\a\\rapor.pdf".into()])));
        assert!(remember(&mut c.state.clips, kept(shot(1, 18 << 20))) && !remember(&mut c.state.clips, kept(shot(1, 18 << 20))), "ayni resim iki kez girmez");
        remember(&mut c.state.clips, kept(shot(2, 18 << 20)));
        remember(&mut c.state.clips, kept(shot(3, 18 << 20)));
        assert_eq!(c.state.clips.len(), 3, "en eski resim yer acar, dosya kalir");
        let find = |q: &str| {
            let mut p = Clips::new(&c);
            q.chars().for_each(|x| drop(p.key(&c, Key::Char(x))));
            p.found.len()
        };
        assert_eq!((find("ekran"), find("rapor"), find("yok")), (2, 1, 0));
    }

    #[test]
    fn buyugu_bir_kez_istenir() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let small = std::sync::Arc::new(tiny_skia::Pixmap::new(4, 4).unwrap());
        remember(&mut c.state.clips, kept(Clip::Image(std::sync::Arc::new(crate::state::Shot { png: vec![1], small, size: (1920, 1080), mark: 7 }))));
        remember(&mut c.state.clips, kept(Clip::Text("yazi".into())));
        let mut p = Clips::new(&c);
        assert_eq!(p.needs(&c), None, "yazinin buyugu istenmez");
        assert_eq!(p.panel().w, SLIM, "dar acilir");
        p.key(&c, Key::Down);
        assert!(matches!(p.needs(&c), Some(Action::BigClip(1, w, h)) if w > 300 && h > 200));
        assert_eq!((p.needs(&c), p.panel().w), (None, W));
        p.key(&c, Key::Up);
        assert_eq!(p.panel().w, SLIM, "yaziya gecince toplanir");
        assert!(color("#C4A0FF").is_some() && color("#zz").is_none() && web("https://a.b") && !web("https://a.b ve yazi"));
    }

    /// `BUGU_RESIM`: pano, uydurma kayitlarla (1800x1300 BGRA)
    #[test]
    #[ignore]
    fn pano_resmi() {
        use crate::gfx::{Backdrop, GlassCache};
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.scale = 2.0;
        let pic = |w: u32, h: u32, a: [u8; 3], b: [u8; 3]| {
            let mut m = tiny_skia::Pixmap::new(w, h).unwrap();
            for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                let t = (n as u32 % w) as f32 / w as f32 * 0.6 + (n as u32 / w) as f32 / h as f32 * 0.4;
                let bar = (n as u32 / w) % (h / 8).max(1) < h / 40 && (n as u32 % w) > w / 8 && (n as u32 % w) < w * 3 / 4;
                (0..3).for_each(|i| p[i] = if bar { 240 } else { (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8 });
                p[3] = 255;
            }
            std::sync::Arc::new(m)
        };
        for t in ["Akşam yedide kapıda ol", "#C4A0FF", "https://github.com/akemi1tr/bugu", "fn main() {\n    println!(\"selam\");\n}"] {
            remember(&mut c.state.clips, Kept { app: "Brave".into(), icon: Some(pic(48, 48, [40, 90, 250], [20, 40, 200])), ..kept(Clip::Text(t.into())) });
        }
        remember(&mut c.state.clips, kept(Clip::Files(vec!["C:\\Belgeler\\rapor.pdf".into(), "C:\\Belgeler\\tablo.xlsx".into()])));
        for (n, (a, b)) in [([200, 60, 90], [60, 20, 40]), ([60, 160, 80], [200, 220, 90])].into_iter().enumerate() {
            let shot = crate::state::Shot { png: vec![0; 250_000 + n], small: pic(168, 104, a, b), size: (1305, 789), mark: n as u64 + 1 };
            remember(&mut c.state.clips, Kept { app: "Ekran Alıntısı Aracı".into(), icon: Some(pic(48, 48, [90, 90, 90], [220, 220, 220])), ..kept(Clip::Image(std::sync::Arc::new(shot))) });
        }
        c.state.clip_big = Some((2, pic(805, 487, [60, 160, 80], [200, 220, 90])));
        c.back = Backdrop::plain(10, 10, Rgba(40, 44, 60, 1.0));
        let mut px = vec![0u8; 1800 * 1300 * 4];
        let (mut text, mut cache) = (crate::text::Text::new(&[], |_| None), GlassCache::default());
        let mut p = Clips::new(&c);
        p.key(&c, Key::Down);
        p.key(&c, Key::Up);
        for _ in 0..3 {
            p.paint(&c, &mut Canvas::new(&mut px, 1800, 1300, 2.0, (0.0, 0.0), &mut text, &mut cache).unwrap());
            for _ in 0..200 {
                p.tick(&c, 0.02);
            }
        }
        std::fs::write(std::env::var("BUGU_RESIM").unwrap(), px).unwrap();
    }

    #[test]
    fn eskiler_zamanina_konur() {
        let now = std::time::Instant::now();
        let at = |t: &str, ago: u64| Kept { at: now - std::time::Duration::from_secs(ago), ..kept(Clip::Text(t.into())) };
        let mut v = Vec::new();
        remember(&mut v, at("yeni", 10));
        for k in [at("yeni", 500), at("dun", 400), at("eski", 900), at("arada", 60)] {
            remember(&mut v, k);
        }
        let names: Vec<_> = v.iter().map(|k| match &k.what { Clip::Text(t) => t.as_str(), _ => "" }).collect();
        assert_eq!(names, ["yeni", "arada", "dun", "eski"]);
        assert!(remember(&mut v, at("eski", 0)) && v[0].what == Clip::Text("eski".into()) && v.len() == 4, "yeniden kopyalanan basa gelir");
    }
}
