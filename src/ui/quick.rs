//! Hizli ayarlar: parlaklik, karanlik mod, ekran goruntusu, kilit ve guc. Ses kendi panelinde.

use super::{corner, mark, panel_glass, squeeze, Button, Confirm, Key, Spot, Surface, PAD};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Net, Panel, Power};
use crate::text::Weight;

const W: f32 = 340.0;
const IN: f32 = 14.0;
const TILE: f32 = 50.0;
const SLIDE: f32 = 40.0;
const POWER: f32 = 44.0;
pub const RED: Rgba = Rgba(255, 105, 115, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Dark,
    Wifi,
    Bluetooth,
    Shot,
    Themes,
    Game,
    Read,
    Widgets,
    Walls,
    Awake,
    Ask,
    Clips,
    Settings,
    Color,
    Notes,
    Bright(f32),
    Pow(Power),
}

pub struct Quick {
    mouse: Option<(f32, f32)>,
    /// Parlaklik surukleniyor
    grab: bool,
    confirm: Confirm<Power>,
}

pub const POWERS: [(Power, Icon, &str); 4] = [
    (Power::Lock, Icon::Lock, "Kilitle"),
    (Power::Sleep, Icon::Sleep, "Uyut"),
    (Power::Restart, Icon::Restart, "Yeniden başlat"),
    (Power::Off, Icon::Power, "Kapat"),
];

impl Quick {
    pub fn new(_: &Ctx) -> Self {
        Self { mouse: None, grab: false, confirm: Confirm::new() }
    }
    /// Gorunen dugmeler. Bilgisayarda olmayan Wi-Fi ve Bluetooth hic gosterilmez.
    fn tiles(ctx: &Ctx) -> Vec<Hit> {
        let r = ctx.state.radios;
        let all = [
            (true, Hit::Dark), (r.wifi, Hit::Wifi), (r.bluetooth, Hit::Bluetooth), (true, Hit::Shot), (true, Hit::Read), (true, Hit::Ask), (true, Hit::Clips), (true, Hit::Color),
            (true, Hit::Awake), (true, Hit::Themes), (true, Hit::Walls), (true, Hit::Widgets), (true, Hit::Notes), (true, Hit::Game), (true, Hit::Settings),
        ];
        all.into_iter().filter(|t| t.0).map(|t| t.1).collect()
    }
    /// Dugmelerin altinin panelin ustune uzakligi
    fn grid(ctx: &Ctx) -> f32 {
        IN + Self::tiles(ctx).len().div_ceil(2) as f32 * (TILE + 10.0)
    }
    fn height(ctx: &Ctx) -> f32 {
        let slides = ctx.state.brightness.is_some() as u8 as f32;
        Self::grid(ctx) + IN - 10.0 + slides * (SLIDE + 10.0) + 12.0 + POWER + 16.0
    }
    fn panel(&self, ctx: &Ctx) -> Rect {
        Rect::new(PAD, 6.0, W, Self::height(ctx))
    }
    fn tile(r: Rect, n: usize, count: usize) -> Rect {
        let w = (W - 2.0 * IN - 10.0) / 2.0;
        let (col, row) = ((n % 2) as f32, (n / 2) as f32);
        // Tek kalan son dugme satiri doldurur.
        let wide = if n + 1 == count && n % 2 == 0 { W - 2.0 * IN } else { w };
        Rect::new(r.x + IN + col * (w + 10.0), r.y + IN + row * (TILE + 10.0), wide, TILE)
    }
    fn slider(ctx: &Ctx, r: Rect) -> Rect {
        let y = r.y + Self::grid(ctx);
        Rect::new(r.x + IN, y, W - 2.0 * IN, SLIDE)
    }
    fn power(r: Rect, n: usize) -> Rect {
        let w = (W - 2.0 * IN - 30.0) / 4.0;
        Rect::new(r.x + IN + n as f32 * (w + 10.0), r.y + r.h - POWER - IN - 16.0, w, POWER)
    }
    fn hit(&self, ctx: &Ctx, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel(ctx);
        let tiles = Self::tiles(ctx);
        if let Some(n) = (0..tiles.len()).find(|n| Self::tile(r, *n, tiles.len()).has(p)) {
            return Some(tiles[n]);
        }
        if ctx.state.brightness.is_some() && Self::slider(ctx, r).has(p) {
            return Some(Hit::Bright(value(Self::slider(ctx, r), p.0)));
        }
        (0..4).find(|n| Self::power(r, *n).has(p)).map(|n| Hit::Pow(POWERS[n].0))
    }
}

