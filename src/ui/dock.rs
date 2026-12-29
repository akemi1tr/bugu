use super::decor::{Band, Fall};
use super::pal::{Pal, World};
use super::{Button, Drops, Hide, Surface, PAD};
use crate::anim::Spring;
use crate::art::Art;
use crate::config::Shape;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, App, Badge, Ctx, Mark, Panel, Spot};
use crate::text::Weight;
use std::sync::Arc;
use tiny_skia::Pixmap;

pub const MARGIN: f32 = 6.0;
// Olculer gercek bir macOS dock'undan alindi; hepsi simgenin boyuna oranlidir.
/// Simgeler arasi bosluk
fn gap(icon: f32) -> f32 {
    (icon * 0.35).round()
}
/// Ilk simgenin sol, son simgenin sag kenara uzakligi
fn padx(icon: f32) -> f32 {
    (icon * 0.375).round()
}
/// Ayracin araya kattigi yer
fn sep(icon: f32) -> f32 {
    (icon * 0.5).round()
}
/// Simgenin dock'un ust kenarina uzakligi
fn head(icon: f32) -> f32 {
    (icon * 0.38).round()
}
const TIP: f32 = 28.0;
/// Bir ziplama kac saniye surer.
const HOP: f32 = 0.46;
/// Basiliyken bu kadar oynayinca tiklama degil suruklemedir.
const SLOP: f32 = 6.0;
/// Suruklenen simge dock'tan en cok bu kadar yukselir; pencere o sirada bu kadar buyur.
const LIFT: f32 = 100.0;

pub fn height(ctx: &Ctx) -> f32 {
    // Cift sayi: simge ve durum cubugu yarim piksele dusmez.
    (ctx.cfg.icon * 1.75 / 2.0).round() * 2.0
}

/// Simgenin ustundeki kirmizi sayi ve alttaki ilerleme cubugu.
fn mark(c: &mut Canvas, m: &Mark, q: Rect) {
    c.on_dark(|c| {
        if let Some(done) = m.done {
            let (h, x) = ((q.h * 0.11).max(3.0), q.w * 0.13);
            let t = Rect::new(q.x + x, q.y + q.h * 0.80 - h / 2.0, q.w - 2.0 * x, h);
            c.fill(t.inset(-1.0), h, Rgba(0, 0, 0, 0.55));
            let col = if m.stuck { Rgba(255, 190, 60, 1.0) } else { WHITE };
            // Ne kadar surecegi bilinmeyen is: soluk, dolu cubuk
            let (w, a) = if m.busy { (t.w, 0.45) } else { ((t.w * done.clamp(0.0, 1.0)).max(h), 1.0) };
            c.fill(Rect { w, ..t }, h / 2.0, Rgba(col.0, col.1, col.2, a));
        }
        let Some(b) = &m.badge else { return };
        // Capi simgenin yarisi, sag ust kosede hafif disari tasar.
        let d = q.w * 0.48;
        let (cx, cy) = (q.x + q.w * 0.87, q.y + q.h * 0.12);
        match b {
            Badge::Picture(p) => {
                // Uygulamanin kendi isareti (Discord'un rakamli kirmizi dairesi gibi) okunsun diye biraz buyuk
                let d = q.w * 0.54;
                c.picture(p, Rect::new(cx - d / 2.0, cy - d / 2.0, d, d));
            }
            Badge::Count(n) => {
                let text = if *n > 99 { "99+".into() } else { n.to_string() };
                let l = c.text.line_tabular(&text, d * 0.62 * c.s, Weight::Bold);
                let w = (l.width / c.s + d * 0.5).max(d);
                let x = cx + d / 2.0 - w;
                c.fill(Rect::new(x, cy - d / 2.0, w, d), d / 2.0, RED);
                c.draw(&l, x + (w - l.width / c.s) / 2.0, cy, WHITE);
            }
        }
    });
}

/// macOS'un bildirim kirmizisi
const RED: Rgba = Rgba(235, 78, 61, 1.0);

/// Dock'un ekranda kaplayacagi en; durum cubugu yanina sigip sigmadigini bununla bilir.
pub fn width(ctx: &Ctx) -> f32 {
    full(ctx).min(room(ctx))
}

/// Dock'a kalan yer. Cubuk alttayken iki yanda en az saat ve zil sigacak kadar bosluk kalir.
fn room(ctx: &Ctx) -> f32 {
    ctx.screen.0 - if ctx.low { 300.0 } else { 20.0 }
}

/// Kuculmeden once gereken en.
fn full(ctx: &Ctx) -> f32 {
    let (all, pins) = (ctx.state.apps.len(), ctx.state.apps.iter().filter(|a| a.pinned).count());
    let bin = ctx.cfg.bin as usize;
    let seps = if every(ctx) { (all > 0) as u8 + (pins > 0 && all > pins) as u8 + bin as u8 } else { (all > 0) as u8 };
    let i = ctx.cfg.icon;
    2.0 * padx(i) - gap(i) + (all + 2 + bin) as f32 * (i + gap(i)) + seps as f32 * sep(i)
}

/// Dock'a birakilinca acilmaz, sabitlenir.
fn is_program(file: &str) -> bool {
    let f = file.to_lowercase();
    [".exe", ".lnk", ".appref-ms", ".url"].iter().any(|e| f.ends_with(e))
}

#[derive(Clone, PartialEq, Debug)]
enum Id {
    Start,
    Search,
    App(String),
    Bin,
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
    /// Suruklenirken dock'tan ne kadar yukarida
    lift: Spring,
}

/// Suruklenen simgenin su anki yeri: sabitler arasinda ya da acik uygulamalar arasinda.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Pin(usize),
    Rest(usize),
}

/// Sol tusla tutulan simge. Yerler ekrana goredir; dock'un penceresi o sirada boy degistirir.
struct Hold {
    id: Id,
    start: (f32, f32),
    at: (f32, f32),
    /// Farenin simgenin ortasina uzakligi
    grab: (f32, f32),
    /// Tiklama siniri asildi, artik surukleniyor.
    live: bool,
    place: Place,
    /// Dock'tan disari cekildi: birakilinca kaldirilir.
    out: bool,
}

/// Adalar stilinde her bolum ayri adadir. Digerlerinde tek ayrac yeter: cop kutusunun solundaki;
/// kutu kapaliysa arama ile uygulamalarin arasindaki (boyut oradan ayarlanir).
fn every(ctx: &Ctx) -> bool {
    ctx.cfg.dock_shape == Shape::Islands
}

pub struct Dock {
    items: Vec<Item>,
    leaving: Vec<Item>,
    seps: Vec<f32>,
    /// Sabit olmayan ilk simgenin solu; arada cizgi olmasa da suruklerken sinir burasidir.
    edge: Option<f32>,
    width: Spring,
    mouse: Option<(f32, f32)>,
    tip: Spring,
    tip_text: String,
    tip_x: Spring,
    hold: Option<Hold>,
    /// Ayractan tutulmus boyutlandirma: (farenin ekrandaki y'si, o andaki simge boyu, degisti mi)
    sizing: Option<(f32, f32, bool)>,
    /// Ayraca son tiklama; ikincisi dock'u gizler
    sep_click: Option<std::time::Instant>,
    /// Farenin dock'taki son x'i: buyutme sonerken de ayni yer sabit kalir
    pin_x: f32,
    /// Adalar stilinde her adanin kendi susu olur.
    bands: [Band; 3],
    fall: Fall,
    pal: Pal,
    hide: Hide,
}

