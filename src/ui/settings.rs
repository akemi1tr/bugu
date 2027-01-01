//! Ayar paneli: ayar dosyasini acmadan her sey buradan degisir.
//! Yeni ayar eklemek icin ilgili sekmenin listesine bir satir yeter.

use super::{center, corner, mark, panel_glass, squeeze, Button, Key, Spot, Surface, PAD};
use crate::config::Config;
use crate::gfx::{BLACK, Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel};
use crate::text::Weight;

const W: f32 = 420.0;
const IN: f32 = 14.0;
const HEAD: f32 = 42.0;
const TABS: f32 = 40.0;
const ROW: f32 = 46.0;
/// En kalabalik sekmenin satir sayisi; panel sekme degisince boy degistirmesin.
const ROWS: f32 = 13.0;
const H: f32 = HEAD + TABS + ROWS * ROW + 12.0;
/// Cam sekmesinin sirasi
const GLASS: usize = 1;
const DARK: Rgba = Rgba(20, 16, 30, 1.0);

/// Bir dugmenin actigi yer
#[derive(Clone, Copy)]
enum To {
    Panel(Panel),
    Open(&'static str),
    File,
    Bin,
}

enum Item {
    /// Ac/kapa: ad, aciklama, okuma, yazma
    Flag(&'static str, &'static str, fn(&Config) -> bool, fn(&mut Config, bool)),
    /// Kaydirici: ad, en az, en cok, birim, okuma, yazma
    Slide(&'static str, f32, f32, &'static str, fn(&Config) -> f32, fn(&mut Config, f32)),
    Go(Icon, &'static str, &'static str, To),
    /// Bir listeden secim; tikladikca sonrakine gecer
    Pick(&'static str, &'static str, &'static [(&'static str, &'static str)], fn(&Config) -> usize, fn(&mut Config, usize)),
    /// Windows ile baslat; ayar dosyasinda degil kayit defterindedir
    Boot,
}

const TAB: [(&str, &[Item]); 5] = [
    ("Görünüm", &[
        Item::Pick("Dil", "Buğu'nun dili", &crate::lang::LANGS, |c| c.lang, |c, v| c.lang = v),
        Item::Slide("Simge boyutu", 20.0, 64.0, "", |c| c.icon, |c, v| c.icon = v),
        Item::Slide("Simge büyümesi", 100.0, 220.0, "%", |c| c.zoom * 100.0, |c, v| c.zoom = v / 100.0),
        Item::Flag("Yazı arkaya uysun", "Arkası parlaksa yazı ve simgeler koyulaşır", |c| c.adapt, |c, v| c.adapt = v),
        Item::Flag("Simgeler yuvarlak karede", "macOS'taki gibi hepsi aynı biçimde", |c| c.plates, |c, v| c.plates = v),
        Item::Flag("Cin lambası efekti", "Küçülen pencere dock'taki simgesine akar", |c| c.genie, |c, v| c.genie = v),
        Item::Slide("Animasyon hızı", 50.0, 250.0, "%", |c| c.speed * 100.0, |c, v| c.speed = v / 100.0),
        Item::Go(Icon::Click, "Dock stili ve fare oku", "Neon, adalar, baloncuk; ok rengi ve boyu", To::Panel(Panel::Style)),
        Item::Go(Icon::Palette, "Temalar ve süsler", "Renkler, ada biçimi, mevsim süsü", To::Panel(Panel::Themes)),
        Item::Go(Icon::Image, "Arka planlar", "Sahneler, galeri, video", To::Panel(Panel::Walls)),
    ]),
    ("Cam", &[
        Item::Flag("Canlı arka plan", "Arkada oynayan, camın içinde de oynar", |c| c.live, |c, v| c.live = v),
        Item::Slide("Saydamlık", 0.0, 90.0, "%", |c| c.clear * 100.0, |c, v| c.clear = v / 100.0),
        Item::Slide("Kırılma", 0.0, 100.0, "%", |c| c.lens * 100.0, |c, v| c.lens = v / 100.0),
        Item::Slide("Kenar kalınlığı", 4.0, 40.0, "", |c| c.bezel, |c, v| c.bezel = v),
        Item::Slide("Bulanıklık", 0.0, 100.0, "%", |c| c.blur * 100.0, |c, v| c.blur = v / 100.0),
        Item::Slide("Renk ayrışması", 0.0, 100.0, "%", |c| c.split * 100.0, |c, v| c.split = v / 100.0),
        Item::Slide("Işık yansıması", 0.0, 100.0, "%", |c| c.shine * 100.0, |c, v| c.shine = v / 100.0),
        Item::Slide("Tema rengi", 0.0, 100.0, "%", |c| c.color * 100.0, |c, v| c.color = v / 100.0),
        Item::Slide("Koyuluk", 0.0, 100.0, "%", |c| c.tint.3 * 100.0, |c, v| c.tint.3 = v / 100.0),
        Item::Slide("Köşe yuvarlaklığı", 0.0, 40.0, "", |c| c.radius, |c, v| c.radius = v),
        Item::Slide("Gölge", 0.0, 200.0, "%", |c| c.shadow * 100.0, |c, v| c.shadow = v / 100.0),
    ]),
    ("Parçalar", &[
        Item::Flag("Dock", "Alttaki uygulama çubuğu", |c| c.dock, |c, v| c.dock = v),
        Item::Flag("Çöp kutusu", "Dock'un sonunda; dosyayı üstüne bırak", |c| c.bin, |c, v| c.bin = v),
        Item::Flag("Ada", "Üstteki dinamik ada", |c| c.island, |c, v| c.island = v),
        Item::Flag("Ada her ekranda", "Kapalıysa yalnızca ana ekranda durur", |c| c.islands, |c, v| c.islands = v),
        Item::Flag("Sağ alt köşe masaüstü", "Tıkla: pencereler iner, bir daha: gelir", |c| c.desk_corner, |c, v| c.desk_corner = v),
        Item::Flag("Üst bar", "Saat, ses, hava ve düğmeler", |c| c.bar, |c, v| c.bar = v),
        Item::Flag("Canlı ada", "Göz kırpar, selam verir", |c| c.face, |c, v| c.face = v),
        Item::Flag("Süsler canlı olsun", "Işıklar yanıp söner, kar yağar", |c| c.flurry, |c, v| c.flurry = v),
        Item::Flag("Dock'ta penguen", "Karla oynar, tıklayınca sevinir", |c| c.pal, |c, v| c.pal = v),
        Item::Flag("Pencere önizlemesi", "Dock simgesinde bekleyince", |c| c.peek, |c, v| c.peek = v),
        Item::Pick("Arka plan değişsin", "Favorilerinden ya da sahnelerden", &crate::config::TURNS, |c| c.turn, |c, v| c.turn = v),
        Item::Flag("24 saat", "Kapalıysa ÖÖ / ÖS yazar", |c| c.clock24, |c, v| c.clock24 = v),
        Item::Go(Icon::Widgets, "Masaüstü widget'ları", "Saat, hava, müzik, su, gün yazısı...", To::Panel(Panel::Widgets)),
    ]),
    ("Araçlar", &[
        Item::Flag("Ada üstüne gelince açılsın", "Kapalıysa tıklayınca açılır", |c| c.island_hover, |c, v| c.island_hover = v),
        Item::Flag("Windows bildirimleri", "Gelen bildirim adada görünür", |c| c.toasts, |c, v| c.toasts = v),
        Item::Flag("Şarkı sözleri", "Şarkının adı lrclib.net'e sorulur", |c| c.lyrics, |c, v| c.lyrics = v),
        Item::Pick("Söz efekti", "Kelimeler nasıl gelsin?", &crate::config::VERSES, |c| c.verse, |c, v| c.verse = v),
        Item::Flag("Mikrofon ve kamera uyarısı", "Kim dinliyor, kim izliyor", |c| c.privacy, |c, v| c.privacy = v),
        Item::Flag("Pano geçmişi", "Yazı, resim, dosya; diske yazılmaz", |c| c.clips, |c, v| c.clips = v),
        Item::Flag("Kullanım geçmişi", "Görev yöneticisinde son 30 gün", |c| c.past, |c, v| c.past = v),
        Item::Flag("Oyun modu kendiliğinden", "Tam ekran oyun açılınca", |c| c.auto_game, |c, v| c.auto_game = v),
        Item::Slide("Odak süresi", 5.0, 90.0, " dk", |c| c.focus as f32, |c, v| c.focus = v as u32),
        Item::Slide("Mola süresi", 1.0, 30.0, " dk", |c| c.rest as f32, |c, v| c.rest = v as u32),
        Item::Go(Icon::City, "Şehir", "Hava durumu için", To::Panel(Panel::Calendar)),
        Item::Go(Icon::Sparkle, "Yapay zeka", "Hangisi cevap versin, anahtarın", To::Panel(Panel::Ask)),
    ]),
    ("Windows", &[
        Item::Boot,
        Item::Flag("Kendini güncelle", concat!("Yeni sürüm kendiliğinden iner. Şu an ", env!("CARGO_PKG_VERSION")), |c| c.update, |c, v| c.update = v),
        Item::Flag("Görev çubuğunu gizle", "Buğu kapanınca geri gelir", |c| c.hide_taskbar, |c, v| c.hide_taskbar = v),
        Item::Pick("Dock gizlensin", "Fareyi ekranın altına götür, gelsin", &crate::config::HIDES, |c| c.dock_hide, |c, v| c.dock_hide = v),
        Item::Flag("Windows tuşları Buğu'da", "Win, Win+A, Win+S, Win+V ve ses", |c| c.win_keys, |c, v| c.win_keys = v),
        Item::Flag("Büyük uygulamada çekil", "Ada kalkar, saatli bar sağ alta iner", |c| c.tuck, |c, v| c.tuck = v),
        Item::Flag("Dock'a yer ayır", "Büyütülen pencere altına girmez", |c| c.reserve, |c, v| c.reserve = v),
        Item::Flag("Alt ile taşı", "Pencereyi neresinden tutarsan", |c| c.alt_move, |c, v| c.alt_move = v),
        Item::Go(Icon::Monitor, "Ekran ayarları", "Çözünürlük, ölçek; Windows'un sayfası", To::Open("ms-settings:display")),
        Item::Go(Icon::Bin, "Çöp kutusunu boşalt", "Windows önce sorar", To::Bin),
        Item::Go(Icon::File, "Ayar dosyası ve kısayollar", "ayarlar.ini, kaydedince uygulanır", To::File),
    ]),
];

/// Panelden gelen degisikligi ayara isler.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn apply(c: &mut Config, tab: usize, row: usize, v: f32) {
    match TAB.get(tab).and_then(|t| t.1.get(row)) {
        Some(Item::Flag(_, _, _, set)) => set(c, v > 0.5),
        Some(Item::Slide(_, lo, hi, _, _, set)) => set(c, v.clamp(*lo, *hi)),
        Some(Item::Pick(_, _, all, _, set)) => set(c, (v.max(0.0) as usize).min(all.len() - 1)),
        _ => {}
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Tab(usize),
    Row(usize),
}

thread_local! {
    /// Geri donunce ayni sekme acilsin.
    static LAST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub struct Settings {
    tab: usize,
    mouse: Option<(f32, f32)>,
    /// Tutulan kaydirici ve o anki degeri; birakinca uygulanir.
    grab: Option<(usize, f32)>,
}

impl Settings {
    pub fn new(_: &Ctx) -> Self {
        Self { tab: LAST.get(), mouse: None, grab: None }
    }
    fn panel() -> Rect {
        Rect::new(PAD, 6.0, W, H)
    }
    fn tab(n: usize) -> Rect {
        let r = Self::panel();
        let w = (W - 2.0 * IN) / TAB.len() as f32;
        Rect::new(r.x + IN + n as f32 * w, r.y + HEAD, w, TABS - 8.0)
    }
    fn row(n: usize) -> Rect {
        let r = Self::panel();
        Rect::new(r.x + IN, r.y + HEAD + TABS + n as f32 * ROW, W - 2.0 * IN, ROW - 5.0)
    }
    fn track(n: usize) -> Rect {
        let q = Self::row(n);
        Rect::new(q.x + 168.0, q.cy() - 3.0, q.w - 168.0 - 66.0, 6.0)
    }
    fn items(&self) -> &'static [Item] {
        TAB[self.tab].1
    }
    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        (0..TAB.len()).find(|n| Self::tab(*n).has(p)).map(Hit::Tab).or_else(|| (0..self.items().len()).find(|n| Self::row(*n).has(p)).map(Hit::Row))
    }
    fn value(n: usize, x: f32, lo: f32, hi: f32) -> f32 {
        let t = Self::track(n);
        (lo + (hi - lo) * ((x - t.x) / t.w).clamp(0.0, 1.0)).round()
    }
    fn send(&self, n: usize, v: f32) -> Option<Action> {
        Some(Action::Setting(self.tab, n, v as i32))
    }
}

/// Satir simgesinin zemini: ust ve alt renk
fn chip(i: Icon) -> (Rgba, Rgba) {
    let (a, b) = match i {
        Icon::Click => ((120, 134, 255), (72, 74, 226)),
        Icon::Palette => ((255, 122, 178), (232, 44, 116)),
        Icon::Image => ((82, 214, 255), (14, 142, 236)),
        Icon::Widgets => ((255, 190, 74), (246, 130, 12)),
        Icon::City => ((112, 226, 130), (34, 172, 74)),
        Icon::Sparkle => ((206, 140, 255), (138, 62, 236)),
        Icon::Monitor => ((96, 172, 255), (22, 104, 240)),
        _ => ((174, 178, 188), (112, 116, 128)),
    };
    (Rgba(a.0, a.1, a.2, 1.0), Rgba(b.0, b.1, b.2, 1.0))
}

impl Surface for Settings {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        corner(ctx, W + 2.0 * PAD, H + 30.0)
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, H + 30.0)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let old = self.mouse.and_then(|p| self.hit(p));
        self.mouse = p;
        old != p.and_then(|p| self.hit(p))
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::ClosePanel)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(p))
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        let rows = self.items().iter().enumerate().map(|(n, i)| Spot { at: Self::row(n), slide: matches!(i, Item::Slide(..)) });
        (0..TAB.len()).map(|n| Spot::button(Self::tab(n))).chain(rows).collect()
    }
    fn press(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        self.grab = match self.hit(p) {
            Some(Hit::Row(n)) if p.0 >= Self::track(n).x - 12.0 => match &self.items()[n] {
                Item::Slide(_, lo, hi, ..) => Some((n, Self::value(n, p.0, *lo, *hi))),
                _ => None,
            },
            _ => None,
        };
        None
    }
    fn drag(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        if let Some((n, _)) = self.grab {
            if let Item::Slide(_, lo, hi, ..) = &self.items()[n] {
                let v = Self::value(n, p.0, *lo, *hi);
                self.grab = Some((n, v));
                // Camin ayari cekerken gorulur; dosyaya birakinca yazilir.
                return (self.tab == GLASS).then_some(Action::TrySetting(self.tab, n, v as i32));
            }
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.grab.is_some()
    }
    fn cancel(&mut self, _: &Ctx) {
        self.grab = None;
    }
    fn wheel(&mut self, ctx: &Ctx, p: (f32, f32), steps: i32) -> Option<Action> {
        let Some(Hit::Row(n)) = self.hit(p) else { return None };
        match &self.items()[n] {
            Item::Slide(_, lo, hi, _, get, _) => {
                let by = ((hi - lo) / 40.0).max(1.0).round();
                self.send(n, (get(&ctx.cfg) + steps as f32 * by).clamp(*lo, *hi))
            }
            _ => None,
        }
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if let Some((n, v)) = self.grab.take() {
            return self.send(n, v);
        }
        if b != Button::Left {
            return None;
        }
        match self.hit(p)? {
            Hit::Tab(n) => {
                self.tab = n;
                LAST.set(n);
                None
            }
            Hit::Row(n) => match &self.items()[n] {
                Item::Flag(_, _, get, _) => self.send(n, !get(&ctx.cfg) as u8 as f32),
                Item::Slide(..) => None,
                Item::Pick(_, _, all, get, _) => self.send(n, ((get(&ctx.cfg) + 1) % all.len()) as f32),
                Item::Boot => Some(Action::ToggleBoot),
                Item::Go(_, _, _, to) => Some(match to {
                    To::Panel(p) => Action::Panel(*p),
                    To::Open(t) => Action::Open(t.to_string()),
                    To::File => Action::SettingsFile,
                    To::Bin => Action::EmptyBin,
                }),
            },
        }
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = Self::panel();
        let accent = ctx.cfg.accent;
        let hot = self.mouse.and_then(|p| self.hit(p));
        c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
        c.icon(Icon::Gear, (r.x + IN + 12.0, r.y + 22.0), 17.0, accent);
        c.label("Ayarlar", r.x + IN + 28.0, r.y + 22.0, 15.0, Weight::Bold, WHITE);
        c.fill(Rect::new(r.x + IN, r.y + HEAD, W - 2.0 * IN, TABS - 8.0), 12.0, WHITE.a(0.07));
        for (n, (name, _)) in TAB.iter().enumerate() {
            let q = Self::tab(n);
            let on = n == self.tab;
            if on || hot == Some(Hit::Tab(n)) {
                c.fill(q.inset(3.0), 9.5, WHITE.a(if on { 0.18 } else { 0.08 }));
            }
            center(c, name, q.cx(), q.cy(), 12.5, Weight::SemiBold, WHITE.a(if on { 1.0 } else { 0.62 }));
        }
        let switch = |c: &mut Canvas, q: Rect, on: bool| {
            let s = Rect::new(q.x + q.w - 50.0, q.cy() - 11.0, 38.0, 22.0);
            c.fill(s, 11.0, if on { accent } else { WHITE.a(0.2) });
            c.fill(Rect::new(s.x + if on { 18.5 } else { 2.5 }, s.y + 2.5, 17.0, 17.0), 8.5, if on { DARK } else { WHITE });
        };
        let words = |c: &mut Canvas, q: Rect, x: f32, name: &str, sub: &str, room: f32| {
            c.label_fit(name, x, q.cy() - 7.5, 13.0, Weight::SemiBold, WHITE, room);
            c.label_fit(sub, x, q.cy() + 9.0, 11.0, Weight::Medium, WHITE.a(0.56), room);
        };
        for (n, i) in self.items().iter().enumerate() {
            let q = Self::row(n);
            c.fill(q, 13.0, WHITE.a(if hot == Some(Hit::Row(n)) { 0.12 } else { 0.06 }));
            match i {
                Item::Flag(name, sub, get, _) => {
                    words(c, q, q.x + 14.0, name, sub, q.w - 80.0);
                    switch(c, q, get(&ctx.cfg));
                }
                Item::Pick(name, sub, all, get, _) => {
                    let l = c.text.line(all[get(&ctx.cfg).min(all.len() - 1)].1, 12.5 * c.s, Weight::Bold);
                    let w = l.width / c.s + 24.0;
                    let b = Rect::new(q.x + q.w - w - 9.0, q.cy() - 13.0, w, 26.0);
                    words(c, q, q.x + 14.0, name, sub, q.w - w - 40.0);
                    let on = get(&ctx.cfg) > 0;
                    c.fill(b, 9.0, if on { accent } else { WHITE.a(0.14) });
                    c.draw(&l, b.x + 12.0, b.cy(), if on { DARK } else { WHITE });
                }
                Item::Boot => {
                    words(c, q, q.x + 14.0, "Windows ile başlat", "Bilgisayar açılınca Buğu da açılır", q.w - 80.0);
                    switch(c, q, ctx.state.boot);
                }
                Item::Slide(name, lo, hi, unit, get, _) => {
                    let v = self.grab.filter(|g| g.0 == n).map_or(get(&ctx.cfg), |g| g.1);
                    c.label_fit(name, q.x + 14.0, q.cy(), 13.0, Weight::SemiBold, WHITE, 150.0);
                    let t = Self::track(n);
                    let f = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
                    c.fill(t, 3.0, WHITE.a(0.18));
                    c.fill(Rect { w: (t.w * f).max(6.0), ..t }, 3.0, accent);
                    c.fill(Rect::new(t.x + t.w * f - 8.0, t.cy() - 8.0, 16.0, 16.0), 8.0, WHITE);
                    let s = if *unit == "%" { format!("%{v:.0}") } else { format!("{v:.0}{unit}") };
                    let l = c.text.line_tabular(&s, 12.5 * c.s, Weight::Bold);
                    c.draw(&l, q.x + q.w - 13.0 - l.width / c.s, q.cy(), WHITE.a(0.9));
                }
                Item::Go(icon, name, sub, _) => {
                    // macOS'taki gibi renkli kucuk zemin, ustunde beyaz isaret
                    let k = Rect::new(q.x + 11.0, q.cy() - 13.0, 26.0, 26.0);
                    let (top, low) = chip(*icon);
                    c.fill_gradient(k, 7.0, top, low);
                    c.outline(k.inset(0.5), 6.5, 1.0, WHITE.a(0.20));
                    c.on_dark(|c| {
                        c.icon(*icon, (k.cx(), k.cy() + 0.8), 16.0, BLACK.a(0.22));
                        c.icon(*icon, (k.cx(), k.cy()), 16.0, WHITE);
                    });
                    words(c, q, q.x + 46.0, name, sub, q.w - 80.0);
                    c.icon(Icon::CaretRight, (q.x + q.w - 18.0, q.cy()), 12.0, WHITE.a(0.6));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_satir_kendi_ayarini_degistirir() {
        for (t, (name, items)) in TAB.iter().enumerate() {
            assert!(items.len() <= ROWS as usize, "{name}");
            for (n, i) in items.iter().enumerate() {
                let mut c = Config::default();
                match i {
                    Item::Flag(a, _, get, _) => {
                        let old = get(&c);
                        apply(&mut c, t, n, !old as u8 as f32);
                        assert_eq!(get(&Config::parse(&c.render())), !old, "{a} dosyaya yazilmali");
                    }
                    Item::Slide(a, lo, hi, _, get, _) => {
                        for v in [*lo, (*lo + *hi) / 2.0, *hi] {
                            apply(&mut c, t, n, v.round());
                            assert!((get(&Config::parse(&c.render())) - v.round()).abs() < 0.6, "{a} {v}");
                        }
                    }
                    Item::Pick(a, _, all, get, _) => {
                        apply(&mut c, t, n, (all.len() - 1) as f32);
                        assert_eq!(get(&Config::parse(&c.render())), all.len() - 1, "{a}");
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn cam_ayari_cekerken_gorunur() {
        let c = Ctx::empty((1920.0, 1080.0));
        assert_eq!(TAB[GLASS].0, "Cam");
        let mut s = Settings::new(&c);
        s.tab = GLASS;
        let t = Settings::track(2);
        s.press(&c, (t.x, t.cy()));
        assert_eq!(s.drag(&c, (t.x + t.w, 0.0)), Some(Action::TrySetting(GLASS, 2, 100)));
        assert_eq!(s.click(&c, (0.0, 0.0), Button::Left), Some(Action::Setting(GLASS, 2, 100)));
    }

    #[test]
    fn kaydirici_birakinca_uygulanir() {
        let c = Ctx::empty((1920.0, 1080.0));
        let mut s = Settings::new(&c);
        let t = Settings::track(1);
        s.press(&c, (t.x + 5.0, t.cy()));
        assert_eq!(s.drag(&c, (t.x + t.w + 40.0, 0.0)), None, "surukledikce dosyaya yazilmaz");
        assert_eq!(s.click(&c, (0.0, 0.0), Button::Left), Some(Action::Setting(0, 1, 64)));
        let q = Settings::tab(2);
        s.click(&c, (q.cx(), q.cy()), Button::Left);
        let q = Settings::row(0);
        assert_eq!(s.click(&c, (q.cx(), q.cy()), Button::Left), Some(Action::Setting(2, 0, 0)));
    }
}