impl Surface for Quick {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        corner(ctx, w, Self::height(ctx) + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        true
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::ClosePanel)
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, Self::height(ctx) + 30.0)
    }
    fn under(&self, ctx: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(ctx, p))
    }
    fn spots(&self, ctx: &Ctx) -> Vec<Spot> {
        let r = self.panel(ctx);
        let mut v: Vec<Spot> = {
            let all = Self::tiles(ctx).len();
            (0..all).map(|n| Spot::button(Self::tile(r, n, all))).collect()
        };
        v.extend(ctx.state.brightness.map(|_| Spot::slide(Self::slider(ctx, r))));
        v.extend((0..4).map(|n| Spot::button(Self::power(r, n))));
        v
    }
    fn press(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = matches!(self.hit(ctx, p), Some(Hit::Bright(_)));
        self.drag(ctx, p)
    }
    fn moved(&mut self) -> bool {
        self.grab
    }
    fn cancel(&mut self, _: &Ctx) {
        self.grab = false;
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab.then(|| Action::SetBrightness(value(Self::slider(ctx, self.panel(ctx)), p.0)))
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if std::mem::take(&mut self.grab) || b != Button::Left {
            return None;
        }
        let h = self.hit(ctx, p);
        if !matches!(h, Some(Hit::Pow(_))) {
            self.confirm.clear();
        }
        Some(match h? {
            Hit::Dark => Action::ToggleDark,
            Hit::Wifi => Action::Open("ms-settings:network-wifi".into()),
            Hit::Bluetooth => Action::Open("ms-settings:bluetooth".into()),
            Hit::Shot => Action::Screenshot,
            Hit::Themes => Action::Panel(Panel::Themes),
            Hit::Widgets => Action::Panel(Panel::Widgets),
            Hit::Notes => Action::ToggleNotes,
            Hit::Walls => Action::Panel(Panel::Walls),
            Hit::Awake => Action::ToggleAwake,
            Hit::Game => Action::ToggleGame,
            Hit::Ask => Action::Panel(Panel::Ask),
            Hit::Clips => Action::Panel(Panel::Clips),
            Hit::Settings => Action::Panel(Panel::Settings),
            Hit::Color => Action::PickColor,
            Hit::Read => Action::ReadScreen,
            Hit::Bright(_) => return None,
            // Kapatma ve yeniden baslatma yanlislikla basilmasin diye iki tiklama ister.
            Hit::Pow(k @ (Power::Off | Power::Restart)) if !self.confirm.ask(k) => return None,
            Hit::Pow(k) => Action::Power(k),
        })
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        let b = ctx.state.brightness.filter(|_| Self::slider(ctx, self.panel(ctx)).has(p))?;
        Some(Action::SetBrightness((b + steps as f32 * 0.02).clamp(0.0, 1.0)))
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel(ctx);
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(|p| self.hit(ctx, p));
        {
            c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
            let widgets = match s.board.items.len() {
                0 => "Kapalı".to_string(),
                n => format!("{n} tane"),
            };
            let clips = match s.clips.len() {
                _ if !ctx.cfg.clips => "Kapalı".to_string(),
                0 => "Boş".to_string(),
                n => format!("{n} kayıt"),
            };
            let wall = match (&ctx.cfg.video, &ctx.cfg.scene) {
                (v, _) if !v.is_empty() => "Hareketli",
                (_, s) if !s.is_empty() => s.as_str(),
                _ => "Kendi resmin",
            };
            let tiles = [
                (Icon::Moon, "Karanlık mod", if s.dark { "Açık" } else { "Kapalı" }, s.dark, Hit::Dark),
                (Icon::Wifi, "Wi-Fi", if s.net == Net::Wifi { "Bağlı" } else { "Windows ayarı" }, false, Hit::Wifi),
                (Icon::Headphones, "Bluetooth", "Windows ayarı", false, Hit::Bluetooth),
                (Icon::Shot, "Ekran görüntüsü", "Alan seç", false, Hit::Shot),
                (Icon::Scan, "Yazı kopyala", "Ekrandan seç", false, Hit::Read),
                (Icon::Sparkle, "Yapay zeka", "Sor, ekranı göster", false, Hit::Ask),
                (Icon::Clipboard, "Pano geçmişi", &clips, false, Hit::Clips),
                (Icon::Picker, "Renk al", "Ekrandan seç", false, Hit::Color),
                (Icon::Coffee, "Uyanık kal", if s.awake { "Ekran kapanmaz" } else { "Kapalı" }, s.awake, Hit::Awake),
                (Icon::Palette, "Temalar", crate::theme::current(&ctx.cfg), false, Hit::Themes),
                (Icon::Image, "Arka plan", wall, false, Hit::Walls),
                (Icon::Widgets, "Widget'lar", &widgets, !s.board.items.is_empty(), Hit::Widgets),
                (Icon::Notes, "Yapılacaklar", if s.notes.open { "Açık" } else { "Kapalı" }, s.notes.open, Hit::Notes),
                (Icon::Gamepad, "Oyun modu", if s.game { "Açık" } else if ctx.cfg.auto_game { "Kendiliğinden" } else { "Kapalı" }, s.game, Hit::Game),
                (Icon::Gear, "Ayarlar", "Hepsi burada", false, Hit::Settings),
            ];
            let shown = Self::tiles(ctx);
            for (icon, name, sub, on, h) in tiles {
                let Some(n) = shown.iter().position(|t| *t == h) else { continue };
                let q = Self::tile(r, n, shown.len());
                c.fill(q, 16.0, WHITE.a(if hot == Some(h) { 0.14 } else { 0.08 }));
                let k = (q.x + 25.0, q.cy());
                c.fill(Rect::new(k.0 - 15.0, k.1 - 15.0, 30.0, 30.0), 15.0, if on { accent } else { WHITE.a(0.12) });
                c.icon(icon, k, 16.0, if on { Rgba(20, 16, 30, 1.0) } else { WHITE.a(0.9) });
                c.label_fit(name, q.x + 48.0, q.cy() - 8.0, 12.5, Weight::SemiBold, WHITE, q.w - 54.0);
                c.label_fit(sub, q.x + 48.0, q.cy() + 9.0, 11.0, Weight::Medium, WHITE.a(0.6), q.w - 54.0);
            }
            if let Some(b) = s.brightness {
                slider(c, Self::slider(ctx, r), Icon::Sun, "Parlaklık", b, WHITE.a(0.85));
            }
            let mut hint = None;
            for (n, (p, icon, name)) in POWERS.into_iter().enumerate() {
                let q = Self::power(r, n);
                let sure = self.confirm.waits(&p);
                let over = hot == Some(Hit::Pow(p));
                c.fill(q, 14.0, if sure { RED.a(0.85) } else { WHITE.a(if over { 0.15 } else { 0.08 }) });
                c.icon(icon, (q.cx(), q.cy()), 17.0, WHITE.a(0.94));
                if over && hint.is_none() {
                    hint = Some(name.to_string());
                }
                if sure {
                    hint = Some(format!("{name}: emin misin? Bir daha bas."));
                }
            }
            if let Some(t) = hint {
                let l = c.text.line(&t, 11.5 * c.s, Weight::SemiBold);
                c.draw(&l, r.cx() - l.width / c.s / 2.0, r.y + r.h - 15.0, WHITE.a(0.72));
            }
        }
    }
}