impl Dock {
    pub fn new(ctx: &Ctx) -> Self {
        let mut d = Self {
            items: Vec::new(),
            leaving: Vec::new(),
            seps: Vec::new(),
            edge: None,
            width: Spring::new(0.0, 0.32, 0.1),
            mouse: None,
            tip: Spring::new(0.0, 0.16, 0.0),
            tip_text: String::new(),
            tip_x: Spring::new(0.0, 0.18, 0.0),
            hold: None,
            sizing: None,
            sep_click: None,
            pin_x: 0.0,
            bands: Default::default(),
            fall: Fall::default(),
            pal: Pal::new(),
            hide: Hide::new(),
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
        // Saklanirken susuyle birlikte ekranin altindan cikar.
        let down = self.hide.at() * (h + MARGIN + 22.0);
        Rect::new((b.w - self.width.x) / 2.0, b.h - MARGIN - h + down, self.width.x, h)
    }

    /// Govdeyi cizer; susun oturacagi parcalari doner.
    /// `r` duran govde, `wide` buyutmeyle acilmis hali, `moves` simgelerin kaymasi.
    fn body(&self, ctx: &Ctx, c: &mut Canvas, r: Rect, wide: Rect, moves: &[f32]) -> Vec<Rect> {
        let all = r;
        let r = wide;
        let (round, g, accent) = (ctx.cfg.radius, crate::gfx::Glass { bold: true, ..ctx.glass() }, ctx.cfg.accent);
        let dark = |tint: Rgba| crate::gfx::Glass { tint, clear: 0.0, ..g };
        match ctx.cfg.dock_shape {
            Shape::Glass => c.glass(r, round, &ctx.back, &g),
            Shape::Black => c.glass(r, round, &ctx.back, &dark(Rgba(6, 6, 9, 0.97))),
            Shape::Neon => {
                let k = crate::theme::vivid(accent);
                c.glass(r, round, &ctx.back, &crate::gfx::Glass { shadow: 0.0, ..dark(Rgba(9, 8, 15, 0.9)) });
                for (w, a) in [(9.0, 0.07), (6.0, 0.12), (3.6, 0.22)] {
                    c.outline(r, round, w, k.a(a));
                }
                c.outline(r, round, 1.6, k);
            }
            Shape::Islands => {
                // Ayraclarin oldugu yerden bolunur; suruklerken yerler kaydikca adalar da kayar.
                // Buyuyen simgeler ayraci iter; ada da onunla birlikte uzar.
                let left = all.x - wide.x;
                let mut from = 0.0;
                let mut v = Vec::new();
                for x in self.seps.iter().map(|x| x + left + self.beside(*x, moves, left)).chain([r.w + 4.0]) {
                    let q = Rect::new(r.x + from, r.y, x - 4.0 - from, r.h);
                    if q.w > 20.0 {
                        c.glass(q, round, &ctx.back, &g);
                        v.push(q);
                    }
                    from = x + 5.0;
                }
                return v;
            }
            Shape::Bubbles => {
                let d = ctx.cfg.icon + 7.5;
                let base = all.cy() - 2.0 + d / 2.0;
                let own = |c: &mut Canvas, i: &Item, by: f32| {
                    let k = i.grow.x.clamp(0.0, 1.0);
                    // Baloncuk simgeyle birlikte kayar, buyur ve ayni cizgide durur.
                    let z = d * k * i.zoom.x.max(1.0);
                    let low = base - d / 2.0 * (1.0 - k);
                    let q = Rect::new(all.x + i.x.x + ctx.cfg.icon / 2.0 + by - z / 2.0, low - z, z, z);
                    c.glass(q, z * 0.36, &ctx.back, &crate::gfx::Glass { shadow: 0.0, bezel: g.bezel * 0.6, ..g });
                };
                self.leaving.iter().for_each(|i| own(c, i, 0.0));
                self.items.iter().zip(moves).for_each(|(i, m)| own(c, i, *m));
                return Vec::new();
            }
            // Goze gorunmez ama simgelerin arasi da dock'tur; orada sag tik calisir.
            Shape::Bare => {
                super::edge(c, r);
                return Vec::new();
            }
        }
        vec![r]
    }

    /// Farenin altindaki ayrac. Cizgi incedir; tutulan yer iki yanindaki bosluktur.
    fn sep_at(&self, ctx: &Ctx, p: (f32, f32)) -> bool {
        let r = self.panel(ctx);
        let (moves, wl, _) = self.spread(ctx);
        p.1 >= r.y && self.seps.iter().any(|x| (p.0 - r.x - x - self.beside(*x, &moves, wl)).abs() <= sep(ctx.cfg.icon) * 0.6)
    }

    /// Buyuyen simgeler komsularini iter. Govde macOS'taki gibi ortada kalir, iki yana esit acilir;
    /// fare gezerken saga sola kaymaz. Her simgenin kaymasi ve govdenin sola, saga buyumesi.
    fn spread(&self, ctx: &Ctx) -> (Vec<f32>, f32, f32) {
        let icon = ctx.cfg.icon;
        let more: Vec<f32> = self.items.iter().map(|i| if self.live().is_some() { 0.0 } else { (icon * (i.zoom.x - 1.0)).max(0.0) }).collect();
        let left = more.iter().sum::<f32>() / 2.0;
        let mut sum = 0.0;
        let moves = more.iter().map(|e| { sum += e; sum - e / 2.0 - left }).collect();
        (moves, left, left)
    }

    #[cfg(test)]
    pub fn pal(&mut self) -> &mut Pal {
        &mut self.pal
    }

    /// Penguenin yurudugu bir govde var mi?
    fn yard(ctx: &Ctx) -> bool {
        ctx.cfg.pal && !matches!(ctx.cfg.dock_shape, Shape::Bubbles | Shape::Bare)
    }

    /// Buyuyup govdenin ustune tasan simgeler, govdenin sol ust kosesine gore: (sol, sag, tepe)
    fn tops(&self, ctx: &Ctx) -> Vec<(f32, f32, f32)> {
        let icon = ctx.cfg.icon;
        let (moves, ..) = self.spread(ctx);
        let base = head(icon) + icon;
        self.items
            .iter()
            .zip(moves)
            .filter_map(|(i, m)| {
                let sz = icon * i.zoom.x;
                let (mid, top) = (i.x.x + icon / 2.0 + m, base - sz - i.lift.x);
                (top < -2.0).then_some((mid - sz / 2.0, mid + sz / 2.0, top))
            })
            .collect()
    }

    /// `x` yerindeki ayrac, solundaki simgeyle birlikte kayar.
    fn beside(&self, x: f32, moves: &[f32], left: f32) -> f32 {
        self.items.iter().zip(moves).filter(|(i, _)| i.x.x < x).last().map_or(-left, |m| *m.1)
    }

    /// Buyutmenin ortasi `u` iken (duran yerlesimde) bu simge ne kadar buyur? 0..1
    fn near(&self, ctx: &Ctx, i: &Item, u: f32) -> f32 {
        // Genislik uc simge araligi: fare gezerken toplam buyume, yani govdenin boyu sabit kalir.
        let reach = (ctx.cfg.icon + gap(ctx.cfg.icon)) * 1.5;
        let d = ((i.x.target + ctx.cfg.icon / 2.0 - u) / reach).abs().min(1.0);
        (d * std::f32::consts::FRAC_PI_2).cos().powi(2)
    }

    /// Duran yerlesimdeki `u` noktasi, dock ona gore buyuyunce ne kadar kayar?
    fn drift(&self, ctx: &Ctx, u: f32) -> f32 {
        let icon = ctx.cfg.icon;
        let (mut left, mut all) = (0.0, 0.0);
        for i in &self.items {
            let e = icon * (ctx.cfg.zoom - 1.0) * self.near(ctx, i, u);
            all += e;
            left += e * ((u - i.x.target) / icon).clamp(0.0, 1.0);
        }
        left - all / 2.0
    }

    /// Farenin gorundugu yerin duran yerlesimdeki karsiligi; buyutme oraya gore yapilir.
    fn still(&self, ctx: &Ctx, x: f32) -> f32 {
        let far = ctx.cfg.icon * 4.0;
        let (mut a, mut b) = (x - far, x + far);
        for _ in 0..24 {
            let u = (a + b) / 2.0;
            if u + self.drift(ctx, u) < x { a = u } else { b = u }
        }
        (a + b) / 2.0
    }

    fn item_at(&self, ctx: &Ctx, p: (f32, f32)) -> Option<usize> {
        let r = self.panel(ctx);
        // Ekranin en altina vurulan fare de saysin diye alt bosluk dahil.
        let (moves, wl, wr) = self.spread(ctx);
        if p.1 < r.y || p.0 < r.x - wl || p.0 > r.x + r.w + wr {
            return None;
        }
        if self.sep_at(ctx, p) {
            return None;
        }
        // Simge o an nerede gorunuyorsa orada tutulur.
        self.items.iter().zip(&moves).position(|(i, m)| {
            let mid = r.x + i.x.target + ctx.cfg.icon / 2.0 + m;
            (p.0 - mid).abs() <= (ctx.cfg.icon * i.zoom.x.max(1.0) + gap(ctx.cfg.icon)) / 2.0
        })
    }

    fn live(&self) -> Option<&Hold> {
        self.hold.as_ref().filter(|h| h.live)
    }

    /// Simgelerin sirasi ve ilk sabit olmayanin yeri. Suruklenen simge birakilacagi yerde durur.
    fn order(&self, ctx: &Ctx) -> (Vec<Id>, usize) {
        let ids = |pinned: bool| ctx.state.apps.iter().filter(move |a| a.pinned == pinned).map(|a| Id::App(a.key.clone()));
        let (mut pins, mut rest): (Vec<Id>, Vec<Id>) = (ids(true).collect(), ids(false).collect());
        if let Some(h) = self.live() {
            pins.retain(|i| *i != h.id);
            rest.retain(|i| *i != h.id);
            match h.place {
                Place::Pin(n) => pins.insert(n.min(pins.len()), h.id.clone()),
                Place::Rest(n) => rest.insert(n.min(rest.len()), h.id.clone()),
            }
        }
        let mut v = vec![Id::Start, Id::Search];
        v.extend(pins);
        let first = v.len();
        v.extend(rest);
        if ctx.cfg.bin {
            v.push(Id::Bin);
        }
        (v, first)
    }

    /// Suruklenen simge farenin altinda kalir; digerleri ona yer acar.
    fn carry_on(&mut self, ctx: &Ctx) {
        let (b, r, icon) = (self.bounds(ctx), self.panel(ctx), ctx.cfg.icon);
        let boundary = self.edge;
        let Some(h) = self.hold.as_ref().filter(|h| h.live) else { return };
        let Some(app) = Self::app(ctx, &h.id) else { return };
        let left = h.at.0 - h.grab.0 - icon / 2.0 - b.x - r.x;
        let left = left.clamp(padx(icon), (self.width.target - padx(icon) - icon).max(padx(icon)));
        let base = b.y + r.y + head(icon) + icon / 2.0;
        let up = (base - (h.at.1 - h.grab.1)).clamp(0.0, LIFT - 4.0);
        // Sabit olmayan simge yukari cekilince bir sey olmaz, yerine doner.
        let out = up > (icon * 1.4).min(LIFT - 16.0) && app.pinned;
        let (pins, own) = (ctx.state.apps.iter().filter(|a| a.pinned && a.key != app.key).count(), !app.target.is_empty());
        let slot = self.items.iter().find(|i| i.id == h.id).map_or(left, |i| i.x.target);
        // Komsusunu yarisindan cok ortunce yer degistirirler; esik iki yone ayri ki titremesin.
        let half = (icon + gap(icon)) * 0.45;
        let past = |x: f32| if x > slot { left > x - half } else { left > x + half };
        let before = self.items.iter().filter(|i| matches!(i.id, Id::App(_)) && i.id != h.id && past(i.x.target)).count();
        // Sabitlerle acik uygulamalari ayiran cizginin neresinde?
        let near = left + icon / 2.0 < boundary.unwrap_or(slot + icon + sep(icon));
        let place = if app.pinned {
            Place::Pin(before.min(pins))
        } else if own && pins > 0 && (before < pins || before == pins && near) {
            Place::Pin(before)
        } else {
            Place::Rest(before.saturating_sub(pins))
        };
        let id = h.id.clone();
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            i.x.put(left);
            i.lift.put(up);
        }
        let Some(h) = self.hold.as_mut() else { return };
        h.out = out;
        if std::mem::replace(&mut h.place, place) != place {
            self.changed(ctx);
        }
    }

