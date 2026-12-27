//! Ekrandaki parcalar. Yeni bir parca eklemek icin:
//!   1. `Surface` arayuzunu uygulayan bir dosya yaz (ornek: bar.rs),
//!   2. `all()` listesine ekle.
//! Pencere, cizim dongusu, fare ve DPI isleri kendiliginden halledilir.

pub mod bar;
pub mod calendar;
pub mod dock;
pub mod island;
pub mod launcher;
pub mod mixer;
pub mod notes;
pub mod peek;
pub mod quick;
pub mod start;
pub mod system;
pub mod themes;

use crate::anim::Spring;
use crate::gfx::{Canvas, Glass, Rect, Rgba};
use crate::state::{Action, Ctx, Panel};
use crate::text::Weight;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Back,
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
}

pub trait Surface {
    /// Pencerenin ekrandaki yeri (mantiksal birim). Icerigin alabilecegi en buyuk alan;
    /// bos yerler saydamdir ve tiklamayi alttaki pencereye gecirir.
    fn bounds(&self, ctx: &Ctx) -> Rect;
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas);
    /// Veri degisti. Yeniden cizmek gerekiyorsa true.
    fn changed(&mut self, ctx: &Ctx) -> bool;
    /// Animasyonu ilerlet. Hareket surdukce true; false donunce cizim durur.
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool;
    /// Fare konumu; None = fare ayrildi. Yeniden cizmek gerekiyorsa true.
    fn hover(&mut self, ctx: &Ctx, p: Option<(f32, f32)>) -> bool;
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action>;
    fn wheel(&mut self, _ctx: &Ctx, _p: (f32, f32), _steps: i32) -> Option<Action> {
        None
    }
    /// Sol tus basili: basildigi an ve surukledikce cagrilir (kaydiricilar icin).
    fn drag(&mut self, _ctx: &Ctx, _p: (f32, f32)) -> Option<Action> {
        None
    }
    /// Surukleme pencereyi yerinden oynatti mi?
    fn moved(&mut self) -> bool {
        false
    }
    /// Klavye odagi geldi ya da gitti.
    fn focus(&mut self, _ctx: &Ctx, _on: bool) -> Option<Action> {
        None
    }
    fn key(&mut self, _ctx: &Ctx, _k: Key) -> Option<Action> {
        None
    }
    /// Klavye odagi alabilen, istenirse digerlerinin altinda kalabilen pencere mi?
    /// None = her zaman ustte duran, odak calmayan parca (dock gibi).
    fn floating(&self, _ctx: &Ctx) -> Option<bool> {
        None
    }
    /// Sarki calarken ya da sayac sayarken saniyede bir yeniden cizilsin mi?
    fn each_second(&self) -> bool {
        false
    }
    /// Kullanici su an bu parcayla ilgileniyor mu? Ilgileniyorsa haber kaybolmaz.
    fn held(&self) -> bool {
        false
    }
    /// Simge gibi, cizmek icin eksik olan bir sey var mi? Uygulama listesi gelince sorulur.
    fn needs(&mut self, _ctx: &Ctx) -> Option<Action> {
        None
    }
    /// Her ekranda bir tane mi durur? Digerleri tektir ve ekran degistirir.
    fn each_screen(&self) -> bool {
        false
    }
    /// Haberler bu parcada mi gorunur? Oyleyse haber gelince cekilmis olsa da cikar.
    fn shows_news(&self) -> bool {
        false
    }
    /// Uzerine dosya birakilabilir mi?
    fn takes_files(&self) -> bool {
        false
    }
    /// Fare hangi uygulamanin ustunde: Some((anahtar, ekrandaki x)). Pencere onizlemesi bununla
    /// acilir. Distaki None: bu parcanin onizlemeyle ilgisi yok.
    fn over_app(&self, _ctx: &Ctx) -> Option<Option<(String, f32)>> {
        None
    }
    /// Windows'un canli pencere goruntusu koyacagi yerler: (pencere, ekrandaki yer, gorunurluk).
    fn holes(&self) -> &[(isize, Rect, f32)] {
        &[]
    }
}

/// Yaziyi ortalayarak yazar.
pub fn center(c: &mut Canvas, s: &str, cx: f32, cy: f32, size: f32, w: Weight, col: Rgba) {
    let l = c.text.line(s, size * c.s, w);
    let x = cx - l.width / c.s / 2.0;
    c.draw(&l, x, cy, col);
}

pub const TOP: f32 = 8.0;
pub const PILL: f32 = 36.0;
/// Golge icin pencere kenarinda birakilan bosluk.
pub const PAD: f32 = 16.0;

