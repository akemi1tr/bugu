//! Bagli ekranlar. Ilki her zaman ana ekrandir. Her ekranda bir dock ve bir durum cubugu durur;
//! ada ve etkin uygulamanin adi tektir, ustu bos olan ilk ekranda gorunur.

use super::apps;
use crate::gfx::Backdrop;
use crate::state::Ctx;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

pub struct Screen {
    pub rect: RECT,
    pub mon: HMONITOR,
    pub scale: f32,
    /// Mantiksal boy
    size: (f32, f32),
    back: Backdrop,
    /// Oyun ya da tam ekran video butun ekrani kapliyor
    pub full: bool,
    /// Buyutulmus uygulama ekranin ustunu kapliyor
    pub tuck: bool,
    /// Buyutulmus uygulama var ama bar yerinde kaliyor: ustu siyah serit olur
    pub strip: bool,
    /// Tam ekran duran pencere; odak baska ekrana gecse de unutulmaz
    pub big: Option<isize>,
}

/// O an `Ctx` icine yuklu olan ekran `at`. Yuklu ekranin duvar kagidi `Ctx` icindedir.
pub struct Screens {
    pub list: Vec<Screen>,
    pub at: usize,
}

fn scale(m: HMONITOR) -> f32 {
    let (mut x, mut y) = (96, 96);
    unsafe {
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    }
    (x as f32 / 96.0).clamp(0.5, 5.0)
}

/// Adanin yeri: tam ekran bir sey olmayan ve ustu bos ilk ekran.
pub fn free(list: impl IntoIterator<Item = (bool, bool)>) -> Option<usize> {
    list.into_iter().position(|(full, tuck)| !full && !tuck)
}

impl Screens {
    /// Ekran okunamiyorsa (kapaliyken, uyanirken) bos doner.
    pub fn read(plain: impl Fn(u32, u32) -> Backdrop) -> Option<Self> {
        let list: Vec<Screen> = apps::monitors()
            .into_iter()
            .map(|(rect, mon)| {
                let k = scale(mon);
                let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
                Screen { rect, mon, scale: k, size: (w as f32 / k, h as f32 / k), back: plain(w as u32, h as u32), full: false, tuck: false, strip: false, big: None }
            })
            .collect();
        (!list.is_empty()).then_some(Self { list, at: 0 })
    }

    /// Yeni okunan ekranlari kullanima alir; ana ekran yuklenir.
    pub fn load(&mut self, ctx: &mut Ctx) {
        self.at = 0;
        std::mem::swap(&mut ctx.back, &mut self.list[0].back);
        self.fit(ctx);
    }

    /// Yuklu ekranin olculeri; ustunun dolu olup olmadigi degisince de cagrilir.
    pub fn fit(&self, ctx: &mut Ctx) {
        let s = &self.list[self.at];
        (ctx.screen, ctx.scale, ctx.fit, ctx.at) = (s.size, s.scale, 1.0, self.at);
        // Dock yoksa altta ayrilmis yer de yoktur; bar uygulamanin ustune binerdi.
        ctx.low = s.tuck && ctx.cfg.dock;
        ctx.strip = s.strip;
    }

    /// Bundan sonraki olcu ve cizimler `n` numarali ekrana gore yapilir.
    pub fn enter(&mut self, ctx: &mut Ctx, n: usize) {
        if n != self.at && n < self.list.len() {
            std::mem::swap(&mut ctx.back, &mut self.list[self.at].back);
            std::mem::swap(&mut ctx.back, &mut self.list[n].back);
            self.at = n;
        }
        self.fit(ctx);
    }

    /// Bu parca ekrana sigmiyorsa olculeri onun icin kucultur, buyutulmus widget'ta buyutur; sonraki `enter` ya da `fit` geri alir.
    pub fn squeeze(&self, ctx: &mut Ctx, s: &dyn crate::ui::Surface) {
        let k = s.shrink(ctx);
        if k != 1.0 {
            let (w, h) = ctx.screen;
            (ctx.screen, ctx.scale, ctx.fit) = ((w / k, h / k), ctx.scale * k, k);
        }
    }

    /// Bir ekranin olcegi okundugundan beri degisti mi?
    pub fn stale(&self) -> bool {
        self.list.iter().any(|s| (scale(s.mon) - s.scale).abs() > 0.001)
    }

    /// Ekrandaki bir noktanin (fiziksel piksel) bulundugu ekran.
    pub fn under(&self, p: (i32, i32)) -> Option<usize> {
        self.list.iter().position(|s| p.0 >= s.rect.left && p.0 < s.rect.right && p.1 >= s.rect.top && p.1 < s.rect.bottom)
    }