    /// Birakildi: simge yeni yerine suzulur, yeni sira ayarlara yazilir.
    fn put_down(&mut self, ctx: &Ctx, h: Hold) -> Option<Action> {
        self.hold = Some(h);
        let (ids, first_rest) = self.order(ctx);
        let h = self.hold.take()?;
        self.changed(ctx);
        let Id::App(key) = &h.id else { return None };
        let pinned = Self::app(ctx, &h.id)?.pinned;
        let next = |end: usize| {
            let n = ids.iter().position(|i| *i == h.id)? + 1;
            ids[..end].get(n).and_then(|i| if let Id::App(k) = i { Some(k.clone()) } else { None })
        };
        let spot = match h.place {
            _ if h.out => Spot::Off,
            // Sabit olmayan simge dock'tan cok uzakta birakildi: vazgecilmistir.
            _ if !pinned && h.at.1 < h.start.1 - LIFT => return None,
            Place::Pin(_) => Spot::Pin(next(first_rest)),
            Place::Rest(_) => Spot::Rest(next(ids.len())),
        };
        Some(Action::DockPlace(key.clone(), spot))
    }

    /// Suruklenen dosyalar bu uygulamayla acilabilir mi? Magaza uygulamalari dosya yolu almaz.
    fn opens(a: &App) -> bool {
        !a.target.is_empty() && !a.target.starts_with("shell:")
    }

    /// Suruklenen dosya farenin altinda ne yapacak? (yazi, simge)
    fn carry_tip(&self, ctx: &Ctx, hot: Option<usize>) -> Option<(String, f32)> {
        let x = |n: usize| self.items[n].x.target + ctx.cfg.icon / 2.0;
        if let Some(n) = hot.filter(|n| self.items[*n].id == Id::Bin) {
            return Some(("Çöpe at".into(), x(n)));
        }
        if ctx.state.carry.iter().all(|f| is_program(f)) {
            let p = self.mouse?;
            let r = self.panel(ctx);
            return (p.1 >= r.y).then(|| ("Dock'a sabitle".into(), hot.map_or((p.0 - r.x).clamp(0.0, r.w), x)));
        }
        let n = hot?;
        let a = Self::app(ctx, &self.items[n].id)?;
        Some((if Self::opens(a) { format!("{} ile aç", a.name) } else { a.name.clone() }, x(n)))
    }