/// Ana ekrandaki parcalar.
pub fn all(ctx: &Ctx) -> Vec<Box<dyn Surface>> {
    let mut v = every(ctx);
    if ctx.cfg.bar {
        v.push(Box::new(bar::Active::new()));
    }
    if ctx.state.notes.open {
        v.push(Box::new(notes::NoteBox::new(ctx)));
    }
    if ctx.cfg.island {
        v.push(Box::new(island::Island::new(ctx)));
    }
    v
}

/// Her ekranda duran parcalar: dock ve durum cubugu.
pub fn every(ctx: &Ctx) -> Vec<Box<dyn Surface>> {
    let mut v: Vec<Box<dyn Surface>> = Vec::new();
    if ctx.cfg.dock {
        v.push(Box::new(dock::Dock::new(ctx)));
    }
    if ctx.cfg.bar {
        v.push(Box::new(bar::Status::new()));
    }
    v
}

/// Panel penceresinde icerigin altinda golge icin kalan bosluk.
const UNDER: f32 = 24.0;
/// Alttan acilan panelle dock seridi arasi; golge cubuktaki dugmelerin ustune binmesin.
const LIFT: f32 = 8.0;

/// Durum cubugundan acilan panelin yeri: cubuk ustteyse altina, alttaysa ustune.
/// `h` pencerenin boyudur: 6 ust bosluk, icerik, `UNDER`.
pub fn corner(ctx: &Ctx, w: f32, h: f32) -> Rect {
    let y = if ctx.low {
        (ctx.screen.1 - reserved_bottom(ctx) - LIFT - (h - UNDER)).max(0.0)
    } else {
        TOP + PILL + 2.0
    };
    Rect::new(ctx.screen.0 - w + PAD - 12.0, y, w, h)
}

pub fn panel(which: Panel, ctx: &Ctx) -> Box<dyn Surface> {
    match which {
        Panel::System => Box::new(system::System::new(ctx)),
        Panel::Quick => Box::new(quick::Quick::new(ctx)),
        Panel::Launcher => Box::new(launcher::Launcher::new(ctx)),
        Panel::Start => Box::new(start::Start::new(ctx)),
        Panel::Calendar => Box::new(calendar::Calendar::new(ctx)),
        Panel::Themes => Box::new(themes::Themes::new(ctx)),
        Panel::Mixer => Box::new(mixer::Mixer::new(ctx)),
    }
}

/// Acilir panellerin ortak gorunup kaybolma hareketi.
pub struct Appear {
    t: Spring,
    /// Ne kadar uzaktan suzulur; eksi = yukaridan, arti = asagidan.
    from: f32,
}

impl Appear {
    pub fn new(from: f32) -> Self {
        // Uzaktan gelen parca biraz daha agir ve hafif sekerek yerlesir.
        let (time, bounce) = if from.abs() > 20.0 { (0.5, 0.22) } else { (0.28, 0.16) };
        let mut t = Spring::new(0.0, time, bounce);
        t.to(1.0);
        Self { t, from }
    }
    pub fn close(&mut self) {
        self.t = Spring::new(self.t.x.min(1.0), 0.15, 0.0);
        self.t.to(0.0);
    }
    pub fn closing(&self) -> bool {
        self.t.target == 0.0
    }
    pub fn closed(&self) -> bool {
        self.closing() && self.t.x < 0.02
    }
    pub fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.t.step(dt * ctx.cfg.speed)
    }
    pub fn alpha(&self) -> f32 {
        self.t.x.clamp(0.0, 1.0)
    }
    pub fn from(&self) -> f32 {
        self.from
    }
    pub fn slide(&self) -> f32 {
        (1.0 - self.t.x) * self.from
    }
}

pub fn panel_glass(ctx: &Ctx) -> Glass {
    let mut g = ctx.glass();
    // Paneller baska pencerelerin ustune acilir; yazi okunsun diye daha dolgun.
    g.tint.3 = (g.tint.3 + 0.2).min(0.94);
    // Not kutusu acikken panel onun ustune gelir; yazilari icinden gorunmesin.
    // Alttaki cubuktan acilan panel de hep bir uygulamanin ustune gelir.
    g.clear *= if ctx.state.notes.open { 0.0 } else if ctx.low { 0.1 } else { 0.3 };
    g
}

/// Ustte ayrilacak yukseklik (mantiksal).
pub fn reserved_top(ctx: &Ctx) -> f32 {
    if ctx.cfg.bar || ctx.cfg.island { TOP + PILL + 6.0 } else { 0.0 }
}

pub fn reserved_bottom(ctx: &Ctx) -> f32 {
    if ctx.cfg.dock { dock::height(ctx) + dock::MARGIN + 6.0 } else { 0.0 }
}