    /// Yeniden okunan ekranlara eskilerin tam ekran penceresini tasir: oyunun ustune dock binmesin.
    pub fn remember(&mut self, old: &Screens) {
        for s in &mut self.list {
            s.big = old.list.iter().find(|o| o.mon == s.mon || o.rect == s.rect).and_then(|o| o.big);
        }
    }

    pub fn cur(&self) -> &Screen {
        &self.list[self.at]
    }
    pub fn origin(&self) -> (i32, i32) {
        (self.cur().rect.left, self.cur().rect.top)
    }
    /// Simgeler en keskin ekrana gore hazirlanir.
    pub fn max_scale(&self) -> f32 {
        self.list.iter().map(|s| s.scale).fold(0.5, f32::max)
    }
    pub fn set_back(&mut self, ctx: &mut Ctx, n: usize, b: Backdrop) {
        if n == self.at { ctx.back = b } else { self.list[n].back = b }
    }
    /// Ana ekranin duvar kagidi; renkler ondan alinir.
    pub fn main_back<'a>(&'a self, ctx: &'a Ctx) -> &'a Backdrop {
        if self.at == 0 { &ctx.back } else { &self.list[0].back }
    }
    /// Butun ekranlar dolu: gosterilecek hicbir sey yok.
    pub fn all_full(&self) -> bool {
        self.list.iter().all(|s| s.full)
    }
    pub fn any_full(&self) -> bool {
        self.list.iter().any(|s| s.full)
    }
    pub fn free(&self) -> Option<usize> {
        free(self.list.iter().map(|s| (s.full, s.tuck)))
    }
    /// Tam ekran bir sey olmayan ilk ekran.
    pub fn open(&self) -> Option<usize> {
        self.list.iter().position(|s| !s.full)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Rgba;

    fn two() -> (Ctx, Screens, [u64; 2]) {
        let s = |x: i32, w: i32, k: f32| Screen {
            rect: RECT { left: x, top: 0, right: x + w, bottom: 1080 },
            mon: HMONITOR::default(),
            scale: k,
            size: (w as f32 / k, 1080.0 / k),
            back: Backdrop::plain(80, 80, Rgba(x as u8, 0, 0, 1.0)),
            full: false,
            tuck: false,
            strip: false,
            big: None,
        };
        let mut all = Screens { list: vec![s(0, 1920, 1.0), s(1920, 2560, 1.25)], at: 0 };
        let ids = [all.list[0].back.id as u64, all.list[1].back.id as u64];
        let mut ctx = Ctx::empty((1.0, 1.0));
        all.load(&mut ctx);
        (ctx, all, ids)
    }

    #[test]
    fn dolu_ekranda_cubuk_alttadir() {
        let (mut ctx, mut all, _) = two();
        all.list[1].tuck = true;
        all.fit(&mut ctx);
        assert!(!ctx.low);
        all.enter(&mut ctx, 1);
        assert!(ctx.low);
        ctx.cfg.dock = false;
        all.fit(&mut ctx);
        assert!(!ctx.low, "dock yoksa altta yer yoktur");
    }

    #[test]
    fn ust_kisim_bos_ekrana_gider() {
        let (no, yes) = (false, true);
        assert_eq!(free([(no, no), (no, no)]), Some(0));
        // Ana ekranda oyun ya da buyuk uygulama: saga gecer.
        assert_eq!(free([(yes, no), (no, no)]), Some(1));
        assert_eq!(free([(no, yes), (no, no)]), Some(1));
        assert_eq!(free([(yes, no), (no, yes)]), None);
        assert_eq!(free([(no, yes)]), None);
    }

    #[test]
    fn her_ekran_kendi_olcusunu_ve_duvarini_kullanir() {
        let (mut ctx, mut all, ids) = two();
        for n in [0, 1, 1, 0, 1, 0, 7] {
            all.enter(&mut ctx, n);
            let n = n % 7;
            assert_eq!(all.at, n);
            assert_eq!(ctx.back.id as u64, ids[n]);
            assert_eq!((ctx.screen, ctx.scale), (all.list[n].size, all.list[n].scale));
            assert_eq!(all.main_back(&ctx).id as u64, ids[0]);
        }
        let new = Backdrop::plain(80, 80, Rgba(1, 2, 3, 1.0));
        let id = new.id as u64;
        all.set_back(&mut ctx, 1, new);
        assert_eq!(ctx.back.id as u64, ids[0]);
        all.enter(&mut ctx, 1);
        assert_eq!(ctx.back.id as u64, id);
    }
}