    fn retarget(&mut self, ctx: &Ctx) {
        if let Some(h) = self.live() {
            let id = h.id.clone();
            for i in &mut self.items {
                i.zoom.to(if i.id == id { 1.12 } else { 1.0 });
            }
            return self.tip.to(0.0);
        }
        let hot = self.mouse.filter(|_| self.sizing.is_none()).and_then(|p| self.item_at(ctx, p));
        // Onizleme karti aciksa ad zaten orada yaziyor.
        let card = ctx.state.peek.is_some();
        let panel = self.panel(ctx);
        let icon = ctx.cfg.icon;
        if let Some(p) = self.mouse {
            self.pin_x = self.still(ctx, p.0 - panel.x);
        }
        // Ayracin ustundeyken de buyutme surer; dock'un disinda soner.
        let on = hot.is_some() || self.sizing.is_none() && self.mouse.is_some_and(|p| self.sep_at(ctx, p));
        let near: Vec<f32> = self.items.iter().map(|i| if on { self.near(ctx, i, self.pin_x) } else { 0.0 }).collect();
        for (i, near) in self.items.iter_mut().zip(near) {
            i.zoom.to(1.0 + (ctx.cfg.zoom - 1.0) * near);
        }
        if !ctx.state.carry.is_empty() {
            match self.carry_tip(ctx, hot) {
                Some((t, x)) => {
                    self.tip_text = t;
                    if self.tip.x < 0.05 {
                        self.tip_x.jump(x);
                    }
                    self.tip_x.to(x);
                    self.tip.to(1.0);
                }
                None => self.tip.to(0.0),
            }
            return;
        }
        match hot {
            Some(h) if !card => {
                let it = &self.items[h];
                self.tip_text = match &it.id {
                    Id::Start => "Başlat".into(),
                    Id::Search => "Ara".into(),
                    Id::Bin => "Çöp kutusu".into(),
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
    fn slot(&self, ctx: &Ctx, key: &str) -> Option<Rect> {
        let i = self.items.iter().find(|i| i.id == Id::App(key.into()))?;
        let (b, h, icon) = (self.bounds(ctx), height(ctx), ctx.cfg.icon);
        // Gizliyse de cikinca duracagi yer
        let (x, y) = ((b.w - self.width.target) / 2.0 + i.x.target, b.h - MARGIN - h + head(icon));
        Some(Rect::new(b.x + x, b.y + y, icon, icon))
    }
    fn risen(&self, ctx: &Ctx) -> Option<bool> {
        ctx.hides().then(|| self.hide.risen())
    }
    fn each_screen(&self) -> bool {
        true
    }
    fn bounds(&self, ctx: &Ctx) -> Rect {
        // Genislik uygulama sayisiyla degisir; her acilista pencereyi yeniden
        // boyutlandirmamak icin 160'lik adimlarla buyur.
        let mut need = self.width.target.max(self.width.x) + 2.0 * PAD + 120.0;
        if ctx.hides() {
            // Saklanan dock'u cagiran serit ekranin altinda genis durur.
            need = need.max(ctx.screen.0 * 0.6);
        }
        let w = ((need / 160.0).ceil() * 160.0).min(ctx.screen.0);
        let lift = if self.live().is_some() { LIFT } else { 0.0 };
        let h = height(ctx) + ctx.cfg.icon * (ctx.cfg.zoom - 1.0).max(0.12) + MARGIN + TIP + 22.0 + lift;
        Rect::new((ctx.screen.0 - w) / 2.0, ctx.screen.1 - h, w, h)
    }

    fn changed(&mut self, ctx: &Ctx) -> bool {
        let speed = ctx.cfg.speed;
        // Suruklenen uygulama bu arada kapandiysa elde bir sey kalmaz.
        if self.live().is_some_and(|h| Self::app(ctx, &h.id).is_none()) {
            self.hold = None;
        }
        let (ids, first_rest) = self.order(ctx);

        let mut old = std::mem::take(&mut self.items);
        self.seps.clear();
        self.edge = None;
        let every = every(ctx);
        let icon = ctx.cfg.icon;
        let mut x = padx(icon);
        for (n, id) in ids.iter().enumerate() {
            if n == first_rest && n > 2 {
                // Cizgi yokken sinir simgenin biraz icindedir: hafifce sola cekmek sabitlemeye yeter.
                self.edge = Some(if every { x + (sep(icon) - gap(icon)) / 2.0 } else { x + icon * 0.2 });
            }
            let line = if every {
                n == 2 || (n == first_rest && n > 2) || *id == Id::Bin && n > 2 && self.seps.last().is_none_or(|s| x - s > sep(icon))
            } else if ctx.cfg.bin {
                *id == Id::Bin
            } else {
                n == 2
            };
            if line {
                self.seps.push(x + (sep(icon) - gap(icon)) / 2.0 - 0.5);
                x += sep(icon);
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
                    lift: Spring::new(0.0, 0.34 / speed, 0.18),
                },
            };
            if self.sizing.is_some() {
                // Boyutlandirirken dock elin altinda kalir, arkadan yetismez.
                it.x.jump(x);
            } else {
                it.x.to(x);
            }
            if *id == Id::Bin {
                it.icon = ctx.state.bin.clone();
            }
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
            x += icon + gap(icon);
            self.items.push(it);
        }
        self.width.to(x - gap(icon) + padx(icon));
        if self.sizing.is_some() {
            self.width.jump(self.width.target);
        }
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
        let s = &ctx.state;
        let keep = self.mouse.is_some() || self.hold.is_some() || self.sizing.is_some() || !s.carry.is_empty() || s.peek.is_some() || s.menu == Some(ctx.at) || s.genie == Some(ctx.at)
            || s.panel.is_some_and(|p| p.0 == Panel::Start && p.1 == ctx.at) || s.apps.iter().any(|a| a.attention);
        let mut m = self.hide.step(ctx, ctx.hides(), keep, dt);
        m |= self.width.step(dt * ctx.cfg.speed);
        m |= self.fall.step(dt);
        m |= self.tip.step(dt * ctx.cfg.speed);
        m |= self.tip_x.step(dt * ctx.cfg.speed);
        self.leaving.retain_mut(|i| {
            i.zoom.to(1.0);
            i.zoom.step(dt);
            i.grow.step(dt) && i.grow.x > 0.03
        });
        m |= !self.leaving.is_empty();
        let held = self.live().map(|h| h.id.clone());
        if held.is_some() && m {
            // Dock genisleyip daralirken simge farenin altindan kaymasin.
            self.carry_on(ctx);
        }
        for i in &mut self.items {
            m |= i.grow.step(dt);
            if held.as_ref() != Some(&i.id) {
                m |= i.x.step(dt) | i.lift.step(dt);
            }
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
        let fresh = self.mouse.is_none() && p.is_some();
        self.mouse = p;
        self.retarget(ctx);
        if fresh && ctx.cfg.flurry && ctx.decor().is_some() {
            let r = self.panel(ctx);
            self.fall.start(ctx.now, Rect::new(r.x + 8.0, r.y - 16.0, r.w - 16.0, 12.0));
            return true;
        }
        self.items.iter().any(|i| i.zoom.moving()) || self.tip.moving() || self.tip_x.moving()
    }
    fn plays(&self, ctx: &Ctx) -> Option<u32> {
        if ctx.hides() && !self.hide.risen() {
            return None;
        }
        let lights = ctx.cfg.flurry && self.bands[0].lively();
        match (Self::yard(ctx) && !self.pal.asleep(), Self::yard(ctx) || lights) {
            (true, _) => Some(if self.pal.calm() { 50 } else { 28 }),
            (_, true) => Some(66),
            _ => None,
        }
    }
    fn play(&mut self, ctx: &Ctx, dt: f32) {
        let r = self.panel(ctx);
        let mouse = self.mouse.map(|p| (p.0 - r.x, p.1 - r.y));
        let kind = ctx.decor().filter(|_| ctx.cfg.flurry);
        if kind.is_some() {
            let (_, wl, _) = self.spread(ctx);
            self.bands.iter_mut().for_each(|b| b.play(dt, mouse.map(|m| (m.0 + wl, m.1))));
        }
        if Self::yard(ctx) {
            let tops = self.tops(ctx);
            self.pal.play(&World { w: r.w, radius: ctx.cfg.radius.min(r.h / 2.0), mouse, tops: &tops, kind }, dt);
        }
    }
    fn over_app(&self, ctx: &Ctx) -> Option<Option<(String, f32)>> {
        if self.live().is_some() {
            return Some(None);
        }
        let hot = self.mouse.and_then(|p| self.item_at(ctx, p)).map(|n| &self.items[n]);
        Some(hot.and_then(|i| {
            let a = Self::app(ctx, &i.id).filter(|a| !a.windows.is_empty())?;
            let mid = i.x.target + ctx.cfg.icon / 2.0;
            let x = self.bounds(ctx).x + self.panel(ctx).x + mid + self.drift(ctx, mid);
            Some((a.key.clone(), x))
        }))
    }

    /// Cok uygulama acilinca dock kuculur, ekranin disina tasmaz.
    fn shrink(&self, ctx: &Ctx) -> f32 {
        (room(ctx) / full(ctx)).clamp(0.4, 1.0)
    }

    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        super::mark(&(self.item_at(ctx, p).map(|n| &self.items[n].id), self.sep_at(ctx, p)))
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        let (b, r) = (self.bounds(ctx), self.panel(ctx));
        let at = (p.0 + b.x, p.1 + b.y);
        self.sizing = self.sep_at(ctx, p).then_some((at.1, ctx.cfg.icon, false));
        self.hold = self.item_at(ctx, p).map(|n| {
            let i = &self.items[n];
            let mid = (b.x + r.x + i.x.target + ctx.cfg.icon / 2.0 + self.spread(ctx).0[n], b.y + r.y + head(ctx.cfg.icon) + ctx.cfg.icon / 2.0);
            Hold { id: i.id.clone(), start: at, at, grab: (at.0 - mid.0, at.1 - mid.1), live: false, place: Place::Rest(0), out: false }
        });
        None
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        let b = self.bounds(ctx);
        let at = (p.0 + b.x, p.1 + b.y);
        if let Some((y, icon, moved)) = &mut self.sizing {
            // Yukari cekince buyur, asagi itince kuculur.
            let v = (*icon + (*y - at.1) * 0.6).round().clamp(20.0, 64.0);
            *moved |= (at.1 - *y).abs() > 2.0;
            return (*moved && v != ctx.cfg.icon).then_some(Action::DockSize(v, false));
        }
        let h = self.hold.as_mut()?;
        h.at = at;
        if h.live {
            self.carry_on(ctx);
            return None;
        }
        if !matches!(h.id, Id::App(_)) || (at.0 - h.start.0).hypot(at.1 - h.start.1) < SLOP {
            return None;
        }
        // Once oldugu yerde dursun; ilk hesap bu yere gore yapilir.
        let pinned = |v: bool| ctx.state.apps.iter().filter(move |a| a.pinned == v).position(|a| h.id == Id::App(a.key.clone()));
        h.place = pinned(true).map(Place::Pin).or(pinned(false).map(Place::Rest))?;
        h.live = true;
        self.retarget(ctx);
        self.carry_on(ctx);
        Some(Action::HideCard)
    }
    fn moved(&mut self) -> bool {
        self.live().is_some() || self.sizing.is_some_and(|s| s.2)
    }
    fn resizes(&self, ctx: &Ctx) -> bool {
        self.sizing.is_some() || self.hold.is_none() && self.mouse.is_some_and(|p| self.sep_at(ctx, p))
    }
    fn cancel(&mut self, ctx: &Ctx) {
        self.sizing = None;
        if self.hold.take().is_some() {
            self.changed(ctx);
        }
    }

    fn takes_files(&self) -> Option<Drops> {
        Some(Drops::Apps)
    }
    fn wants_files(&self, ctx: &Ctx) -> bool {
        let hot = self.mouse.and_then(|p| self.item_at(ctx, p));
        if hot.is_some_and(|n| self.items[n].id == Id::Bin) {
            return true;
        }
        if ctx.state.carry.iter().all(|f| is_program(f)) {
            return self.mouse.is_some_and(|p| p.1 >= self.panel(ctx).y);
        }
        hot.and_then(|n| Self::app(ctx, &self.items[n].id)).is_some_and(Self::opens)
    }
    fn drop_files(&mut self, ctx: &Ctx, p: (f32, f32), files: Vec<String>) -> Option<Action> {
        let r = self.panel(ctx);
        if self.item_at(ctx, p).is_some_and(|n| self.items[n].id == Id::Bin) {
            return Some(Action::Recycle(files));
        }
        if files.iter().all(|f| is_program(f)) {
            let next = self.items.iter().find(|i| {
                r.x + i.x.target + ctx.cfg.icon / 2.0 > p.0 && Self::app(ctx, &i.id).is_some_and(|a| a.pinned)
            });
            let next = next.and_then(|i| if let Id::App(k) = &i.id { Some(k.clone()) } else { None });
            return Some(Action::PinFiles(files, next));
        }
        let a = Self::app(ctx, &self.items[self.item_at(ctx, p)?].id).filter(|a| Self::opens(a))?;
        Some(Action::OpenWith(a.target.clone(), files))
    }

    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b == Button::Left {
            if let Some(h) = self.hold.take().filter(|h| h.live) {
                return self.put_down(ctx, h);
            }
        }
        if let Some((_, _, true)) = self.sizing.take().filter(|_| b == Button::Left) {
            return Some(Action::DockSize(ctx.cfg.icon, true));
        }
        if b == Button::Left && Self::yard(ctx) && self.item_at(ctx, p).is_none() {
            let r = self.panel(ctx);
            let tops = self.tops(ctx);
            let w = World { w: r.w, radius: ctx.cfg.radius.min(r.h / 2.0), mouse: None, tops: &tops, kind: ctx.decor().filter(|_| ctx.cfg.flurry) };
            if self.pal.click(&w, (p.0 - r.x, p.1 - r.y)) {
                return None;
            }
        }
        if self.sep_at(ctx, p) {
            let now = std::time::Instant::now();
            return match b {
                Button::Right => Some(Action::DockMenu),
                // Cift tiklama: gizle ya da hep goster
                Button::Left if self.sep_click.take().is_some_and(|t| (now - t).as_millis() < 450) => Some(Action::DockHide),
                Button::Left => {
                    self.sep_click = Some(now);
                    None
                }
                Button::Middle => None,
            };
        }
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
            (Id::Bin, Button::Right) => Action::BinMenu,
            (Id::Bin, _) => Action::OpenBin,
            (_, Button::Right) => Action::MainMenu,
            (Id::Start, _) => Action::Panel(Panel::Start),
            (Id::Search, _) => Action::Panel(Panel::Launcher),
        })
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let icon = ctx.cfg.icon;
        let (moves, wl, wr) = self.spread(ctx);
        // Simgeler buyurken govde de acilir; simgelerin yeri yine `r`e goredir.
        let wide = Rect::new(r.x - wl, r.y, r.w + wl + wr, r.h);
        let mut bodies = Vec::new();
        match ctx.cfg.dock_shape {
            Shape::Black | Shape::Neon => bodies = self.body(ctx, c, r, wide, &moves),
            // Parcalar ve simgeler ayni karari paylasir; yalin stilde govde yoktur, yine de uyar.
            _ => c.together(wide, &ctx.back, &crate::gfx::Glass { bold: true, ..ctx.glass() }, |c| bodies = self.body(ctx, c, r, wide, &moves)),
        }
        // Fareyi ekranin dibine kadar itince de simgeye denk gelsin.
        super::edge(c, Rect::new(wide.x, r.y + r.h, wide.w, self.bounds(ctx).h - r.y - r.h));
        let decor = ctx.decor();
        if let Some(k) = decor {
            for (b, q) in self.bands.iter_mut().zip(&bodies) {
                c.on_dark(|c| b.paint(c, k, *q, ctx.cfg.radius, false));
            }
        }
        let yard = Self::yard(ctx);
        let tops = self.tops(ctx);
        let world = World { w: r.w, radius: ctx.cfg.radius.min(r.h / 2.0), mouse: self.mouse.map(|p| (p.0 - r.x, p.1 - r.y)), tops: &tops, kind: decor.filter(|_| ctx.cfg.flurry) };
        if yard && bodies.len() == 1 {
            c.on_dark(|c| self.pal.paint_snow(c, bodies[0], &world));
        }
        if decor.is_some() {
            for (b, q) in self.bands.iter().zip(&bodies) {
                c.on_dark(|c| b.shine(c, *q, ctx.cfg.radius, false));
            }
        }
        if ctx.cfg.dock_shape != Shape::Islands {
            let hot = self.sizing.is_some() || self.mouse.is_some_and(|p| self.sep_at(ctx, p));
            for x in &self.seps {
                let by = self.beside(*x, &moves, wl);
                c.fill(Rect::new(r.x + x + by, r.y + r.h * 0.13, 1.0, r.h * 0.74), 0.5, WHITE.a(if hot { 0.75 } else { 0.42 }));
            }
        }
        if ctx.hides() {
            let b = self.bounds(ctx);
            super::edge(c, Rect::new(0.0, b.h - 2.0, b.w, 2.0));
        }
        // Simgelerin oturdugu cizgi; buyurken yukari dogru buyurler.
        let base = r.y + head(icon) + icon;
        for it in &self.leaving {
            if let Some(img) = &it.icon {
                let sz = icon * it.grow.x.clamp(0.0, 1.1);
                let cx = r.x + it.x.x + icon / 2.0;
                let q = Rect::new(cx - sz / 2.0, base - (icon + sz) / 2.0 - it.lift.x, sz, sz);
                c.with_alpha(it.grow.x.clamp(0.0, 1.0), |c| c.picture(img, q));
            }
        }
        // Suruklenen simge hepsinin ustunde durur.
        let held = self.live().map(|h| h.id.clone());
        let on_top = self.items.iter().filter(|i| held.as_ref() == Some(&i.id));
        let shift = |id: &Id| self.items.iter().position(|i| i.id == *id).map_or(0.0, |n| moves[n]);
        for it in self.items.iter().filter(|i| held.as_ref() != Some(&i.id)).chain(on_top) {
            let g = it.grow.x;
            if g < 0.02 {
                continue;
            }
            let z = it.zoom.x * (1.0 - 0.12 * it.press.x) * g;
            let sz = icon * z;
            let cx = r.x + it.x.x + icon / 2.0 + shift(&it.id);
            let up = it.hop.map_or(0.0, |(t, _)| (t / HOP * std::f32::consts::PI).sin().abs() * icon * 0.42)
                + (1.0 - g.min(1.0)) * icon / 2.0
                + it.lift.x;
            let q = Rect::new(cx - sz / 2.0, base - sz - up, sz, sz);
            match &it.id {
                Id::Start | Id::Search => {
                    let (i, k) = if it.id == Id::Start { (Icon::Windows, 0.62) } else { (Icon::Search, 0.60) };
                    if ctx.cfg.plates {
                        let (top, low) = if it.id == Id::Start { (Rgba(74, 178, 255, 1.0), Rgba(8, 112, 242, 1.0)) } else { (Rgba(156, 158, 166, 1.0), Rgba(100, 102, 110, 1.0)) };
                        c.fill_gradient(q, sz * crate::plate::CORNER, top, low);
                        c.on_dark(|c| c.icon(i, (q.cx(), q.cy()), sz * k, WHITE));
                    } else {
                        c.art(if it.id == Id::Start { Art::Start } else { Art::Search }, (q.cx(), q.cy()), sz);
                    }
                }
                Id::Bin => match &it.icon {
                    Some(img) => c.picture(img, q.inset(-sz * 0.05)),
                    None => c.art(Art::Bin, (q.cx(), q.cy()), sz),
                },
                id => {
                    let Some(a) = Self::app(ctx, id) else { continue };
                    match &a.icon {
                        Some(img) => c.picture(img, q),
                        None => {
                            c.fill(q, sz * 0.24, WHITE.a(0.14));
                            c.icon(Icon::App, (q.cx(), q.cy()), sz * 0.6, WHITE.a(0.8));
                        }
                    }
                    if let Some(m) = ctx.state.marks.get(&a.key) {
                        mark(c, m, q);
                    }
                    let d = it.dot.x;
                    if d > 0.02 && held.as_ref() != Some(id) {
                        // Acik uygulamanin altinda macOS'taki gibi yalnizca bir nokta durur.
                        let w = (icon * 0.1).max(3.0) * d.min(1.0);
                        let y = r.y + r.h - icon * 0.15;
                        c.fill(Rect::new(cx - w / 2.0, y - w / 2.0, w, w), w / 2.0, c.ink(WHITE.a(0.96)));
                    }
                }
            }
        }
        if let Some(k) = decor {
            c.on_dark(|c| self.fall.paint(c, k));
        }
        if yard {
            c.on_dark(|c| self.pal.paint(c, (r.x, r.y), &world));
        }
        if let Some(i) = self.live().filter(|h| h.out).and_then(|h| self.items.iter().find(|i| i.id == h.id)) {
            let l = c.text.line("Dock'tan kaldır", 13.0 * c.s, Weight::SemiBold);
            let w = l.width / c.s + 22.0;
            let x = r.x + i.x.x + icon / 2.0 - w / 2.0;
            let q = Rect::new(x, (base - icon * 1.12 - i.lift.x - TIP - 6.0).max(1.0), w, TIP);
            c.glass(q, 10.0, &ctx.back, &crate::gfx::Glass { shadow: 0.0, ..ctx.glass() });
            c.draw(&l, x + 11.0, q.cy(), WHITE);
        }
        let t = self.tip.x;
        if t > 0.01 && !self.tip_text.is_empty() {
            let l = c.text.line_fit(&self.tip_text, 13.0 * c.s, Weight::SemiBold, 260.0 * c.s);
            let w = l.width / c.s + 22.0;
            let top = r.y - (icon * (ctx.cfg.zoom - 1.0) - head(icon)).max(0.0) - TIP - 6.0 + (1.0 - t) * 5.0;
            let b = self.bounds(ctx);
            let near = self.items.iter().zip(&moves).min_by(|a, b| (a.0.x.x + icon / 2.0 - self.tip_x.x).abs().total_cmp(&(b.0.x.x + icon / 2.0 - self.tip_x.x).abs())).map_or(0.0, |m| *m.1);
            let x = (r.x + self.tip_x.x + near - w / 2.0).clamp(PAD, (b.w - w - PAD).max(PAD));
            let q = Rect::new(x, top.max(1.0), w, TIP);
            let g = crate::gfx::Glass { shadow: 0.0, ..ctx.glass() };
            c.with_alpha(t, |c| {
                c.glass(q, 10.0, &ctx.back, &g);
                c.draw(&l, x + 11.0, q.cy(), WHITE);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::gfx::{Backdrop, Rgba};
    use crate::state::State;

    /// a b c sabit, x y acik
    fn ctx() -> Ctx {
        let app = |k: &str, pinned: bool| App {
            key: k.into(), name: k.into(), target: if k == "y" { String::new() } else { format!("{k}.exe") }, icon: None,
            pinned, windows: if pinned { Vec::new() } else { vec![1] }, active: false, attention: false,
        };
        Ctx {
            cfg: Config::default(),
            state: State {
                apps: vec![app("a", true), app("b", true), app("c", true), app("x", false), app("y", false)],
                ..Default::default()
            },
            back: Backdrop::plain(1920, 1080, Rgba(0, 0, 0, 1.0)),
            screen: (1920.0, 1080.0),
            scale: 1.0,
            fit: 1.0,
            low: false,
            strip: false,
            at: 0,
            now: std::time::Instant::now(),
        }
    }
    fn settled(c: &Ctx, d: &mut Dock) {
        for n in 0.. {
            if !d.tick(c, 1.0 / 60.0) {
                return;
            }
            assert!(n < 600, "dock durulmadi");
        }
    }
    #[test]
    fn ayractan_boyutlanir() {
        let c = ctx();
        let mut d = Dock::new(&c);
        settled(&c, &mut d);
        let r = d.panel(&c);
        for x in d.seps.clone() {
            let p = (r.x + x, r.cy());
            d.hover(&c, Some(p));
            assert!(d.resizes(&c) && d.item_at(&c, p).is_none(), "ayracta ok boyutlandirma okudur");
            d.press(&c, p);
            assert_eq!(d.drag(&c, (p.0, p.1 - 1.0)), None, "titreyen el boyutlandirmaz");
            assert_eq!(d.drag(&c, (p.0, p.1 - 10.0)), Some(Action::DockSize(46.0, false)));
            assert_eq!(d.drag(&c, (p.0, p.1 - 900.0)), Some(Action::DockSize(64.0, false)));
            assert_eq!(d.drag(&c, (p.0, p.1 + 900.0)), Some(Action::DockSize(20.0, false)));
            assert!(d.moved());
            assert_eq!(d.click(&c, p, Button::Left), Some(Action::DockSize(c.cfg.icon, true)));
        }
        let p = (r.x + d.seps[0], r.cy());
        assert_eq!(d.click(&c, p, Button::Right), Some(Action::DockMenu));
        assert_eq!((d.click(&c, p, Button::Left), d.click(&c, p, Button::Left)), (None, Some(Action::DockHide)), "cift tik gizler");
        // Simgenin ustunde boyutlandirma yoktur.
        let q = local(&c, &d, mid(&c, &d, "b"));
        d.hover(&c, Some(q));
        assert!(!d.resizes(&c));
    }

    #[test]
    fn cop_kutusu_sondadir() {
        let mut c = ctx();
        let mut d = Dock::new(&c);
        settled(&c, &mut d);
        let i = d.items.last().unwrap();
        assert_eq!(i.id, Id::Bin);
        let r = d.panel(&c);
        let p = (r.x + i.x.target + c.cfg.icon / 2.0, r.cy());
        assert_eq!((d.click(&c, p, Button::Left), d.click(&c, p, Button::Right)), (Some(Action::OpenBin), Some(Action::BinMenu)));
        // Program bile olsa cop kutusunun ustune birakilan atilir, sabitlenmez.
        c.state.carry = vec!["C:\\x.exe".into()];
        d.hover(&c, Some(p));
        assert!(d.wants_files(&c) && d.tip_text == "Çöpe at");
        assert_eq!(d.drop_files(&c, p, vec!["C:\\x.exe".into()]), Some(Action::Recycle(vec!["C:\\x.exe".into()])));
        let n = d.seps.len();
        c.cfg.bin = false;
        d.changed(&c);
        assert!(d.items.iter().all(|i| i.id != Id::Bin) && (n, d.seps.len()) == (1, 1), "tek ayrac hep vardir, boyut oradan ayarlanir");
        c.cfg.dock_shape = Shape::Islands;
        d.changed(&c);
        assert!(d.seps.len() > 1, "adalar yine bolunur");
        c.cfg.dock_shape = Shape::Glass;
        c.cfg.bin = true;
        c.state.apps.clear();
        d.changed(&c);
        assert_eq!(d.seps.len(), 1, "hic uygulama yokken tek ayrac yeter");
    }

    /// Fare bir uctan obur uca giderken govde ortada durur; farenin altindaki simge de secili olandir.
    #[test]
    fn fare_gezerken_dock_kaymaz() {
        let mut c = ctx();
        let app = c.state.apps[0].clone();
        c.state.apps = (0..9).map(|n| crate::state::App { key: format!("u{n}"), ..app.clone() }).collect();
        (c.cfg.zoom, c.cfg.icon) = (1.6, 28.0);
        let mut d = Dock::new(&c);
        settled(&c, &mut d);
        let r = d.panel(&c);
        let (mut wide, mut last) = (Vec::new(), 0);
        for x in (0..=r.w as i32).step_by(3) {
            let p = (r.x + x as f32, r.cy());
            d.hover(&c, Some(p));
            settled(&c, &mut d);
            let (moves, a, b) = d.spread(&c);
            assert!((a - b).abs() < 0.01, "iki yana esit acilir");
            if x as f32 > r.w * 0.3 && (x as f32) < r.w * 0.7 {
                wide.push(a);
            }
            if let Some(n) = d.item_at(&c, p) {
                assert!(n >= last, "geri atlamaz");
                last = n;
                let mid = r.x + d.items[n].x.x + c.cfg.icon / 2.0 + moves[n];
                assert!((mid - p.0).abs() <= c.cfg.icon * d.items[n].zoom.x / 2.0 + gap(c.cfg.icon), "{n}");
                assert!(d.items.iter().all(|i| i.zoom.x <= d.items[n].zoom.x + 0.08), "en buyuk olan farenin altindaki");
            }
        }
        assert_eq!(last, d.items.len() - 1);
        let (lo, hi) = wide.iter().fold((f32::MAX, 0.0f32), |a, w| (a.0.min(*w), a.1.max(*w)));
        assert!(hi - lo < 2.0, "ortada gezerken kenarlar oynamaz: {lo} {hi}");
    }

    /// Buyuyen simge komsularini iter, birbirlerinin ustune binmezler.
    #[test]
    fn buyutme_komsulari_iter() {
        let mut c = ctx();
        c.cfg.zoom = 2.0;
        let mut d = Dock::new(&c);
        settled(&c, &mut d);
        let at = mid(&c, &d, "b");
        d.hover(&c, Some(local(&c, &d, at)));
        settled(&c, &mut d);
        let (moves, l, r) = d.spread(&c);
        let n = d.items.iter().position(|i| i.id == Id::App("b".into())).unwrap();
        assert!(d.items[n].zoom.x > 1.95 && l > 5.0 && l == r, "{moves:?}");
        let half = |i: &Item| c.cfg.icon * i.zoom.x / 2.0;
        for k in 1..d.items.len() {
            let (a, b) = (&d.items[k - 1], &d.items[k]);
            assert!(b.x.x + moves[k] - half(b) > a.x.x + moves[k - 1] + half(a), "{k} ust uste");
        }
        assert!(moves[0] < 0.0 && *moves.last().unwrap() > 0.0);
        d.hover(&c, None);
        settled(&c, &mut d);
        assert!(d.spread(&c).0.iter().all(|m| m.abs() < 0.01), "fare gidince eski yerine doner");
    }

    /// Simgenin ortasi, ekrana gore
    fn mid(c: &Ctx, d: &Dock, k: &str) -> (f32, f32) {
        let i = d.items.iter().find(|i| i.id == Id::App(k.into())).unwrap();
        let (b, r) = (d.bounds(c), d.panel(c));
        (b.x + r.x + i.x.target + c.cfg.icon / 2.0, b.y + r.y + head(c.cfg.icon) + c.cfg.icon / 2.0)
    }
    fn local(c: &Ctx, d: &Dock, p: (f32, f32)) -> (f32, f32) {
        let b = d.bounds(c);
        (p.0 - b.x, p.1 - b.y)
    }
    /// `k` simgesini tutup yavasca `to` noktasina goturur ve birakir.
    fn carry(c: &Ctx, d: &mut Dock, k: &str, to: (f32, f32)) -> Option<Action> {
        settled(c, d);
        let from = mid(c, d, k);
        d.press(c, local(c, d, from));
        for n in 0..=40 {
            let t = n as f32 / 40.0;
            let p = local(c, d, (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
            d.hover(c, Some(p));
            d.drag(c, p);
            d.tick(c, 1.0 / 60.0);
        }
        let p = local(c, d, to);
        d.click(c, p, Button::Left)
    }
    fn placed(a: Option<Action>) -> (String, Spot) {
        match a {
            Some(Action::DockPlace(k, s)) => (k, s),
            Some(Action::App(k)) => panic!("tiklama sayildi: {k}"),
            _ => panic!("bir sey olmadi"),
        }
    }
    fn pin(k: &str) -> Spot {
        Spot::Pin(Some(k.into()))
    }

    #[test]
    fn suruklenen_simge_yer_degistirir() {
        let c = ctx();
        let mut d = Dock::new(&c);
        let at = |d: &Dock, k: &str| mid(&c, d, k);
        let to = at(&d, "c");
        assert_eq!(placed(carry(&c, &mut d, "a", (to.0 + 4.0, to.1))), ("a".into(), Spot::Pin(None)));
        let to = at(&d, "a");
        assert_eq!(placed(carry(&c, &mut d, "c", to)), ("c".into(), pin("a")));
        let to = at(&d, "b");
        assert_eq!(placed(carry(&c, &mut d, "a", to)), ("a".into(), pin("c")));
        // Sabit simge acik uygulamalarin arasina karismaz.
        let to = at(&d, "y");
        assert_eq!(placed(carry(&c, &mut d, "b", to)), ("b".into(), Spot::Pin(None)));
        // En sola cekilen basa gecer, Baslat dugmesini yerinden etmez.
        assert_eq!(placed(carry(&c, &mut d, "c", (0.0, to.1))), ("c".into(), pin("a")));
        assert!(d.items[0].id == Id::Start && d.items[1].id == Id::Search);
    }

    #[test]
    fn acik_uygulama_surukleyerek_sabitlenir() {
        let c = ctx();
        let mut d = Dock::new(&c);
        let at = |d: &Dock, k: &str| mid(&c, d, k);
        let to = at(&d, "b");
        assert_eq!(placed(carry(&c, &mut d, "x", to)), ("x".into(), pin("b")));
        let to = at(&d, "c");
        assert_eq!(placed(carry(&c, &mut d, "x", (to.0 + 0.7 * c.cfg.icon, to.1))), ("x".into(), Spot::Pin(None)));
        let to = at(&d, "y");
        assert_eq!(placed(carry(&c, &mut d, "x", (to.0 + 3.0, to.1))), ("x".into(), Spot::Rest(None)));
        // Tek basina acilamayan pencere sabitlenemez.
        let to = at(&d, "a");
        assert_eq!(placed(carry(&c, &mut d, "y", to)), ("y".into(), Spot::Rest(Some("x".into()))));
    }

    #[test]
    fn disari_cekilen_sabit_kaldirilir() {
        let c = ctx();
        let mut d = Dock::new(&c);
        let from = mid(&c, &d, "b");
        assert_eq!(placed(carry(&c, &mut d, "b", (from.0, from.1 - 90.0))), ("b".into(), Spot::Off));
        // Biraz yukari kaymak kaldirmaya yetmez.
        assert_eq!(placed(carry(&c, &mut d, "b", (from.0, from.1 - 25.0))), ("b".into(), pin("c")));
        assert!(carry(&c, &mut d, "x", (400.0, 200.0)).is_none());
        settled(&c, &mut d);
        assert!(d.items.iter().all(|i| i.lift.x == 0.0) && d.bounds(&c).h < 200.0);
    }

    #[test]
    fn kisa_basis_tiklamadir() {
        let c = ctx();
        let mut d = Dock::new(&c);
        let p = |d: &Dock, k: &str, x: f32| local(&c, d, (mid(&c, d, k).0 + x, mid(&c, d, k).1));
        d.press(&c, p(&d, "a", 0.0));
        d.drag(&c, p(&d, "a", 3.0));
        assert!(!d.moved() && matches!(d.click(&c, p(&d, "a", 3.0), Button::Left), Some(Action::App(k)) if k == "a"));
        // Basilan ile birakilan yer farkliysa pencere katmani tiklama saymaz.
        assert_ne!(d.under(&c, p(&d, "a", 0.0)), d.under(&c, p(&d, "b", 0.0)));
        assert_eq!(d.under(&c, p(&d, "a", 0.0)), d.under(&c, p(&d, "a", 9.0)));
        // Yarida kesilen surukleme iz birakmaz.
        d.press(&c, p(&d, "a", 0.0));
        d.drag(&c, p(&d, "a", 60.0));
        assert!(d.moved());
        d.cancel(&c);
        assert!(!d.moved() && d.items[2].id == Id::App("a".into()));
        assert!(matches!(d.click(&c, p(&d, "a", 0.0), Button::Left), Some(Action::App(k)) if k == "a"));
    }

    #[test]
    fn suruklerken_kapanan_uygulama_elde_kalmaz() {
        let mut c = ctx();
        let mut d = Dock::new(&c);
        let p = |c: &Ctx, d: &Dock, x: f32| local(c, d, (mid(c, d, "x").0 + x, mid(c, d, "x").1));
        d.press(&c, p(&c, &d, 0.0));
        d.drag(&c, p(&c, &d, 30.0));
        assert!(d.moved());
        c.state.apps.retain(|a| a.key != "x");
        d.changed(&c);
        assert!(!d.moved() && d.drag(&c, (300.0, 50.0)).is_none() && d.click(&c, (300.0, 50.0), Button::Left).is_none());
    }

    #[test]
    fn cok_uygulama_ekrana_sigar() {
        let mut c = ctx();
        assert_eq!(Dock::new(&c).shrink(&c), 1.0);
        for n in 0..60 {
            let mut a = c.state.apps[3].clone();
            a.key = format!("n{n}");
            c.state.apps.push(a);
        }
        for low in [false, true] {
            c.low = low;
            let d = Dock::new(&c);
            let k = d.shrink(&c);
            assert!(k < 1.0 && d.wide() * k <= room(&c) + 1.0 && width(&c) <= room(&c), "{k}");
        }
    }

    #[test]
    fn dosya_uygulamayla_acilir_program_sabitlenir() {
        let mut c = ctx();
        let mut d = Dock::new(&c);
        let doc = vec!["C:\\rapor.txt".to_string()];
        let over = |c: &Ctx, d: &mut Dock, k: &str| {
            let p = local(c, d, mid(c, d, k));
            d.hover(c, Some(p));
            p
        };
        c.state.carry = doc.clone();
        let p = over(&c, &mut d, "a");
        assert!(d.wants_files(&c) && d.tip_text == "a ile aç");
        assert!(matches!(d.drop_files(&c, p, doc.clone()), Some(Action::OpenWith(t, _)) if t == "a.exe"));
        let p = over(&c, &mut d, "y");
        assert!(!d.wants_files(&c) && d.drop_files(&c, p, doc).is_none());
        c.state.carry = vec!["C:\\Oyun.LNK".into()];
        let p = over(&c, &mut d, "b");
        assert!(d.wants_files(&c) && d.tip_text == "Dock'a sabitle");
        let next = |a| if let Some(Action::PinFiles(_, n)) = a { n } else { panic!() };
        assert_eq!(next(d.drop_files(&c, (p.0 - 9.0, p.1), c.state.carry.clone())), Some("b".into()));
        // Son ayracin ustu: acik uygulamalarla cop kutusunun arasi
        let end = d.panel(&c).x + d.seps.last().unwrap();
        assert_eq!(next(d.drop_files(&c, (end, p.1), c.state.carry.clone())), None);
    }
}