/// Farenin kaydirici uzerindeki yeri, 0..1.
pub fn value(q: Rect, x: f32) -> f32 {
    // Kenarlara rahat ulasilsin diye uclar biraz icerde.
    ((x - q.x - 8.0) / (q.w - 16.0)).clamp(0.0, 1.0)
}

pub fn slider(c: &mut Canvas, q: Rect, icon: Icon, name: &str, v: f32, col: Rgba) {
    c.fill(q, 14.0, WHITE.a(0.08));
    let w = 8.0 + (q.w - 16.0) * v + 8.0;
    // Cok kisa dolgu yuvarlak koseye sigmaz; en az kose kadar olsun.
    c.fill(Rect::new(q.x, q.y, w.max(28.0), q.h), 14.0, col);
    let dark = Rgba(20, 16, 30, 0.9);
    c.icon(icon, (q.x + 20.0, q.cy()), 17.0, if w > 36.0 { dark } else { WHITE.a(0.9) });
    if !name.is_empty() {
        c.label(name, q.x + 38.0, q.cy(), 12.5, Weight::SemiBold, if w > 116.0 { dark } else { WHITE.a(0.9) });
    }
    let l = c.text.line_tabular(&format!("%{:.0}", v * 100.0), 12.5 * c.s, Weight::Bold);
    let x = q.x + q.w - 14.0 - l.width / c.s;
    c.draw(&l, x, q.cy(), if w > q.w - 10.0 { dark } else { WHITE.a(0.9) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn olmayan_donanim_gosterilmez() {
        let mut c = Ctx::empty((1920.0, 1080.0));
        let q = Quick::new(&c);
        let hits = |c: &Ctx| -> Vec<Hit> {
            let r = q.panel(c);
            let n = Quick::tiles(c).len();
            (0..n).filter_map(|i| q.hit(c, (Quick::tile(r, i, n).cx(), Quick::tile(r, i, n).cy()))).collect()
        };
        let none = hits(&c);
        assert!(!none.contains(&Hit::Wifi) && !none.contains(&Hit::Bluetooth) && none.len() == 13);
        let last = Quick::tile(q.panel(&c), 12, 13);
        assert_eq!(last.w, W - 2.0 * IN, "tek kalan dugme satiri doldurur");
        c.state.radios.wifi = true;
        assert!(hits(&c).contains(&Hit::Wifi) && !hits(&c).contains(&Hit::Bluetooth));
        c.state.radios.bluetooth = true;
        assert_eq!(hits(&c).len(), 15);
    }
}
