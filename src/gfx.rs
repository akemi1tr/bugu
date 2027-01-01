//! Cizim yuzeyi. Pikseller dogrudan Windows'un bekledigi BGRA sirasinda tutulur,
//! boylece ekrana verirken hic kopya/donusum gerekmez. Renkler ve resimler girerken cevrilir.

use crate::icons::Icon;
use crate::svg::Sign;
use crate::text::{Line, Text, Weight};
use std::cell::RefCell;
use std::collections::HashMap;
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LinearGradient, Paint, Path, PathBuilder, Pattern,
    Pixmap, PixmapMut, PixmapRef, Point, RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn has(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
    pub fn inset(&self, d: f32) -> Self {
        Self::new(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub f32);

pub const WHITE: Rgba = Rgba(255, 255, 255, 1.0);
pub const BLACK: Rgba = Rgba(0, 0, 0, 1.0);

impl Rgba {
    pub fn a(self, alpha: f32) -> Self {
        Rgba(self.0, self.1, self.2, (self.3 * alpha).clamp(0.0, 1.0))
    }
    pub fn sk(self) -> Color {
        // Kirmizi ve mavi bilerek yer degistirir (BGRA).
        Color::from_rgba8(self.2, self.1, self.0, (self.3.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

pub fn rounded(r: Rect, radius: f32) -> Option<Path> {
    if r.w <= 0.0 || r.h <= 0.0 {
        return None;
    }
    let q = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    let k = q * 0.447_715; // 1 - 0.5523
    let (l, t, rr, b) = (r.x, r.y, r.x + r.w, r.y + r.h);
    let mut p = PathBuilder::new();
    p.move_to(l + q, t);
    p.line_to(rr - q, t);
    p.cubic_to(rr - k, t, rr, t + k, rr, t + q);
    p.line_to(rr, b - q);
    p.cubic_to(rr, b - k, rr - k, b, rr - q, b);
    p.line_to(l + q, b);
    p.cubic_to(l + k, b, l, b - k, l, b - q);
    p.line_to(l, t + q);
    p.cubic_to(l, t + k, l + k, t, l + q, t);
    p.close();
    p.finish()
}

/// Mac tarzi ada: ustu ekran kenarina yapisik, ust koseleri disa, alt koseleri ice kivrik.
pub fn notch(r: Rect, radius: f32, ear: f32) -> Option<Path> {
    if r.w <= 0.0 || r.h <= 0.0 {
        return None;
    }
    let e = ear.min(r.h / 2.0);
    let q = radius.min(r.w / 2.0).min(r.h - e).max(0.0);
    let (l, t, rr, b) = (r.x, r.y, r.x + r.w, r.y + r.h);
    // Daireden biraz daha yumusak (Apple'in "squircle" kosesine yakin) kivrim.
    let k = q * 0.36;
    let j = e * 0.36;
    let mut p = PathBuilder::new();
    p.move_to(l - e, t);
    p.cubic_to(l - j, t, l, t + j, l, t + e);
    p.line_to(l, b - q);
    p.cubic_to(l, b - k, l + k, b, l + q, b);
    p.line_to(rr - q, b);
    p.cubic_to(rr - k, b, rr, b - k, rr, b - q);
    p.line_to(rr, t + e);
    p.cubic_to(rr, t + j, rr + j, t, rr + e, t);
    p.close();
    p.finish()
}

/// Camin arkasindaki goruntu: duvar kagidi ya da o an ekranda duran sey. Duvar kagidi yarim boyda
/// tutulur (1080p'de 2 MB), kucuk camlarin arkasi tam boyda; kirilma, bulaniklik ve renk cam cizilirken islenir.
pub struct Backdrop {
    fine: Pixmap,
    /// `fine`in bir pikseli ekranda kac piksel?
    cell: u32,
    /// `fine`in ekranin sekizde biri boyundaki hali; yalnizca parlaklik ve renk tonu icin
    map: Pixmap,
    /// Goruntunun ekrandaki sol ust kosesi, fiziksel piksel
    at: (f32, f32),
    /// Duvar kagidinin baskin renk tonu; "renkler duvar kagidindan" temasi kullanir.
    pub hue: Option<f32>,
    /// Surekli yenilenen goruntu mu?
    pub live: bool,
    /// Her yeni duvar kagidinda degisir; cam onbellegi bununla gecersizlesir.
    pub id: u64,
}

fn next_id() -> u64 {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Bir pencerenin cizilmis cam zemini. Panel yeri ve boyu degismedikce golge, bulaniklik ve
/// kenar yeniden hesaplanmaz; hazir pikseller kopyalanir.
#[derive(Default)]
pub struct GlassCache {
    key: Vec<u32>,
    data: Vec<u8>,
    /// Son cizimdeki hal: canli goruntude yavasca degisir, video oynarken cam titremez.
    mood: Option<Mood>,
    /// Yazilar koyu mu olmali? Sinirda gidip gelmesin diye eski karar da sayilir.
    light: bool,
    /// Asil camin ustune cizilenler ayri durur: yalnizca arka degisince yazi ve simgeler yeniden
    /// cizilmez, yeni camin ustune hazir hali konur.
    layer: Vec<u8>,
    /// `layer`in altindaki cam: yeri, kosesi, stili ve o anki yazi tonu
    under: Option<(Rect, f32, Glass, f32)>,
    /// Bu cizimdeki cam sayisi; birden coksa (adalar, ipucu) hazir hal kullanilmaz
    count: u32,
    /// Hal hedefine varmadi, bir kare daha cizilmeli.
    pub restless: bool,
    /// Bu cizimde cam olan yerlerin tamami: sol, ust, sag, alt (pencere pikseli)
    pub area: Option<[f32; 4]>,
}

impl Backdrop {
    /// Duvar kagidinin bir pikseli ekranda kac piksel?
    pub const CELL: u32 = 2;
    const COARSE: u32 = 8;

    /// `w` x `h` piksellik bir alan kac kat kucultulerek okunsun? Dock gibi kucuk camda her piksel
    /// gorunur; buyuk panel zaten bulaniktir, yarisi yeter.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn cell_for(w: i32, h: i32) -> u32 {
        if w * h <= 160_000 { 1 } else { Self::CELL }
    }

    /// `fine` onceden `CELL` kat kucultulmus BGRA resimdir.
    pub fn new(fine: Pixmap) -> Self {
        let map = coarse(&fine, Self::COARSE / Self::CELL);
        // Kirmizi ile mavi yer degistirmis duruyor (BGRA).
        let hue = crate::theme::dominant(map.pixels().iter().map(|p| (p.blue(), p.green(), p.red())));
        Self { fine, cell: Self::CELL, map, at: (0.0, 0.0), hue, live: false, id: next_id() }
    }

    /// Ekranin `at` kosesinden baslayan bir parcasi.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn part(fine: Pixmap, cell: u32, at: (f32, f32), hue: Option<f32>) -> Self {
        Self { map: coarse(&fine, Self::COARSE / cell), fine, cell, at, hue, live: false, id: next_id() }
    }

    pub fn plain(_w: u32, _h: u32, c: Rgba) -> Self {
        // Tek renk: disari tasan her nokta en yakin piksele yuvarlanir, bir piksel yeter.
        let mut fine = Pixmap::new(1, 1).unwrap();
        fine.fill(c.sk());
        Self { map: fine.clone(), fine, cell: Self::CELL, at: (0.0, 0.0), hue: None, live: false, id: next_id() }
    }
}

/// `k` kat kucultur; her piksel altindaki karenin ortalamasidir.
fn coarse(m: &Pixmap, k: u32) -> Pixmap {
    let (w, h) = ((m.width() / k).max(1), (m.height() / k).max(1));
    let mut out = Pixmap::new(w, h).unwrap();
    let (row, d) = (m.width() as usize * 4, m.data());
    for (n, o) in out.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = (n as u32 % w * k, n as u32 / w * k);
        let (mut sum, mut count) = ([0u32; 4], 0);
        for y in y..(y + k).min(m.height()) {
            for x in x..(x + k).min(m.width()) {
                let i = y as usize * row + x as usize * 4;
                (0..4).for_each(|c| sum[c] += d[i + c] as u32);
                count += 1;
            }
        }
        (0..4).for_each(|c| o[c] = (sum[c] / count) as u8);
    }
    out
}

/// Bir satir dizisini `jobs` parcaya bolup her parcayi ayri is parcaciginda isler.
pub fn spread(data: &mut [u8], row: usize, jobs: usize, f: impl Fn(usize, &mut [u8]) + Sync) {
    let rows = data.len() / row;
    if jobs < 2 || rows < 2 * jobs {
        return f(0, data);
    }
    let each = rows.div_ceil(jobs);
    std::thread::scope(|t| {
        let mut blocks = data.chunks_mut(each * row).enumerate();
        let own = blocks.next();
        for (n, b) in blocks {
            let f = &f;
            t.spawn(move || f(n * each, b));
        }
        if let Some((_, b)) = own {
            f(0, b);
        }
    });
}

/// Bu kadar pikselin isi kaca bolunsun? Kucuk parcada is parcacigi acmaya degmez.
fn jobs_for(pixels: usize) -> usize {
    if pixels < 40_000 { 1 } else { std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 6)) }
}

/// Ust uste uc kutu bulanikliginin tek gecisteki karsiligi; yaricap 1 ya da 2. Satirlar kaydirilip agirlikla
/// toplandigi icin islemci on alti bayti birden isler.
fn soft_blur(m: &mut Pixmap, r: usize) {
    let (w, h) = (m.width() as usize, m.height() as usize);
    let (row, n) = (w * 4, 2 * r + 1);
    // Uc kutunun carpimi: r = 1 icin 1 3 6 7 6 3 1
    let mut k = vec![1u16];
    for _ in 0..3 {
        let mut next = vec![0u16; k.len() + n - 1];
        k.iter().enumerate().for_each(|(i, v)| (0..n).for_each(|j| next[i + j] += v));
        k = next;
    }
    let (all, side) = ((n * n * n) as u32, 3 * r);
    // Ara deger oyle olceklenir ki dikey toplam tam 256 kat olsun: 16 bite sigar, bolme kaydirmaya iner.
    let mul = (65536 * 256 + all * all / 2) / (all * all);
    let jobs = jobs_for(w * h);
    let mut tmp = vec![0u8; row * h * 2];
    let src = m.data();
    spread(&mut tmp, row * 2, jobs, |first, block| {
        let (mut pad, mut sum) = (vec![0u8; row + side * 8], vec![0u16; row]);
        for (y, out) in block.chunks_exact_mut(row * 2).enumerate() {
            let line = &src[(first + y) * row..][..row];
            pad[side * 4..][..row].copy_from_slice(line);
            for i in 0..side {
                pad[i * 4..][..4].copy_from_slice(&line[..4]);
                pad[(side + w + i) * 4..][..4].copy_from_slice(&line[row - 4..]);
            }
            sum.fill(0);
            for (i, k) in k.iter().enumerate() {
                sum.iter_mut().zip(&pad[i * 4..]).for_each(|(s, p)| *s += *p as u16 * k);
            }
            for (o, s) in out.chunks_exact_mut(2).zip(&sum) {
                o.copy_from_slice(&(((*s as u32 * mul + 32768) >> 16) as u16).to_ne_bytes());
            }
        }
    });
    spread(m.data_mut(), row, jobs, |first, block| {
        let mut sum = vec![0u16; row];
        for (y, out) in block.chunks_exact_mut(row).enumerate() {
            sum.fill(128);
            for (i, k) in k.iter().enumerate() {
                let y = (first + y + i).saturating_sub(side).min(h - 1);
                for (s, p) in sum.iter_mut().zip(tmp[y * row * 2..][..row * 2].chunks_exact(2)) {
                    *s += u16::from_ne_bytes([p[0], p[1]]) * k;
                }
            }
            out.iter_mut().zip(&sum).for_each(|(o, s)| *o = (*s >> 8) as u8);
        }
    });
}

fn box_blur(m: &mut Pixmap, r: usize) {
    let (w, h) = (m.width() as usize, m.height() as usize);
    let row = w * 4;
    let win = (2 * r + 1) as u32;
    // Bolme yerine carpma; pencere 255'ten dar oldugu icin sonuc aynidir.
    let mul = (1u32 << 16).div_ceil(win);
    let half = win / 2;
    let jobs = jobs_for(w * h);
    let mut tmp = vec![0u8; row * h];
    let src = m.data();
    spread(&mut tmp, row, jobs, |first, block| {
        for (y, out) in block.chunks_exact_mut(row).enumerate() {
            let line = &src[(first + y) * row..][..row];
            let px = |i: usize| -> [u32; 4] {
                let p = &line[i * 4..][..4];
                [p[0] as u32, p[1] as u32, p[2] as u32, p[3] as u32]
            };
            let mut sum = [0u32; 4];
            for i in -(r as isize)..=r as isize {
                let p = px(i.clamp(0, w as isize - 1) as usize);
                (0..4).for_each(|c| sum[c] += p[c]);
            }
            for (i, o) in out.chunks_exact_mut(4).enumerate() {
                (0..4).for_each(|c| o[c] = (((sum[c] + half) * mul) >> 16).min(255) as u8);
                let (new, old) = (px((i + r + 1).min(w - 1)), px(i.saturating_sub(r)));
                (0..4).for_each(|c| sum[c] = sum[c] + new[c] - old[c]);
            }
        }
    });
    // Dikey gecis de satir satir ilerler: butun sutunlarin toplami birlikte kayar, bellek sirayla okunur.
    spread(m.data_mut(), row, jobs, |first, block| {
        let line = |y: isize| &tmp[y.clamp(0, h as isize - 1) as usize * row..][..row];
        let mut sum = vec![0u32; row];
        for y in first as isize - r as isize..=(first + r) as isize {
            sum.iter_mut().zip(line(y)).for_each(|(s, v)| *s += *v as u32);
        }
        for (n, out) in block.chunks_exact_mut(row).enumerate() {
            let y = (first + n) as isize;
            for (((o, s), new), old) in out.iter_mut().zip(&mut sum).zip(line(y + r as isize + 1)).zip(line(y - r as isize)) {
                *o = (((*s + half) * mul) >> 16).min(255) as u8;
                *s = *s + *new as u32 - *old as u32;
            }
        }
    });
}

/// Resmi `n` x `n` boyuna indirir; her piksel altinda kalan alanin tam ortalamasidir.
pub fn resample(src: &Pixmap, n: u32) -> Option<Pixmap> {
    let (w, h) = (src.width() as usize, src.height() as usize);
    let mut out = Pixmap::new(n, n)?;
    // Eksen basina: her hedef pikselin kaynakta ortugu pikseller ve paylari
    let plan = |len: usize| -> Vec<(usize, Vec<f32>)> {
        let k = len as f32 / n as f32;
        (0..n)
            .map(|i| {
                let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
                let first = a as usize;
                let last = (b.ceil() as usize).min(len).max(first + 1);
                let part: Vec<f32> = (first..last).map(|p| ((p + 1) as f32).min(b) - (p as f32).max(a)).collect();
                let sum: f32 = part.iter().sum();
                (first, part.into_iter().map(|v| v / sum).collect())
            })
            .collect()
    };
    let (px, py) = (plan(w), plan(h));
    let d = src.data();
    let mut mid = vec![[0f32; 4]; n as usize * h];
    for y in 0..h {
        for (x, (first, part)) in px.iter().enumerate() {
            let o = &mut mid[y * n as usize + x];
            for (i, k) in part.iter().enumerate() {
                let p = &d[(y * w + first + i) * 4..][..4];
                (0..4).for_each(|c| o[c] += p[c] as f32 * k);
            }
        }
    }
    for (i, o) in out.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, (first, part)) = (i % n as usize, &py[i / n as usize]);
        let mut sum = [0f32; 4];
        for (j, k) in part.iter().enumerate() {
            (0..4).for_each(|c| sum[c] += mid[(first + j) * n as usize + x][c] * k);
        }
        (0..4).for_each(|c| o[c] = (sum[c] + 0.5) as u8);
    }
    Some(out)
}

/// Bir simgenin hazirlanmis boylari. Asli atilinca bunlar da atilir.
struct Sizes {
    of: std::sync::Weak<Pixmap>,
    all: Vec<(u32, Pixmap)>,
}

thread_local! {
    static SIZES: RefCell<HashMap<usize, Sizes>> = RefCell::new(HashMap::new());
}

/// Cizilecek cam stili (ayarlardan gelir).
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    pub tint: Rgba,
    /// Temanin vurgu rengi: camin arkasindaki duvar kagidi bu tona boyanir.
    pub dye: Rgba,
    pub shadow: f32,
    /// 0 = temanin rengine boyali, 0.9 = saf cam
    pub clear: f32,
    pub lens: f32,
    pub bezel: f32,
    pub blur: f32,
    pub split: f32,
    pub shine: f32,
    /// Ustunde ince yazi yok, yalnizca simge var: arkasi parlakken cam o kadar koyulasmasin.
    pub bold: bool,
    /// Arkasi parlaksa yazi ve simgeler koyulasir, cam acik kalir.
    pub adapt: bool,
    /// Temanin rengi cama ne kadar islesin? 0 = notr cam, 1 = tamamen boyali
    pub color: f32,
}

impl Default for Glass {
    fn default() -> Self {
        Self { tint: BLACK, dye: WHITE, shadow: 0.0, clear: 0.0, lens: 0.6, bezel: 18.0, blur: 0.12, split: 0.3, shine: 0.7, bold: false, adapt: true, color: 0.0 }
    }
}

pub struct Canvas<'a> {
    px: PixmapMut<'a>,
    /// Mantiksal birim -> fiziksel piksel.
    pub s: f32,
    /// Pencerenin ekrandaki fiziksel konumu (camin arkasini hizalamak icin).
    origin: (f32, f32),
    pub text: &'a mut Text,
    pub alpha: f32,
    cache: &'a mut GlassCache,
    /// 0 = cam koyu, yazi beyaz; 1 = cam acik, yazi koyu. Son cizilen camdan gelir.
    tone: f32,
    /// Birkac parcali govde (adalar): karar hepsi icin birlikte verildi
    lock: Option<Mood>,
    /// Asil cam `cache.data`da, tamponda yalnizca ustune cizilenler var; bitince birlesirler.
    split: bool,
    /// Henuz hicbir sey cizilmedi; tampon onceki kareden kalma olabilir.
    fresh: bool,
}

impl<'a> Canvas<'a> {
    pub fn new(data: &'a mut [u8], w: u32, h: u32, s: f32, origin: (f32, f32), text: &'a mut Text, cache: &'a mut GlassCache) -> Option<Self> {
        let px = PixmapMut::from_bytes(data, w, h)?;
        cache.count = 0;
        Some(Self { px, s, origin, text, alpha: 1.0, cache, tone: 0.0, lock: None, split: false, fresh: true })
    }

    /// Yalnizca camin arkasi degisti: cam yeniden cizilir, ustundekiler son halleriyle konur.
    /// Yapilamiyorsa (yazi rengi donuyor, birden cok cam var) false; o zaman her sey cizilmelidir.
    pub fn relight(mut self, back: &Backdrop) -> bool {
        let Some((r, radius, g, tone)) = self.cache.under else { return false };
        if self.cache.layer.len() != self.px.data_mut().len() {
            return false;
        }
        let q = self.phys(r);
        let mood = self.settle(&q, back, &g, true);
        if (mood.tone - tone).abs() > 0.004 {
            return false;
        }
        self.cache.area = Some([q.x, q.y, q.x + q.w, q.y + q.h]);
        self.glass_draw(r, radius, back, &g, mood);
        self.cache.key.clear();
        over(&self.cache.layer, self.px.data_mut());
        true
    }

    fn touch(&mut self) {
        if std::mem::take(&mut self.fresh) {
            self.px.data_mut().fill(0);
        }
    }

    fn phys(&self, r: Rect) -> Rect {
        Rect::new(r.x * self.s, r.y * self.s, r.w * self.s, r.h * self.s)
    }

    fn paint(shader: Shader<'_>) -> Paint<'_> {
        Paint { shader, anti_alias: true, ..Default::default() }
    }

    fn fill_path(&mut self, path: &Path, shader: Shader<'_>, t: Transform) {
        self.touch();
        self.px.fill_path(path, &Self::paint(shader), FillRule::Winding, t, None);
    }

    /// Yazi ve simge rengi: acik camin ustunde beyaz koyuya doner, renkli olanlar koyulasir.
    pub fn ink(&self, c: Rgba) -> Rgba {
        let l = luma(c.0 as f32, c.1 as f32, c.2 as f32) / 255.0;
        if self.tone <= 0.0 || l < 0.45 {
            return c;
        }
        let gray = c.0.max(c.1).max(c.2) - c.0.min(c.1).min(c.2) < 28;
        let to = if gray {
            Rgba(22, 20, 30, c.3.powf(0.75))
        } else {
            let v = crate::theme::vivid(c);
            let k = 0.32 / l;
            let f = |v: u8| (v as f32 * k) as u8;
            Rgba(f(v.0), f(v.1), f(v.2), c.3)
        };
        crate::theme::mix(c, to, self.tone)
    }

    /// Zemin rengi: beyaz ortu acik camda gorunmez, golgeye doner. Dolu beyaz (surgu topuzu) kalir.
    fn veil(&self, c: Rgba) -> Rgba {
        let gray = c.0.min(c.1).min(c.2) > 200;
        if self.tone > 0.0 && gray && c.3 < 0.5 { crate::theme::mix(c, Rgba(20, 18, 34, c.3 * 0.75), self.tone) } else { c }
    }

    /// Cam ne kadar acik? 0 = koyu, beyaz yazili; 1 = acik, koyu yazili.
    pub fn tone(&self) -> f32 {
        self.tone
    }

    /// Resmin ya da kendi koyu zemininin ustune cizilenler camin acikligina uymaz.
    pub fn on_dark(&mut self, f: impl FnOnce(&mut Self)) {
        let old = std::mem::replace(&mut self.tone, 0.0);
        f(self);
        self.tone = old;
    }

    /// Birkac parcaya bolunen govdenin hepsi ayni karari alsin: `r` hepsini kaplar.
    pub fn together(&mut self, r: Rect, back: &Backdrop, g: &Glass, f: impl FnOnce(&mut Self)) {
        let m = self.settle(&self.phys(r), back, g, self.fresh && self.alpha == 1.0);
        self.lock = Some(m);
        f(self);
        (self.lock, self.tone) = (None, m.tone);
    }

    /// Camin hali; `main`: karenin asil cami, hali saklanir ve yavasca degisir.
    fn settle(&mut self, q: &Rect, back: &Backdrop, g: &Glass, main: bool) -> Mood {
        if let Some(m) = self.lock {
            return m;
        }
        let (low, mean, high) = back.light(q, self.origin);
        // Dock'ta ince yazi yoktur: macOS'ta da ancak cok parlak yerde acilir, orta tonda beyaz isaretli kalir.
        let (stay, turn) = if g.bold { (0.66, 0.76) } else { (0.32, 0.40) };
        let light = g.adapt && g.color < 0.75 && g.dyed_light(mean) > if self.cache.light { stay } else { turn };
        let to = Mood::of(g, low, high, light);
        if !main {
            return to;
        }
        self.cache.light = light;
        self.cache.restless = false;
        let mut now = to;
        if let Some(old) = self.cache.mood.filter(|o| back.live && o.far(&to) > 0.02) {
            now = old.toward(&to, 0.35);
            self.cache.restless = true;
        }
        self.cache.mood = Some(now);
        now
    }

    pub fn fill(&mut self, r: Rect, radius: f32, c: Rgba) {
        let c = self.veil(c);
        let c = c.a(self.alpha);
        if c.3 <= 0.002 {
            return;
        }
        if let Some(p) = rounded(self.phys(r), radius * self.s) {
            self.fill_path(&p, Shader::SolidColor(c.sk()), Transform::identity());
        }
    }

    pub fn fill_gradient(&mut self, r: Rect, radius: f32, top: Rgba, bottom: Rgba) {
        let q = self.phys(r);
        let g = gradient(q, top.a(self.alpha), bottom.a(self.alpha));
        if let (Some(p), Some(g)) = (rounded(q, radius * self.s), g) {
            self.fill_path(&p, g, Transform::identity());
        }
    }

    /// Yumusak golge. Yol cizmek yerine mesafe hesabiyla; panelin ici atlanir.
    fn shadow(&mut self, r: Rect, radius: f32, spread: f32, alpha: f32) {
        self.touch();
        let (q, rad, sp) = (self.phys(r), radius * self.s, spread * self.s);
        let dy = sp * 0.25;
        let (hw, hh) = (q.w / 2.0, q.h / 2.0);
        let rad = rad.min(hw).min(hh);
        let (cx, cy) = (q.x + hw, q.y + hh + dy);
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let y0 = ((q.y + dy - sp).floor() as i32).clamp(0, h);
        let y1 = ((q.y + q.h + dy + sp).ceil() as i32).clamp(0, h);
        let x0 = ((q.x - sp).floor() as i32).clamp(0, w);
        let x1 = ((q.x + q.w + sp).ceil() as i32).clamp(0, w);
        // Panelin kesin dolu olan ic bolgesi; uzerine nasilsa cam cizilecek.
        let (ix0, ix1) = ((q.x + rad).ceil() as i32, (q.x + q.w - rad).floor() as i32);
        let (iy0, iy1) = ((q.y + 1.0).ceil() as i32, (q.y + q.h - 1.0).floor() as i32);
        let k = alpha * self.alpha * 255.0;
        let data = self.px.data_mut();
        for y in y0..y1 {
            let py = ((y as f32 + 0.5 - cy).abs() - hh + rad).max(-rad);
            let mut x = x0;
            while x < x1 {
                if y >= iy0 && y < iy1 && x >= ix0 && x < ix1 {
                    x = ix1;
                    continue;
                }
                let pxx = ((x as f32 + 0.5 - cx).abs() - hw + rad).max(-rad);
                let d = (pxx.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt() + pxx.max(py).min(0.0) - rad;
                let t = (1.0 - (d / sp).max(0.0)).max(0.0);
                let a = (k * t * t * t) as u8;
                let i = ((y * w + x) * 4 + 3) as usize;
                if a > data[i] {
                    data[i] = a;
                }
                x += 1;
            }
        }
    }

    /// Sivi cam: arkadaki goruntu kenarda mercek gibi kirilir, kenar isigi yansitir.
    pub fn glass(&mut self, r: Rect, radius: f32, back: &Backdrop, g: &Glass) {
        self.cache.count += 1;
        let q = self.phys(r);
        let a = self.cache.area.get_or_insert([q.x, q.y, q.x + q.w, q.y + q.h]);
        *a = [a[0].min(q.x), a[1].min(q.y), a[2].max(q.x + q.w), a[3].max(q.y + q.h)];
        // Cam karenin ilk cizimiyse sonucu sakla ya da saklanani kullan.
        let key = (self.fresh && self.alpha == 1.0).then(|| {
            let f = |x: f32| x.to_bits();
            let t = g.tint;
            vec![
                self.px.width(), self.px.height(), f(r.x), f(r.y), f(r.w), f(r.h), f(radius), f(self.s),
                f(self.origin.0), f(self.origin.1), f(g.shadow), f(t.3), f(g.clear),
                f(g.lens), f(g.bezel), f(g.blur), f(g.split), f(g.shine), f(g.color), g.bold as u32 + 2 * g.adapt as u32,
                u32::from_be_bytes([0, t.0, t.1, t.2]), u32::from_be_bytes([0, g.dye.0, g.dye.1, g.dye.2]), back.id as u32,
            ]
        });
        if let Some(k) = &key {
            if *k == self.cache.key {
                self.tone = self.lock.or(self.cache.mood).map_or(0.0, |m| m.tone);
                self.cache.under = Some((r, radius, *g, self.tone));
                self.split = true;
                self.fresh = false;
                self.px.data_mut().fill(0);
                return;
            }
        }
        let mood = self.settle(&q, back, g, key.is_some());
        self.tone = mood.tone;
        self.glass_draw(r, radius, back, g, mood);
        if let Some(mut k) = key {
            if self.cache.restless {
                k.clear();
            }
            self.cache.key = k;
            self.cache.data.clear();
            self.cache.data.extend_from_slice(self.px.data_mut());
            self.cache.under = Some((r, radius, *g, self.tone));
            // Bundan sonrasi bos tampona cizilir, bitince camin ustune konur.
            self.split = true;
            self.px.data_mut().fill(0);
        }
    }

    fn glass_draw(&mut self, r: Rect, radius: f32, back: &Backdrop, g: &Glass, mood: Mood) {
        if g.shadow > 0.0 {
            // Genis ve hafif: cam yuzeyde durur, arkasini karartmaz.
            self.shadow(r, radius, 16.0, 0.20 * g.shadow);
        }
        self.touch();
        let q = self.phys(r);
        if q.w <= 0.0 || q.h <= 0.0 || self.alpha <= 0.0 {
            return;
        }
        let s = self.s;
        let (hw, hh) = (q.w / 2.0, q.h / 2.0);
        let half = hw.min(hh);
        let rad = (radius * s).min(half);
        // Buyuk panelin cami daha kalindir: ayni kenar 700 piksellik panelde goze carpmaz.
        let bezel = (g.bezel * s * (1.0 + 1.3 * (half / (320.0 * s)).min(1.0))).min(half).max(1.0);
        // Yon, kosede kivrim cizgisi olmasin diye daha yuvarlak bir sekilden alinir.
        let round = rad.max(bezel);
        let lens = Lens::new(bezel, g.lens);
        // Govdenin tamami buyutur: arkadaki hicbir sey camin disindakiyle ayni hizada durmaz.
        let grow = if g.bold { 0.05 } else { 0.16 };
        let zoom = |half: f32| (grow * g.lens).min(46.0 * s * g.lens / half);
        let (zx, zy) = (zoom(hw), zoom(hh));
        let (cx, cy) = (q.x + hw + self.origin.0, q.y + hh + self.origin.1);
        let reach = round;
        let Some(src) = back.behind(&q, self.origin, g, s, mood.tone) else { return };
        // Koyuluk ve aciklik tek karisima iner.
        let ink = 1.0 - (1.0 - mood.ink) * (1.0 - mood.milk);
        let dark = g.dark();
        let tint = [dark.2, dark.1, dark.0].map(|v| if ink > 0.0 { (v as f32 * mood.ink * (1.0 - mood.milk) + 255.0 * mood.milk) / ink } else { 0.0 });
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let (x0, x1) = ((q.x.floor() as i32).clamp(0, w), ((q.x + q.w).ceil() as i32).clamp(0, w));
        let (y0, y1) = ((q.y.floor() as i32).clamp(0, h), ((q.y + q.h).ceil() as i32).clamp(0, h));
        let (alpha, over, origin) = (self.alpha, g.shadow <= 0.0, self.origin);
        // Isik sol ustten vurur; karsi kosede camin icinden gecen isik daha sonuk parlar.
        const SUN: (f32, f32) = (-0.5, -0.866);
        // Kenarlardan uzaktaki duz orta: orada kirilma yoktur, satir satir hizli okunur.
        let (mx0, mx1) = ((q.x + reach).ceil() as i32, (q.x + q.w - reach).floor() as i32);
        let (my0, my1) = ((q.y + reach).ceil() as i32, (q.y + q.h - reach).floor() as i32);
        let row = |y: i32, line: &mut [u8], mid: &mut Vec<[f32; 3]>| {
            let py = y as f32 + 0.5 - q.y - hh;
            let fall = 1.0 - (py + hh) / q.h;
            let inner = y >= my0 && y < my1 && mx1 > mx0;
            if inner {
                let light = 0.045 * fall * g.shine;
                // Once renk, sonra isik: ikisi tek carpim ve toplama iner.
                let (mul, white) = ((1.0 - ink) * (1.0 - light), 255.0 * light);
                let add = tint.map(|k| k * ink * (1.0 - light) + white);
                let first = cx + (mx0 as f32 + 0.5 + origin.0 - cx) * (1.0 - zx);
                src.row(first, cy + (y as f32 + 0.5 + origin.1 - cy) * (1.0 - zy), mid);
                let keep = 1.0 - if over { alpha } else { 1.0 };
                let out = &mut line[mx0.max(0) as usize * 4..(mx1.min(w)).max(0) as usize * 4];
                let k = src.cell;
                let from = ((first - src.at.0) / k - 0.5).max(0.0);
                let skip = (mx0.max(0) - mx0) as usize;
                let (start, step) = (from - from.floor(), (1.0 - zx) / k);
                for (n, o) in out.chunks_exact_mut(4).enumerate() {
                    let u = (start + (n + skip) as f32 * step).min((mid.len() - 1) as f32);
                    let i = u as i32 as usize;
                    let (a, b, t) = (mid[i], mid[(i + 1).min(mid.len() - 1)], u - i as f32);
                    for c in 0..3 {
                        let v = (a[c] + (b[c] - a[c]) * t) * mul + add[c];
                        o[c] = byte(v * alpha + o[c] as f32 * keep);
                    }
                    o[3] = byte(255.0 * alpha + o[3] as f32 * keep);
                }
            }
            for x in x0..x1 {
                if inner && x >= mx0 && x < mx1 {
                    continue;
                }
                let px = x as f32 + 0.5 - q.x - hw;
                let edge = depth(px, py, hw, hh, rad).0;
                let cover = (edge + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let at = (cx + (x as f32 + 0.5 + origin.0 - cx) * (1.0 - zx), cy + (y as f32 + 0.5 + origin.1 - cy) * (1.0 - zy));
                let (deep, mut n) = (edge, depth(px, py, hw, hh, round).1);
                // Yon ortaya dogru biraz yatar: kenardaki cizgiler paralel uzamaz, mercekteki gibi yelpaze olur.
                let (tx, ty) = (n.0 + 0.32 * px / hw, n.1 + 0.32 * py / hh);
                let l = (tx * tx + ty * ty).sqrt().max(0.001);
                n = (tx / l, ty / l);
                let mut c;
                let mut light = 0.045 * fall * g.shine;
                if deep < bezel {
                    c = lens.look(&src, at, n, deep, 0.14 * g.split);
                    let sun = n.0 * SUN.0 + n.1 * SUN.1;
                    let lobe = (sun * sun) * (sun * sun) * if sun > 0.0 { 1.0 } else { 0.7 };
                    // Her yanda ince parlak bir cizgi; isigin geldigi ve ciktigi koselerde daha parlak.
                    let k = (edge - 0.7 * s) / (0.55 * s);
                    let near = edge < 9.0 * s;
                    let rim = if near && k * k < 14.0 { (-k * k).exp() } else { 0.0 };
                    // Hemen icinde yumusak bir aydinlik: pahin kendisi
                    let soft = if near { (-(edge / (2.6 * s)).powi(2)).exp() } else { 0.0 };
                    light += g.shine * (rim * (0.30 + 0.55 * lobe) + soft * (0.10 + 0.16 * lobe));
                } else {
                    c = src.at(at.0, at.1);
                }
                for (v, k) in c.iter_mut().zip(tint) {
                    *v += (k - *v) * ink;
                    *v = (*v + (255.0 - *v) * light.min(1.0)).min(255.0);
                }
                let i = x as usize * 4;
                let a = cover * alpha;
                // Golge govdenin altinda kalmasin: golgeli camda alttaki silinir, ustune eklenmez.
                let keep = 1.0 - if over { a } else { cover };
                for (o, v) in line[i..i + 4].iter_mut().zip([c[0], c[1], c[2], 255.0]) {
                    *o = byte(v * a + *o as f32 * keep);
                }
            }
        };
        if y1 <= y0 {
            return;
        }
        let wide = w as usize * 4;
        let part = &mut self.px.data_mut()[y0 as usize * wide..y1 as usize * wide];
        // Buyuk panelin cizimi cekirdeklere bolunur.
        spread(part, wide, jobs_for((q.w * q.h) as usize), |first, block| {
            let mut mid = Vec::new();
            for (n, line) in block.chunks_exact_mut(wide).enumerate() {
                row(y0 + (first + n) as i32, line, &mut mid);
            }
        });
    }

    /// Yuvarlak koseli ince cerceve.
    pub fn outline(&mut self, r: Rect, radius: f32, width: f32, c: Rgba) {
        if let Some(p) = rounded(self.phys(r), radius * self.s) {
            self.touch();
            let c = self.veil(c);
            let st = Stroke { width: width * self.s, ..Default::default() };
            self.px.stroke_path(&p, &Self::paint(Shader::SolidColor(c.a(self.alpha).sk())), &st, Transform::identity(), None);
        }
    }

    /// Mac tarzi siyah ada govdesi. `lift` 0..1: acildikca golge belirir.
    pub fn notch(&mut self, r: Rect, radius: f32, ear: f32, lift: f32) {
        self.tone = 0.0;
        if lift > 0.01 {
            self.shadow(r, radius, 16.0, 0.5 * lift);
        }
        if let Some(p) = notch(self.phys(r), radius * self.s, ear * self.s) {
            self.fill_path(&p, Shader::SolidColor(BLACK.a(self.alpha).sk()), Transform::identity());
        }
    }

    /// Ince ilerleme halkasi; `f` 0..1, saat 12'den baslar.
    pub fn ring(&mut self, center: (f32, f32), radius: f32, width: f32, f: f32, track: Rgba, c: Rgba) {
        if self.alpha <= 0.0 {
            return;
        }
        self.touch();
        let (cx, cy, r) = (center.0 * self.s, center.1 * self.s, radius * self.s);
        let st = Stroke { width: width * self.s, line_cap: tiny_skia::LineCap::Round, ..Default::default() };
        for (part, col) in [(1.0f32, self.veil(track)), (f.clamp(0.0, 1.0), self.ink(c))] {
            if part <= 0.004 {
                continue;
            }
            let n = (part * 48.0).ceil().max(2.0) as usize;
            let mut b = PathBuilder::new();
            for i in 0..=n {
                let a = std::f32::consts::TAU * part * i as f32 / n as f32;
                let (x, y) = (cx + r * a.sin(), cy - r * a.cos());
                if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
            }
            if let Some(p) = b.finish() {
                let sh = Shader::SolidColor(col.a(self.alpha).sk());
                self.px.stroke_path(&p, &Self::paint(sh), &st, Transform::identity(), None);
            }
        }
    }

    /// Yuvarlak uclu cizgi.
    pub fn line(&mut self, pts: &[(f32, f32)], width: f32, c: Rgba) {
        if self.alpha <= 0.0 || pts.len() < 2 {
            return;
        }
        self.touch();
        let c = self.ink(c);
        let mut b = PathBuilder::new();
        for (n, p) in pts.iter().enumerate() {
            let (x, y) = (p.0 * self.s, p.1 * self.s);
            if n == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        if let Some(p) = b.finish() {
            let st = Stroke { width: width * self.s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            self.px.stroke_path(&p, &Self::paint(Shader::SolidColor(c.a(self.alpha).sk())), &st, Transform::identity(), None);
        }
    }

    /// Koseleri verilen kapali alan, yukaridan asagi renk gecisli.
    pub fn area(&mut self, pts: &[(f32, f32)], top: Rgba, bottom: Rgba) {
        let mut b = PathBuilder::new();
        for (n, p) in pts.iter().enumerate() {
            let (x, y) = (p.0 * self.s, p.1 * self.s);
            if n == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        b.close();
        let Some(p) = b.finish().filter(|_| self.alpha > 0.0) else { return };
        let k = p.bounds();
        let q = Rect::new(k.x(), k.y(), k.width(), k.height().max(0.5));
        if let Some(g) = gradient(q, top.a(self.alpha), bottom.a(self.alpha)) {
            self.fill_path(&p, g, Transform::identity());
        }
    }

    /// Birim boydaki (-0.5..0.5) sekli `at` ortasina, `size` boyunda ve `turn` radyan donuk cizer.
    pub fn shape(&mut self, p: &Path, at: (f32, f32), size: f32, turn: f32, c: Rgba) {
        if self.alpha <= 0.0 {
            return;
        }
        let k = size * self.s;
        let t = Transform::from_rotate(turn.to_degrees()).post_scale(k, k).post_translate(at.0 * self.s, at.1 * self.s);
        self.fill_path(p, Shader::SolidColor(c.a(self.alpha).sk()), t);
    }

    /// Ortasi parlak, kenarina dogru sonen isik.
    pub fn glow(&mut self, at: (f32, f32), radius: f32, c: Rgba) {
        let c = c.a(self.alpha);
        let (x, y, r) = (at.0 * self.s, at.1 * self.s, radius * self.s);
        if c.3 <= 0.002 || r < 0.5 {
            return;
        }
        self.touch();
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let (x0, x1) = (((x - r).floor() as i32).max(0), ((x + r).ceil() as i32).min(w));
        let (y0, y1) = (((y - r).floor() as i32).max(0), ((y + r).ceil() as i32).min(h));
        let col = [c.2 as u32, c.1 as u32, c.0 as u32, 255];
        let data = self.px.data_mut();
        for py in y0..y1 {
            let dy = (py as f32 + 0.5 - y) / r;
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - x) / r;
                let d = dx * dx + dy * dy;
                if d >= 1.0 {
                    continue;
                }
                // Ortada tam, yolun yarisinda ucte bir, kenarda sifir
                let d = d.sqrt();
                let k = if d < 0.45 { 1.0 - d * (0.64 / 0.45) } else { 0.36 * (1.0 - d) / 0.55 };
                let a = (k * c.3 * 255.0) as u32;
                let i = ((py * w + px) * 4) as usize;
                for (o, v) in data[i..i + 4].iter_mut().zip(col) {
                    *o = ((v * a + *o as u32 * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }

    /// Cizilenleri verilen yuvarlak koseli alanla sinirlar: isik gibi tasan seyler icin.
    pub fn glow_in(&mut self, r: Rect, corner: f32, at: (f32, f32), radius: f32, c: Rgba) {
        let c = c.a(self.alpha);
        let (p, q) = (Point::from_xy(at.0 * self.s, at.1 * self.s), self.phys(r));
        let stops = vec![GradientStop::new(0.0, c.sk()), GradientStop::new(0.45, c.a(0.36).sk()), GradientStop::new(1.0, c.a(0.0).sk())];
        let g = RadialGradient::new(p, 0.0, p, radius * self.s, stops, SpreadMode::Pad, Transform::identity());
        if let (Some(g), Some(k)) = (g.filter(|_| c.3 > 0.002), rounded(q, corner * self.s)) {
            self.fill_path(&k, g, Transform::identity());
        }
    }

    pub fn icon(&mut self, icon: Icon, center: (f32, f32), size: f32, c: Rgba) {
        self.sign(Sign::Icon(icon), center, size, c);
    }

    /// Pil isareti; ici gercek yuzde kadar dolar.
    pub fn battery(&mut self, center: (f32, f32), size: f32, percent: u8, charging: bool, c: Rgba) {
        self.sign(Sign::battery(percent, charging), center, size, c);
    }

    fn sign(&mut self, sign: Sign, center: (f32, f32), size: f32, c: Rgba) {
        if self.alpha <= 0.0 || size <= 0.0 {
            return;
        }
        self.touch();
        let c = self.ink(c).a(self.alpha);
        let (m, x0, y0) = crate::svg::cover(sign, size * self.s, (center.0 - size / 2.0) * self.s, (center.1 - size / 2.0) * self.s);
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let col = [c.2 as u32, c.1 as u32, c.0 as u32, 255];
        let a256 = (c.3 * 256.0) as u32;
        let data = self.px.data_mut();
        for (y, row) in m.px.chunks_exact(m.n).enumerate() {
            let y = y0 + y as i32;
            if y < 0 || y >= h {
                continue;
            }
            for (x, v) in row.iter().enumerate() {
                let (x, a) = (x0 + x as i32, *v as u32 * a256 / 256);
                if a == 0 || x < 0 || x >= w {
                    continue;
                }
                let i = ((y * w + x) * 4) as usize;
                for (d, k) in data[i..i + 4].iter_mut().zip(col) {
                    *d = ((k * a + *d as u32 * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }

    /// Uygulama simgesi: buyuk asli bir kez, cizilecegi boya indirilir. Dururken piksel piksel oturur,
    /// buyurken bir ust boydan yumusak kuculur; hicbir boyda gerilip bulaniklasmaz.
    pub fn picture(&mut self, img: &std::sync::Arc<Pixmap>, r: Rect) {
        let q = self.phys(r);
        let (n, has) = (q.w.round() as u32, img.width().min(img.height()));
        if self.alpha <= 0.0 || n == 0 {
            return;
        }
        // Tam sayi boyda duruyorsa tam o boy; hareket ederken 32, 64, 128... arasindan bir ust boy.
        let still = (q.w - q.w.round()).abs() < 0.02;
        let want = if still { n } else { n.next_power_of_two().max(32) };
        if img.width() != img.height() || want >= has {
            return self.image(img.as_ref().as_ref(), r, 0.0);
        }
        let map = SIZES.with_borrow_mut(|m| {
            if m.len() > 200 {
                m.retain(|_, s| s.of.strong_count() > 0);
            }
            let s = m.entry(std::sync::Arc::as_ptr(img) as usize).or_insert_with(|| Sizes { of: std::sync::Arc::downgrade(img), all: Vec::new() });
            if s.of.strong_count() == 0 {
                // Ayni adrese yeni bir simge gelmis.
                *s = Sizes { of: std::sync::Arc::downgrade(img), all: Vec::new() };
            }
            if !s.all.iter().any(|a| a.0 == want) {
                if s.all.len() >= 8 {
                    s.all.remove(0);
                }
                s.all.push((want, resample(img, want)?));
            }
            s.all.iter().find(|a| a.0 == want).map(|a| a.1.clone())
        });
        let Some(map) = map else { return };
        let at = if still { Rect::new(q.x.round() / self.s, q.y.round() / self.s, n as f32 / self.s, n as f32 / self.s) } else { r };
        self.image(map.as_ref(), at, 0.0);
    }

    /// Renkli simge (`art.rs`); `size` duz simgeninkiyle ayni gorunur boyu verir.
    pub fn art(&mut self, a: crate::art::Art, at: (f32, f32), size: f32) {
        let z = size * 1.1;
        self.picture(&crate::art::get(a), Rect::new(at.0 - z / 2.0, at.1 - z / 2.0, z, z));
    }

    /// Hava durumu simgesi: renklisi varsa o, yoksa duz olani.
    pub fn sky(&mut self, i: Icon, at: (f32, f32), size: f32, c: Rgba) {
        match crate::art::sky(i) {
            Some(a) => self.art(a, at, size * 1.08),
            None => self.icon(i, at, size, c),
        }
    }

    /// Resmi `r` icine, kosesi yuvarlak cizer. Resim BGRA olmali.
    pub fn image(&mut self, img: PixmapRef<'_>, r: Rect, radius: f32) {
        if self.alpha <= 0.0 {
            return;
        }
        let q = self.phys(r);
        let (sx, sy) = (q.w / img.width() as f32, q.h / img.height() as f32);
        // Bire bir ciziliyorsa piksel izgarasina oturt: hem en net hem en hizli yol.
        let exact = (sx - 1.0).abs() < 0.001 && (sy - 1.0).abs() < 0.001;
        let (x, y) = if exact { (q.x.round(), q.y.round()) } else { (q.x, q.y) };
        let f = if exact { FilterQuality::Nearest } else { FilterQuality::Bilinear };
        let t = Transform::from_scale(sx, sy).post_translate(x, y);
        let pat = Pattern::new(img, SpreadMode::Pad, f, self.alpha, t);
        if let Some(p) = rounded(Rect::new(x, y, q.w, q.h), radius * self.s) {
            self.fill_path(&p, pat, Transform::identity());
        }
    }

    /// Yazinin sol kenari `x`, dikey ortasi `cy`.
    pub fn draw(&mut self, line: &Line, x: f32, cy: f32, c: Rgba) {
        self.draw_swept(line, x, cy, c, None);
    }

    /// `sweep`: (yer, yumusaklik, sonuk): o yerin solu tam, sagi `sonuk` kadar gorunur.
    pub fn draw_swept(&mut self, line: &Line, x: f32, cy: f32, c: Rgba, sweep: Option<(f32, f32, f32)>) {
        if self.alpha <= 0.0 {
            return;
        }
        self.touch();
        let c = self.ink(c).a(self.alpha);
        // Urbanist'te buyuk harf yuksekligi ~0.70em; ortalamayi buna gore yap.
        let base = (cy * self.s + line.size * 0.35).round() as i32;
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let col = [c.2 as u32, c.1 as u32, c.0 as u32, 255];
        let a256 = (c.3 * 256.0) as u32;
        let s = self.s;
        let part = |px: i32| match sweep {
            Some((at, soft, dim)) => {
                let t = ((at - px as f32 / s) / soft.max(0.1) + 0.5).clamp(0.0, 1.0);
                ((dim + (1.0 - dim) * t) * a256 as f32) as u32
            }
            None => a256,
        };
        let data = self.px.data_mut();
        for g in &line.glyphs {
            let fx = x * self.s + g.x;
            let sub = ((fx - fx.floor()) * 4.0) as u8;
            let Some(gl) = self.text.glyph(g, line.size, sub.min(3)) else { continue };
            let (gx, gy) = (fx.floor() as i32 + gl.left, base - gl.top);
            for row in 0..gl.h as i32 {
                let y = gy + row;
                if y < 0 || y >= h {
                    continue;
                }
                for cx in 0..gl.w as i32 {
                    let px = gx + cx;
                    if px < 0 || px >= w {
                        continue;
                    }
                    let a = gl.alpha[(row * gl.w as i32 + cx) as usize] as u32 * part(px) / 256;
                    if a == 0 {
                        continue;
                    }
                    let i = ((y * w + px) * 4) as usize;
                    for k in 0..4 {
                        let d = data[i + k] as u32;
                        data[i + k] = ((col[k] * a + d * (255 - a) + 127) / 255) as u8;
                    }
                }
            }
        }
    }

    pub fn label(&mut self, s: &str, x: f32, cy: f32, size: f32, w: Weight, c: Rgba) -> f32 {
        let l = self.text.line(s, size * self.s, w);
        self.draw(&l, x, cy, c);
        l.width / self.s
    }

    pub fn label_fit(&mut self, s: &str, x: f32, cy: f32, size: f32, w: Weight, c: Rgba, max: f32) -> f32 {
        let l = self.text.line_fit(s, size * self.s, w, max * self.s);
        self.draw(&l, x, cy, c);
        l.width / self.s
    }

    /// Icindeki yazilar kullanicinindir (sarki, dosya, not): baska dile cevrilmez.
    pub fn own<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let old = std::mem::replace(&mut self.text.own, true);
        let r = f(self);
        self.text.own = old;
        r
    }

    /// Hicbir sey cizmeden calistirir; yazilarin enini olcmek icin.
    pub fn dry<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let old = std::mem::replace(&mut self.alpha, 0.0);
        let r = f(self);
        self.alpha = old;
        r
    }

    pub fn with_alpha(&mut self, a: f32, f: impl FnOnce(&mut Self)) {
        let old = self.alpha;
        self.alpha = old * a.clamp(0.0, 1.0);
        if self.alpha > 0.004 {
            f(self);
        }
        self.alpha = old;
    }
}

impl Drop for Canvas<'_> {
    fn drop(&mut self) {
        if !self.split {
            self.cache.under = self.cache.under.filter(|_| self.cache.count == 0 && !self.cache.layer.is_empty());
            return;
        }
        let px = self.px.data_mut();
        if self.cache.count == 1 {
            self.cache.layer.clear();
            self.cache.layer.extend_from_slice(px);
        } else {
            self.cache.under = None;
        }
        for (o, d) in px.chunks_exact_mut(4).zip(self.cache.data.chunks_exact(4)) {
            let k = 255 - o[3] as u32;
            if k == 255 {
                o.copy_from_slice(d);
            } else if k > 0 {
                (0..4).for_each(|i| o[i] = (o[i] as u32 + (d[i] as u32 * k + 127) / 255).min(255) as u8);
            }
        }
    }
}

/// `top` resmini `px`in ustune koyar; ikisi de alfa ile carpilmis.
fn over(top: &[u8], px: &mut [u8]) {
    for (o, t) in px.chunks_exact_mut(4).zip(top.chunks_exact(4)) {
        let k = 255 - t[3] as u32;
        if k == 0 {
            o.copy_from_slice(t);
        } else if k < 255 {
            (0..4).for_each(|i| o[i] = (t[i] as u32 + (o[i] as u32 * k + 127) / 255).min(255) as u8);
        }
    }
}

fn gradient(q: Rect, top: Rgba, bottom: Rgba) -> Option<Shader<'static>> {
    LinearGradient::new(
        Point::from_xy(q.x, q.y),
        Point::from_xy(q.x, q.y + q.h),
        vec![GradientStop::new(0.0, top.sk()), GradientStop::new(1.0, bottom.sk())],
        SpreadMode::Pad,
        Transform::identity(),
    )
}

/// RGBA <-> BGRA.
#[cfg_attr(windows, allow(dead_code))]
pub fn swap_rb(data: &mut [u8]) {
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
}


/// SVG dosyalarindaki `d` degerini okur.
pub fn parse_svg(d: &str) -> Path {
    let mut b = PathBuilder::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    let mut cmd = b' ';
    let (mut x, mut y, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32);
    let mut last: Option<(u8, f32, f32)> = None; // S/T icin onceki kontrol noktasi

    fn skip(b: &[u8], i: &mut usize) {
        while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') {
            *i += 1;
        }
    }
    fn num(b: &[u8], i: &mut usize) -> f32 {
        skip(b, i);
        let st = *i;
        if *i < b.len() && matches!(b[*i], b'-' | b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < b.len() {
            match b[*i] {
                b'0'..=b'9' => {}
                b'.' if !dot => dot = true,
                b'e' | b'E' => {
                    if matches!(b.get(*i + 1), Some(b'-' | b'+')) {
                        *i += 1;
                    }
                }
                _ => break,
            }
            *i += 1;
        }
        std::str::from_utf8(&b[st..*i]).unwrap_or("").parse().unwrap_or(0.0)
    }
    fn flag(b: &[u8], i: &mut usize) -> bool {
        skip(b, i);
        let f = b.get(*i) == Some(&b'1');
        *i += 1;
        f
    }

    loop {
        skip(bytes, &mut i);
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
        } else if cmd == b' ' {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
        let mut n = || num(bytes, &mut i);
        let mut ctrl = None;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                (x, y) = (ox + n(), oy + n());
                (sx, sy) = (x, y);
                b.move_to(x, y);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                (x, y) = (ox + n(), oy + n());
                b.line_to(x, y);
            }
            b'H' => {
                x = ox + n();
                b.line_to(x, y);
            }
            b'V' => {
                y = oy + n();
                b.line_to(x, y);
            }
            b'C' => {
                let (a, c, e, f) = (ox + n(), oy + n(), ox + n(), oy + n());
                (x, y) = (ox + n(), oy + n());
                b.cubic_to(a, c, e, f, x, y);
                ctrl = Some((b'C', e, f));
            }
            b'S' => {
                let (a, c) = match last {
                    Some((b'C', px, py)) => (2.0 * x - px, 2.0 * y - py),
                    _ => (x, y),
                };
                let (e, f) = (ox + n(), oy + n());
                (x, y) = (ox + n(), oy + n());
                b.cubic_to(a, c, e, f, x, y);
                ctrl = Some((b'C', e, f));
            }
            b'Q' => {
                let (a, c) = (ox + n(), oy + n());
                (x, y) = (ox + n(), oy + n());
                b.quad_to(a, c, x, y);
            }
            b'A' => {
                let (rx, ry, rot) = (n(), n(), n());
                let (large, sweep) = (flag(bytes, &mut i), flag(bytes, &mut i));
                let (ex, ey) = (ox + num(bytes, &mut i), oy + num(bytes, &mut i));
                arc(&mut b, (x, y), (rx, ry), rot, large, sweep, (ex, ey));
                (x, y) = (ex, ey);
            }
            b'Z' => {
                b.close();
                (x, y) = (sx, sy);
                cmd = b' ';
            }
            _ => break,
        }
        last = ctrl;
    }
    b.finish().unwrap_or_else(|| PathBuilder::from_rect(tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()))
}

/// SVG yayini bezier egrilerine cevirir (SVG 1.1, ek F.6).
fn arc(b: &mut PathBuilder, p0: (f32, f32), r: (f32, f32), rot: f32, large: bool, sweep: bool, p1: (f32, f32)) {
    let (mut rx, mut ry) = (r.0.abs() as f64, r.1.abs() as f64);
    let (x0, y0, x1, y1) = (p0.0 as f64, p0.1 as f64, p1.0 as f64, p1.1 as f64);
    if rx < 1e-6 || ry < 1e-6 || (x0 == x1 && y0 == y1) {
        b.line_to(p1.0, p1.1);
        return;
    }
    let (sn, cs) = (rot as f64).to_radians().sin_cos();
    let (dx, dy) = ((x0 - x1) / 2.0, (y0 - y1) / 2.0);
    let (xp, yp) = (cs * dx + sn * dy, -sn * dx + cs * dy);
    let l = (xp / rx).powi(2) + (yp / ry).powi(2);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let num = (rx * ry).powi(2) - (rx * yp).powi(2) - (ry * xp).powi(2);
    let den = (rx * yp).powi(2) + (ry * xp).powi(2);
    let mut k = (num / den).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let (cxp, cyp) = (k * rx * yp / ry, -k * ry * xp / rx);
    let (cx, cy) = (cs * cxp - sn * cyp + (x0 + x1) / 2.0, sn * cxp + cs * cyp + (y0 + y1) / 2.0);
    let a0 = ((yp - cyp) / ry).atan2((xp - cxp) / rx);
    let a1 = ((-yp - cyp) / ry).atan2((-xp - cxp) / rx);
    let mut da = a1 - a0;
    let tau = std::f64::consts::TAU;
    if sweep && da < 0.0 {
        da += tau;
    } else if !sweep && da > 0.0 {
        da -= tau;
    }
    let n = (da.abs() / (tau / 4.0)).ceil().max(1.0);
    let step = da / n;
    let t = 4.0 / 3.0 * (step / 4.0).tan();
    let pt = |a: f64, ex: f64, ey: f64| {
        let (px, py) = (rx * (a.cos() + ex), ry * (a.sin() + ey));
        ((cs * px - sn * py + cx) as f32, (sn * px + cs * py + cy) as f32)
    };
    for j in 0..n as i32 {
        let (s, e) = (a0 + step * j as f64, a0 + step * (j + 1) as f64);
        let c1 = pt(s, -t * s.sin(), t * s.cos());
        let c2 = pt(e, t * e.sin(), -t * e.cos());
        let en = pt(e, 0.0, 0.0);
        b.cubic_to(c1.0, c1.1, c2.0, c2.1, en.0, en.1);
    }
}

/// Yuvarlak koseli dikdortgenin icinde kenara uzaklik (disarida eksi) ve en yakin kenarin yonu.
/// `x`, `y` ortaya goredir.
fn depth(x: f32, y: f32, hw: f32, hh: f32, rad: f32) -> (f32, (f32, f32)) {
    let (ax, ay) = (x.abs() - (hw - rad), y.abs() - (hh - rad));
    if ax > 0.0 && ay > 0.0 {
        let l = (ax * ax + ay * ay).sqrt();
        return (rad - l, (ax / l * x.signum(), ay / l * y.signum()));
    }
    if ax > ay { (rad - ax, (x.signum(), 0.0)) } else { (rad - ay, (0.0, y.signum())) }
}

/// Camin kenari: ceyrek daire kesitli kalin pah. Acik kaynak ornekler (Kyant/AndroidLiquidGlass,
/// shuding/liquid-glass) gibi hesaplanir: kayma en dista en cok, `bezel` kadar icerde sifirdir.
/// Kenar camin icindekini aynalar: arkadaki sekil kenara yaklasinca kivrilip geri doner.
struct Lens {
    /// 1 / kenar kalinligi
    scale: f32,
    /// En distaki kayma
    most: f32,
}

impl Lens {
    fn new(bezel: f32, power: f32) -> Self {
        Self { scale: 1.0 / bezel, most: bezel * power * 1.9 }
    }

    /// Kenardan `d` icerdeki nokta kac piksel daha iceriyi gosterir?
    fn at(&self, d: f32) -> f32 {
        let t = (1.0 - d * self.scale).clamp(0.0, 1.0);
        self.most * (1.0 - (1.0 - t * t).sqrt())
    }

    /// Kenardaki bir piksel arkadaki genisce bir seridi gosterir; seridin tamami okunup ortalanir,
    /// yoksa kenar tirtikli cikar. `split`: kirmizi az, mavi cok kirilir.
    #[inline]
    fn look(&self, src: &Behind, p: (f32, f32), n: (f32, f32), deep: f32, split: f32) -> [f32; 3] {
        let wide = (1.0 + self.at(deep + 0.5) - self.at(deep - 0.5)).abs().max(1.0);
        // Bulanik goruntude komsu pikseller zaten birbirine yakindir: seyrek okumak yeter.
        let taps = ((wide / (1.0 + src.soft)).ceil() as usize).clamp(1, 7);
        let apart = split > 0.002 && self.at(deep) * split > 0.25 + 0.3 * src.soft;
        // Resmin kendi piksellerinde: baslangic ve bir ekran pikselinin adimi
        let (u, v) = src.spot(p.0, p.1);
        let (du, dv) = (n.0 * src.scale, n.1 * src.scale);
        let mut sum = [0.0f32; 3];
        let part = 1.0 / taps as f32;
        for i in 0..taps {
            let o = (i as f32 + 0.5) * part - 0.5;
            let far = self.at(deep + o);
            if apart {
                // Uc renk uc ayri yerden gelir; her yerden yalnizca kendi rengi okunur.
                for (c, k) in [(0, 1.0 + split), (1, 1.0), (2, 1.0 - split)] {
                    let d = o + far * k;
                    sum[c] += src.one(u - du * d, v - dv * d, c);
                }
            } else {
                let d = o + far;
                let c = src.pick(u - du * d, v - dv * d);
                (0..3).for_each(|j| sum[j] += c[j]);
            }
        }
        sum.map(|v| v * part)
    }
}

/// Camin altindaki parca: boyanmis ve bulaniklastirilmis.
struct Behind {
    map: Pixmap,
    cell: f32,
    /// 1 / cell
    scale: f32,
    /// Bulanikligin yaricapi, ekran pikseli
    soft: f32,
    /// Sol ust kosesi, ekran pikseli
    at: (f32, f32),
}

impl Behind {
    /// `y` satirinin `x`ten sonraki pikselleri, dikeyde yumusatilmis; yatayi okuyan yapar.
    fn row(&self, x: f32, y: f32, out: &mut Vec<[f32; 3]>) {
        let k = self.cell;
        let (w, h) = (self.map.width() as usize, self.map.height() as usize);
        let v = ((y - self.at.1) / k - 0.5).clamp(0.0, (h - 1) as f32);
        let (y0, fy) = (v as usize, v - v.floor());
        let y1 = (y0 + 1).min(h - 1);
        let x0 = (((x - self.at.0) / k - 0.5).max(0.0) as usize).min(w - 1);
        let line = |y: usize| self.map.data()[(y * w + x0) * 4..(y + 1) * w * 4].chunks_exact(4);
        out.clear();
        out.extend(line(y0).zip(line(y1)).map(|(a, b)| std::array::from_fn(|c| a[c] as f32 + (b[c] as f32 - a[c] as f32) * fy)));
    }

    /// Ekrandaki noktanin resimdeki yeri
    #[inline]
    fn spot(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.at.0) * self.scale - 0.5, (y - self.at.1) * self.scale - 0.5)
    }

    /// Ekrandaki noktanin rengi (B, G, R), komsulariyla yumusatilmis.
    #[inline]
    fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let (u, v) = self.spot(x, y);
        self.pick(u, v)
    }

    /// Okunacak dort pikselin ilki, saga ve asagi adim, dordunun paylari.
    #[inline]
    fn four(&self, u: f32, v: f32) -> (&[u8], usize, usize, [f32; 4]) {
        let (w, h) = (self.map.width() as usize, self.map.height() as usize);
        let (right, low) = ((w - 1) as f32, (h - 1) as f32);
        let share = |fx: f32, fy: f32| {
            let e = fx * fy;
            [1.0 - fx - fy + e, fx - e, fy - e, e]
        };
        if u >= 0.0 && v >= 0.0 && u < right && v < low {
            // Guvenli: iki deger de resmin icinde. Neredeyse butun okumalar buradan gecer.
            let (x, y) = unsafe { (u.to_int_unchecked::<i32>(), v.to_int_unchecked::<i32>()) };
            let i = (y as usize * w + x as usize) * 4;
            return (&self.map.data()[i..i + w * 4 + 8], 4, w * 4, share(u - x as f32, v - y as f32));
        }
        // Ekranin disina bakan kenar, son pikseli uzatmak yerine goruntuyu aynalar.
        let turn = |v: f32, top: f32| (if v < 0.0 { -v } else if v > top { 2.0 * top - v } else { v }).clamp(0.0, top);
        let (u, v) = (turn(u, right), turn(v, low));
        let (x, y) = (u as usize, v as usize);
        let (dx, dy) = (if x + 1 < w { 4 } else { 0 }, if y + 1 < h { w * 4 } else { 0 });
        let i = (y * w + x) * 4;
        (&self.map.data()[i..i + dx + dy + 4], dx, dy, share(u - x as f32, v - y as f32))
    }

    /// Resmin (u, v) noktasindaki renk
    #[inline]
    fn pick(&self, u: f32, v: f32) -> [f32; 3] {
        let (d, dx, dy, k) = self.four(u, v);
        let at = |i: usize| -> [f32; 3] {
            let p = &d[i..i + 4];
            [p[0] as f32, p[1] as f32, p[2] as f32]
        };
        let (a, b, c, e) = (at(0), at(dx), at(dy), at(dx + dy));
        std::array::from_fn(|i| a[i] * k[0] + b[i] * k[1] + c[i] * k[2] + e[i] * k[3])
    }

    /// Yalnizca `c`. renk
    #[inline]
    fn one(&self, u: f32, v: f32, c: usize) -> f32 {
        let (d, dx, dy, k) = self.four(u, v);
        d[c] as f32 * k[0] + d[dx + c] as f32 * k[1] + d[dy + c] as f32 * k[2] + d[dx + dy + c] as f32 * k[3]
    }
}

impl Glass {
    /// Camin kendi koyu rengi. Boya kapaliyken renksizdir.
    fn dark(&self) -> Rgba {
        let t = self.tint;
        let l = luma(t.0 as f32, t.1 as f32, t.2 as f32) as u8;
        crate::theme::mix(Rgba(l, l, l.saturating_add(1), t.3), t, self.color)
    }

    /// 0 = dolgun buzlu cam, 1 = saf cam
    fn pure(&self) -> f32 {
        (self.clear / 0.9).clamp(0.0, 1.0)
    }

    /// Goruntunun bir pikseli (0..255), temanin tonuna boyanmis. Acik koyu farki kalir; en koyu
    /// yer camin kendi rengi, en acik yer vurgu rengidir. Saf cam rengi yalnizca biraz canlandirir.
    fn dyed(&self, r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        let l = luma(r, g, b);
        let (t, dye) = (0.14 + 0.86 * l / 255.0, 0.88 * self.color);
        let f = |own: f32, dark: u8, bright: u8| {
            let own = (l + (own - l) * if self.bold { 1.05 } else { 1.22 }).clamp(0.0, 255.0);
            own + (dark as f32 + (bright as f32 - dark as f32) * t - own) * dye
        };
        (f(r, self.tint.0, self.dye.0), f(g, self.tint.1, self.dye.1), f(b, self.tint.2, self.dye.2))
    }

    /// `light` parlakligindaki goruntu boyaninca ne kadar parlak olur? 0..1
    fn dyed_light(&self, light: f32) -> f32 {
        let v = light * 255.0;
        let (r, g, b) = self.dyed(v, v, v);
        luma(r, g, b) / 255.0
    }
}

/// `Glass::dyed` ve ardindan gelen acma/kisma, satir satir. Pikseller sekizer sekizer islenir; derleyici
/// bunu islemcinin toplu komutlarina cevirir.
struct Dye {
    glass: Glass,
    lift: f32,
    damp: f32,
}

impl Dye {
    const N: usize = 8;

    fn new(g: &Glass, lift: f32, damp: f32) -> Self {
        Self { glass: *g, lift, damp }
    }

    /// `c`: mavi, yesil, kirmizi; yerinde boyanir.
    #[inline(always)]
    fn eight(&self, c: &mut [[f32; Self::N]; 3]) {
        let g = &self.glass;
        let (dye, sat) = (0.88 * g.color, if g.bold { 1.05 } else { 1.22 });
        let ends = [(g.tint.2, g.dye.2), (g.tint.1, g.dye.1), (g.tint.0, g.dye.0)].map(|(a, b)| (a as f32, b as f32 - a as f32));
        let light = |c: &[[f32; Self::N]; 3]| -> [f32; Self::N] { std::array::from_fn(|i| c[2][i] * 0.3 + c[1][i] * 0.59 + c[0][i] * 0.11) };
        let l = light(c);
        for (v, (dark, more)) in c.iter_mut().zip(ends) {
            for i in 0..Self::N {
                let own = l[i] + (v[i] - l[i]) * sat;
                let own = if own < 0.0 { 0.0 } else { own };
                let own = if own > 255.0 { 255.0 } else { own };
                v[i] = own + (dark + more * (0.14 + 0.86 / 255.0 * l[i]) - own) * dye;
            }
        }
        let l = light(c);
        for v in c.iter_mut() {
            for i in 0..Self::N {
                let k = l[i] / 255.0;
                v[i] = (v[i] + (255.0 - v[i]) * (self.lift * (1.0 - k))) * (1.0 - self.damp * k * k);
            }
        }
    }

    fn row(&self, src: &[u8], out: &mut [u8]) {
        for (s, o) in src.chunks(4 * Self::N).zip(out.chunks_mut(4 * Self::N)) {
            let mut c = [[0.0f32; Self::N]; 3];
            for (i, p) in s.chunks_exact(4).enumerate() {
                (c[0][i], c[1][i], c[2][i]) = (p[0] as f32, p[1] as f32, p[2] as f32);
            }
            self.eight(&mut c);
            for (i, o) in o.chunks_exact_mut(4).enumerate() {
                o.copy_from_slice(&[byte(c[0][i]), byte(c[1][i]), byte(c[2][i]), 255]);
            }
        }
    }

    /// Satirin kendisini boyar.
    fn own(&self, line: &mut [u8]) {
        for o in line.chunks_mut(4 * Self::N) {
            let mut s = [0u8; 4 * Self::N];
            s[..o.len()].copy_from_slice(o);
            self.row(&s[..o.len()], o);
        }
    }
}

/// 0..255 arasi bir deger en yakin bayta. `as u8` tasmayi denetledigi icin toplu isi yavaslatir.
#[inline(always)]
fn byte(v: f32) -> u8 {
    debug_assert!((-0.5..255.6).contains(&v), "{v}");
    // Guvenli: deger her zaman i32'ye sigar.
    (unsafe { (v + 0.5).to_int_unchecked::<i32>() }) as u8
}

fn luma(r: f32, g: f32, b: f32) -> f32 {
    r * 0.3 + g * 0.59 + b * 0.11
}

/// Camin o anki hali
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mood {
    /// 0 = yazilar beyaz, 1 = yazilar koyu
    tone: f32,
    /// Camin kendi koyu renginden ne kadar katilir?
    ink: f32,
    /// Ne kadar beyaz katilir?
    milk: f32,
}

impl Mood {
    /// `low`, `high`: arkanin en koyu ve en parlak ceyregi. Yazi her yerde okunsun: beyaz yazida cam
    /// parlak yere gore koyulasir, koyu yazida koyu yere gore acilir.
    fn of(g: &Glass, low: f32, high: f32, light: bool) -> Self {
        if light {
            let least = if g.bold { 0.52 } else { 0.62 };
            let dyed = g.dyed_light(low);
            return Self { tone: 1.0, ink: 0.0, milk: ((least - dyed) / (1.0 - dyed)).clamp(0.24 + 0.70 * (1.0 - g.pure()), 0.95) };
        }
        Self { tone: 0.0, ink: readable(g, high), milk: 0.05 * g.pure() }
    }
    fn far(&self, o: &Self) -> f32 {
        (self.tone - o.tone).abs().max((self.ink - o.ink).abs()).max((self.milk - o.milk).abs())
    }
    fn toward(&self, o: &Self, t: f32) -> Self {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Self { tone: f(self.tone, o.tone), ink: f(self.ink, o.ink), milk: f(self.milk, o.milk) }
    }
}

/// Beyaz yazi her goruntunun ustunde okunsun: arkasi parlaksa cam gerektigi kadar koyulasir.
/// Camin kendi renginden ne kadar katilacagini dondurur, 0..1.
fn readable(g: &Glass, light: f32) -> f32 {
    let most = 0.36 + if g.bold { 0.30 } else { 0.10 } * g.pure();
    let ink = luma(g.tint.0 as f32, g.tint.1 as f32, g.tint.2 as f32) / 255.0;
    // Saydamlik 0: arkasi secilmeyen dolu yuzey. Koyuluk ayari arada kalan degerlerde ekler.
    let base = (1.0 - g.pure()) * (0.95 + g.tint.3 * 0.05) + g.tint.3 * 0.4 * g.pure() * (1.0 - g.pure());
    // Gercek dock arkasini hafifce koyultur; beyaz nokta ve ayrac boyle secilir.
    let base = if g.bold { base.max(0.20) } else { base };
    let dyed = g.dyed_light(light);
    if dyed <= most || dyed <= ink {
        return base;
    }
    base.max((dyed - most) / (dyed - ink)).min(0.98)
}

impl Backdrop {
    /// Verilen alanin altindaki parca, boyanmis ve bulaniklastirilmis.
    fn behind(&self, r: &Rect, origin: (f32, f32), g: &Glass, s: f32, tone: f32) -> Option<Behind> {
        let cell = self.cell as f32;
        // Cok bulanik cam yari boyda okunur: goz farki gormez, is dortte bire iner.
        let f = if self.cell == 1 && g.blur * 11.0 * s >= 3.0 { 2 } else { 1i32 };
        let blur = (g.blur.clamp(0.0, 1.0) * 11.0 * s / cell / f as f32).round() as usize;
        let (w, h) = (self.fine.width() as i32, self.fine.height() as i32);
        // Bulaniklik komsulardan renk alir; kirilan kenar iceri baktigi icin pay istemez.
        let more = (blur as i32 * 3 + 2) * f;
        let at = |v: f32, more: i32, max: i32| ((v / cell).floor() as i32 + more).clamp(0, max - 1);
        let (ox, oy) = (origin.0 - self.at.0, origin.1 - self.at.1);
        let (x0, x1) = (at(r.x + ox, -more, w), at(r.x + r.w + ox, more, w));
        let (y0, y1) = (at(r.y + oy, -more, h), at(r.y + r.h + oy, more, h));
        let mut m = Pixmap::new(((x1 - x0) / f + 1) as u32, ((y1 - y0) / f + 1) as u32)?;
        let row = m.width() as usize * 4;
        // Genel karara ters dusen kucuk parcalar (beyaz sayfadaki siyah kutu, koyu sayfadaki beyaz resim)
        // yaziyi yutmasin: acik camda koyular acilir, koyu camda parlaklar kisilir.
        let (lift, damp) = (if g.bold { 0.22 } else { 0.42 } * tone, if g.bold { 0.0 } else { 0.30 } * (1.0 - tone));
        let d = self.fine.data();
        let jobs = jobs_for((m.width() * m.height()) as usize);
        let dye = Dye::new(g, lift, damp);
        spread(m.data_mut(), row, jobs, |first, block| for (y, out) in block.chunks_exact_mut(row).enumerate() {
            let y = y0 + (first + y) as i32 * f;
            let line = |y: i32| &d[(y.min(h - 1) * w) as usize * 4..][..w as usize * 4];
            if f == 1 {
                dye.row(&line(y)[x0 as usize * 4..], out);
            } else {
                let (a, b) = (line(y), line(y + 1));
                for (x, o) in out.chunks_exact_mut(4).enumerate() {
                    let x = x0 as usize + x * 2;
                    let (p, q) = (x.min(w as usize - 1) * 4, (x + 1).min(w as usize - 1) * 4);
                    (0..3).for_each(|c| o[c] = ((a[p + c] as u32 + a[q + c] as u32 + b[p + c] as u32 + b[q + c] as u32 + 2) / 4) as u8);
                }
                dye.own(out);
            }
        });
        match blur {
            0 => {}
            1 | 2 => soft_blur(&mut m, blur),
            _ => (0..3).for_each(|_| box_blur(&mut m, blur)),
        }
        Some(Behind { map: m, cell: cell * f as f32, scale: 1.0 / (cell * f as f32), soft: blur as f32 * cell * f as f32, at: (x0 as f32 * cell + self.at.0, y0 as f32 * cell + self.at.1) })
    }

    /// Verilen alanin altindaki goruntunun en koyu ceyregi, tamami ve en parlak ceyregi; ortalamalar, 0..1. Butun
    /// alanin ortalamasi yetmez: cubugun yalnizca bir ucu parlaksa oradaki simgeler kaybolurdu.
    fn light(&self, r: &Rect, origin: (f32, f32)) -> (f32, f32, f32) {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        let cell = Self::COARSE as f32;
        let origin = (origin.0 - self.at.0, origin.1 - self.at.1);
        let at = |v: f32, max: i32| ((v / cell) as i32).clamp(0, max - 1);
        let (x0, x1) = (at(r.x + origin.0, w), at(r.x + r.w + origin.0, w));
        let (y0, y1) = (at(r.y + origin.1, h), at(r.y + r.h + origin.1, h));
        let mut all: Vec<u32> = Vec::with_capacity(((x1 - x0 + 1) * (y1 - y0 + 1)) as usize);
        for y in y0..=y1 {
            for p in &self.map.pixels()[(y * w + x0) as usize..=(y * w + x1) as usize] {
                // Kirmizi/mavi sirasi onemsiz: ikisinin agirligini esit al.
                all.push(p.red() as u32 * 2 + p.green() as u32 * 6 + p.blue() as u32 * 2);
            }
        }
        let n = all.len().div_ceil(4);
        all.sort_unstable();
        let mean = |v: &[u32]| v.iter().map(|v| *v as f32).sum::<f32>() / v.len() as f32 / 2550.0;
        (mean(&all[..n]), mean(&all), mean(&all[all.len() - n..]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bir_ucu_parlak_cubuk_da_koyulasir() {
        let mut m = Pixmap::new(100, 10).unwrap();
        m.fill(Rgba(10, 30, 40, 1.0).sk());
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            if n % 100 < 26 {
                p.copy_from_slice(&[250, 250, 250, 255]);
            }
        }
        let b = Backdrop::part(m, 2, (0.0, 0.0), None);
        assert!(b.light(&Rect::new(0.0, 0.0, 199.0, 19.0), (0.0, 0.0)).2 > 0.9);
        assert!(b.light(&Rect::new(80.0, 0.0, 100.0, 19.0), (0.0, 0.0)).2 < 0.15);
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), clear: 0.85, ..Default::default() };
        assert!(readable(&g, 0.95) > readable(&g, 0.1) + 0.15);
        assert_eq!(readable(&g, 0.1), readable(&g, 0.0), "koyu duvar kagidinda cam aynen kalir");
    }

    #[test]
    fn yazi_arkaya_gore_doner() {
        let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
        let mut tone = |light: u8, clear: f32, adapt: bool, live: bool| {
            let mut buf = vec![0u8; 200 * 60 * 4];
            let mut c = Canvas::new(&mut buf, 200, 60, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
            let mut b = Backdrop::plain(200, 60, Rgba(light, light, light, 1.0));
            b.live = live;
            c.glass(Rect::new(10.0, 10.0, 180.0, 40.0), 18.0, &b, &Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), clear, adapt, ..Default::default() });
            let (white, tone) = (c.ink(WHITE), c.tone);
            drop(c);
            (tone, white, buf[(30 * 200 + 100) * 4 + 1])
        };
        let (t, ink, body) = tone(250, 0.85, true, false);
        assert!(t == 1.0 && ink.0 < 40 && body > 200, "beyaz sayfada cam acik, yazi koyu: {t} {ink:?} {body}");
        let (t, ink, body) = tone(30, 0.85, true, false);
        assert!(t == 0.0 && ink == WHITE && body < 60, "{t} {ink:?} {body}");
        // Sinirda karar titremez: koyudan gelen beyaz, aciktan gelen koyu kalir.
        assert_eq!(tone(92, 0.85, true, false).0, 0.0);
        tone(250, 0.85, true, false);
        assert_eq!(tone(92, 0.85, true, false).0, 1.0);
        // Panel camlari daha dolgundur (saydamlik 41 iken 29): onlar da uyar.
        assert_eq!((tone(250, 0.29, true, false).0, tone(30, 0.29, true, false).0), (1.0, 0.0));
        // Dolgun cam da uyar; kapali ayar hep beyaz yazilidir.
        assert_eq!((tone(250, 0.0, true, false).0, tone(250, 0.85, false, false).0), (1.0, 0.0));
        // Boya kapaliyken cam renksizdir: mor tema bile griyi mora cevirmez.
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), ..Default::default() };
        let (r, gr, b) = g.dyed(90.0, 90.0, 90.0);
        assert!((r - 90.0).abs() < 0.5 && (gr - 90.0).abs() < 0.5 && (b - 90.0).abs() < 0.5 && g.dark().2 - g.dark().0 <= 1);
        // Canli goruntude yumusak gecer ve hedefe varir.
        let first = tone(250, 0.85, true, true).0;
        assert!(first > 0.0 && first < 0.6, "{first}");
        (0..40).for_each(|_| {
            tone(250, 0.85, true, true);
        });
        assert!(tone(250, 0.85, true, true).0 > 0.97);
    }

    /// Saydamlik 0'da arkadaki siyah-beyaz dama secilmez; 90'da secilir. Koyuluk ayari 0 olsa da boyledir.
    #[test]
    fn saydamlik_sifirken_arkasi_gorunmez() {
        let mut m = Pixmap::new(200, 100).unwrap();
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(if n % 200 / 25 % 2 == 0 { &[0, 0, 0, 255] } else { &[255, 255, 255, 255] });
        }
        let back = Backdrop::part(m, 1, (0.0, 0.0), None);
        let gap = |clear: f32, bold: bool| {
            let g = Glass { tint: Rgba(28, 28, 30, 0.0), clear, bold, lens: 0.0, blur: 0.0, shine: 0.0, ..Default::default() };
            let mut buf = vec![0u8; 200 * 100 * 4];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            Canvas::new(&mut buf, 200, 100, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap().glass(Rect::new(0.0, 0.0, 200.0, 100.0), 10.0, &back, &g);
            let row: Vec<i32> = (20..180).map(|x| buf[(50 * 200 + x) * 4 + 1] as i32).collect();
            row.iter().max().unwrap() - row.iter().min().unwrap()
        };
        for bold in [false, true] {
            assert!(gap(0.0, bold) <= 16 && gap(0.9, bold) > 45, "{bold}: {} {}", gap(0.0, bold), gap(0.9, bold));
            assert!(gap(0.45, bold) > gap(0.2, bold) && gap(0.2, bold) > gap(0.0, bold), "arada kademeli");
        }
    }

    /// Koyu yazi da beyaz yazi da her parlaklikta okunur: aradaki fark hep yeterlidir.
    #[test]
    fn her_parlaklikta_okunur() {
        for v in 0..=20 {
            let l = v as f32 / 20.0;
            for (bold, clear) in [(false, 0.0), (true, 0.0), (false, 0.85), (true, 0.85), (false, 0.29), (true, 0.41), (false, 0.12)] {
                let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), clear, bold, ..Default::default() };
                for light in [false, true] {
                    let m = Mood::of(&g, l, l, light);
                    let body = (g.dyed_light(l) * (1.0 - m.ink) + 0.07 * m.ink) * (1.0 - m.milk) + m.milk;
                    let gap = if light { body - 0.08 } else { 1.0 - body };
                    assert!(gap > 0.33, "{l} bold {bold} acik {light}: {body}");
                }
            }
        }
    }

    /// Yalnizca arka degisince kullanilan kisa yol, bastan cizmekle ayni goruntuyu verir.
    #[test]
    fn kisa_yol_bastan_cizmekle_aynidir() {
        let back = |v: u8| {
            let mut m = Pixmap::new(300, 200).unwrap();
            for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                p.copy_from_slice(&[v, (n % 300 / 4) as u8, (n / 300 / 3) as u8, 255]);
            }
            Backdrop::part(m, 1, (0.0, 0.0), None)
        };
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), clear: 0.85, shadow: 1.0, ..Default::default() };
        let paint = |b: &Backdrop, cache: &mut GlassCache, two: bool| {
            let mut buf = vec![0u8; 300 * 200 * 4];
            let mut text = Text::new(&[], |_| None);
            let mut c = Canvas::new(&mut buf, 300, 200, 1.0, (0.0, 0.0), &mut text, cache).unwrap();
            c.glass(Rect::new(20.0, 20.0, 260.0, 160.0), 20.0, b, &g);
            c.fill(Rect::new(50.0, 50.0, 90.0, 40.0), 9.0, WHITE.a(0.3));
            c.label("Selam", 60.0, 120.0, 20.0, Weight::Bold, WHITE);
            if two {
                c.glass(Rect::new(150.0, 60.0, 60.0, 30.0), 9.0, b, &g);
            }
            drop(c);
            buf
        };
        let relight = |b: &Backdrop, cache: &mut GlassCache| {
            let mut buf = vec![7u8; 300 * 200 * 4];
            let mut text = Text::new(&[], |_| None);
            let ok = Canvas::new(&mut buf, 300, 200, 1.0, (0.0, 0.0), &mut text, cache).unwrap().relight(b);
            (ok, buf)
        };
        let (dark, other) = (back(20), back(60));
        let mut cache = GlassCache::default();
        assert!(!relight(&dark, &mut cache).0, "once bir kez tam cizilmeli");
        paint(&dark, &mut cache, false);
        for b in [&other, &dark] {
            let (ok, got) = relight(b, &mut cache);
            let want = paint(b, &mut GlassCache::default(), false);
            let far = got.iter().zip(&want).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(ok && far <= 1, "{far}");
        }
        paint(&dark, &mut cache, true);
        assert!(!relight(&other, &mut cache).0, "iki cam varsa bastan cizilir");
        paint(&dark, &mut cache, false);
        let mut white = Pixmap::new(300, 200).unwrap();
        white.fill(WHITE.sk());
        assert!(!relight(&Backdrop::part(white, 1, (0.0, 0.0), None), &mut cache).0, "yazi rengi donecekse bastan cizilir");
    }

    /// Kenar arkadakini kaydirir, orta oldugu gibi gosterir; ayar sifirsa hicbir sey kaymaz.
    #[test]
    fn kenar_isigi_kirar() {
        let mut m = Pixmap::new(100, 50).unwrap();
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            let v = (n % 100) as u8;
            p.copy_from_slice(&[v, v, v, 255]);
        }
        let back = Backdrop::part(m, 2, (0.0, 0.0), None);
        let row = |lens: f32| {
            let g = Glass { tint: Rgba(0, 0, 0, 0.0), clear: 0.9, lens, blur: 0.0, split: 0.0, shine: 0.0, ..Default::default() };
            let mut buf = vec![0u8; 200 * 100 * 4];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            let mut c = Canvas::new(&mut buf, 200, 100, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
            c.glass(Rect::new(20.0, 10.0, 160.0, 80.0), 20.0, &back, &g);
            drop(c);
            [22, 100].map(|x| buf[(50 * 200 + x) * 4] as i32)
        };
        let (flat, bent) = (row(0.0), row(1.0));
        // Koyu camda bile %5 sut vardir: 11 -> 23, 50 -> 60
        assert!((flat[0] - 23).abs() <= 2 && (flat[1] - 60).abs() <= 2, "{flat:?}");
        assert!(bent[0] > flat[0] + 5, "kenar iceridekini aynalar: {bent:?}");
        assert_eq!(bent[1], flat[1], "orta kaymaz");
    }

    /// Satir satir okunan orta ile nokta nokta okunan kenar birlesirken cizgi kalmaz.
    #[test]
    fn orta_ile_kenar_arasinda_dikis_yok() {
        let mut m = Pixmap::new(400, 300).unwrap();
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            let (x, y) = (n % 400, n / 400);
            p.copy_from_slice(&[(x / 2) as u8, (y / 2) as u8, ((x + y) / 4) as u8, 255]);
        }
        let back = Backdrop::part(m, 2, (0.0, 0.0), None);
        for (s, x) in [(1.0, 20.0), (1.25, 20.3), (1.5, 7.0)] {
            let g = Glass { tint: Rgba(10, 10, 10, 0.3), clear: 0.9, lens: 0.0, blur: 0.2, shine: 0.0, ..Default::default() };
            let (w, h) = (760usize, 560usize);
            let mut buf = vec![0u8; w * h * 4];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            let mut c = Canvas::new(&mut buf, w as u32, h as u32, s, (3.0, 1.0), &mut text, &mut cache).unwrap();
            c.glass(Rect::new(x, 15.0, 440.0, 330.0), 20.0, &back, &g);
            drop(c);
            let at = |x: usize, y: usize, c: usize| buf[(y * w + x) * 4 + c] as i32;
            let (l, t, r, b) = (((x + 8.0) * s) as usize, (23.0 * s) as usize, ((x + 432.0) * s) as usize, (337.0 * s) as usize);
            for y in t..b {
                for x in l..r {
                    for c in 0..3 {
                        assert!((at(x, y, c) - at(x + 1, y, c)).abs() <= 4 && (at(x, y, c) - at(x, y + 1, c)).abs() <= 4, "{s} {x} {y} {c}");
                    }
                }
            }
        }
    }

    /// Mor-kirmizi duvar kagidinda bile cam temanin rengini tasir.
    #[test]
    fn cam_temanin_rengini_alir() {
        let of = |n: &str| crate::theme::ALL.iter().find(|t| t.name == n).unwrap().look;
        let paint = |n: &str, wall: Rgba| {
            let l = of(n);
            let g = Glass { tint: l.tint, dye: crate::theme::vivid(l.accent), color: 1.0, ..Default::default() };
            let (w, h) = (80u32, 80u32);
            let mut buf = vec![0u8; (w * h * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            let mut c = Canvas::new(&mut buf, w, h, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
            c.glass(Rect::new(0.0, 0.0, 80.0, 80.0), 8.0, &Backdrop::plain(1920, 1080, wall), &g);
            drop(c);
            let i = ((60 * w + 40) * 4) as usize;
            (buf[i + 2] as i32, buf[i + 1] as i32, buf[i] as i32)
        };
        for wall in [Rgba(90, 30, 70, 1.0), Rgba(20, 60, 90, 1.0), Rgba(200, 190, 60, 1.0)] {
            let (r, g, b) = paint("Orman", wall);
            assert!(g > r + 8 && g > b + 4, "Orman yesil degil: {r} {g} {b}");
            let (r, g, b) = paint("Buz", wall);
            assert!(b > r + 8 && b > g, "Buz mavi degil: {r} {g} {b}");
            let (r, g, b) = paint("Gün Batımı", wall);
            assert!(r > g + 8 && g > b, "Gun Batimi turuncu degil: {r} {g} {b}");
            let (r, g, b) = paint("Mono", wall);
            assert!(r.max(g).max(b) - r.min(g).min(b) < 14, "Mono renkli: {r} {g} {b}");
        }
    }

    /// Gercek bir resmin ustune cam cizer. `BUGU_RESIM`: 640x360 ham BGRA; yanina `.cam` yazar.
    #[test]
    #[ignore]
    fn cam_resmi() {
        let file = std::env::var("BUGU_RESIM").unwrap();
        let (w, h) = (640u32, 360u32);
        let mut px = std::fs::read(&file).unwrap();
        let back = Backdrop::part(Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(w, h).unwrap()).unwrap(), 1, (0.0, 0.0), None);
        let l = crate::theme::ALL[0].look;
        let base = Glass { tint: l.tint, dye: crate::theme::vivid(l.accent), shadow: 1.0, clear: 0.85, lens: 0.85, bezel: 24.0, blur: 0.06, split: 0.4, shine: 0.85, ..Default::default() };
        let parts = [
            (Rect::new(40.0, 290.0, 420.0, 48.0), 19.0, Glass { bold: true, ..base }),
            (Rect::new(40.0, 30.0, 300.0, 36.0), 18.0, base),
            (Rect::new(380.0, 24.0, 200.0, 220.0), 22.0, Glass { clear: 0.6, blur: 0.46, ..base }),
            (Rect::new(70.0, 100.0, 150.0, 150.0), 75.0, Glass { bold: true, bezel: 40.0, ..base }),
        ];
        for (r, q, g) in parts {
            let mut one = vec![0u8; (w * h * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            Canvas::new(&mut one, w, h, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap().glass(r, q, &back, &g);
            for (o, c) in px.chunks_exact_mut(4).zip(one.chunks_exact(4)) {
                (0..3).for_each(|i| o[i] = (c[i] as u32 + o[i] as u32 * (255 - c[3] as u32) / 255).min(255) as u8);
            }
        }
        std::fs::write(file.clone() + ".cam", &px).unwrap();
        // Gercek dock ve sag tik menusu
        use crate::ui::{menu, dock, Key, Surface};
        let mut c = crate::state::Ctx::empty((w as f32, h as f32));
        c.back = back;
        let app = |k: &str, pinned| crate::state::App { key: k.into(), name: k.into(), target: String::new(), icon: None, pinned, windows: vec![1], active: k == "b", attention: false };
        c.state.apps = vec![app("a", true), app("b", true), app("c", true), app("d", false)];
        let item = |id, text: &str, checked| menu::Item { id, text: text.into(), checked };
        let mut m = menu::Menu::new(vec![item(1, "Yeni pencere", false), item(7, "Yönetici olarak aç", false), item(8, "Dosya konumunu aç", false), item(0, "", false), item(2, "Dock'tan kaldır", false), item(0, "", false), item(6, "Hep üstte tut", true), item(5, "Kapat", false)], (330.0, 300.0), 130.0);
        m.key(&c, Key::Down);
        m.key(&c, Key::Down);
        let mut px = std::fs::read(&file).unwrap();
        let mut d = dock::Dock::new(&c);
        for s in [&mut d as &mut dyn Surface, &mut m] {
            let b = s.bounds(&c);
            let (bw, bh) = (b.w.ceil() as u32, b.h.ceil() as u32);
            let mut one = vec![0u8; (bw * bh * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            s.paint(&c, &mut Canvas::new(&mut one, bw, bh, 1.0, (b.x, b.y), &mut text, &mut cache).unwrap());
            for (n, q) in one.chunks_exact(4).enumerate() {
                let (x, y) = (b.x as i32 + n as i32 % bw as i32, b.y as i32 + n as i32 / bw as i32);
                if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                    let i = (y * w as i32 + x) as usize * 4;
                    (0..3).for_each(|k| px[i + k] = (q[k] as u32 + px[i + k] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                }
            }
        }
        std::fs::write(file + ".menu", px).unwrap();
    }

    /// Butun parcalar bir resmin ustunde. `BUGU_RESIM`: 1280x720 ham BGRA; yanina `.hepsi` yazar.
    #[test]
    #[ignore]
    fn hepsinin_resmi() {
        use crate::ui::{self, menu, Surface};
        let file = std::env::var("BUGU_RESIM").unwrap();
        let (w, h) = (1280i32, 720i32);
        let mut px = std::fs::read(&file).unwrap();
        let mut c = crate::state::Ctx::empty((w as f32, h as f32));
        c.back = Backdrop::part(Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(w as u32, h as u32).unwrap()).unwrap(), 1, (0.0, 0.0), None);
        let app = |k: &str, pinned| crate::state::App { key: k.into(), name: k.into(), target: String::new(), icon: None, pinned, windows: vec![1], active: k == "b", attention: false };
        c.state.apps = vec![app("a", true), app("b", true), app("c", true), app("d", false)];
        c.state.volume = Some(crate::state::Volume { level: 0.6, muted: false });
        (c.state.brightness, c.state.clock.hour, c.state.clock.day, c.state.clock.month, c.state.clock.year) = (Some(0.7), 15, 29, 12, 2026);
        let item = |id, text: &str, checked| menu::Item { id, text: text.into(), checked };
        let m = menu::Menu::new(vec![item(1, "Yeni pencere", false), item(7, "Yönetici olarak aç", false), item(0, "", false), item(6, "Hep üstte tut", true), item(5, "Kapat", false)], (100.0, 60.0), 130.0);
        let mut all: Vec<Box<dyn Surface>> = vec![Box::new(ui::dock::Dock::new(&c)), Box::new(ui::bar::Status::new()), Box::new(m)];
        all.push(ui::panel(crate::state::Panel::Quick, &c));
        c.cfg.zoom = 1.8;
        {
            let b = all[0].bounds(&c);
            all[0].hover(&c, Some((b.w / 2.0 + 20.0, b.h - 30.0)));
        }
        let mut one = |s: &mut Box<dyn Surface>, dx: i32, c: &crate::state::Ctx| {
            let b = s.bounds(c);
            let (bw, bh) = (b.w.ceil() as i32, b.h.ceil() as i32);
            let mut buf = vec![0u8; (bw * bh * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            for _ in 0..2 {
                s.changed(c);
                s.paint(c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, c.scale, (b.x + dx as f32, b.y), &mut text, &mut cache).unwrap());
                (0..200).for_each(|_| {
                    s.tick(c, 1.0 / 60.0);
                });
            }
            for (n, q) in buf.chunks_exact(4).enumerate() {
                let (x, y) = (b.x as i32 + dx + n as i32 % bw, b.y as i32 + n as i32 / bw);
                if (0..w).contains(&x) && (0..h).contains(&y) {
                    let i = (y * w + x) as usize * 4;
                    (0..3).for_each(|k| px[i + k] = (q[k] as u32 + px[i + k] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                }
            }
        };
        all.iter_mut().for_each(|s| one(s, 0, &c));
        one(&mut ui::panel(crate::state::Panel::Settings, &c), -360, &c);
        one(&mut ui::panel(crate::state::Panel::Calendar, &c), -800, &c);
        std::fs::write(file + ".hepsi", px).unwrap();
    }

    /// Yalnizca dock, gercek simge bicimlerine benzer simgelerle. `BUGU_RESIM`: 720x128 ham BGRA; yanina `.dock` yazar.
    #[test]
    #[ignore]
    fn dock_resmi() {
        use crate::state::{App, Badge, Mark};
        use crate::ui::{dock::Dock, Surface};
        let file = std::env::var("BUGU_RESIM").unwrap();
        let (w, h, k) = (1440i32, 256i32, 2.0f32);
        let mut px = std::fs::read(&file).unwrap();
        let mut c = crate::state::Ctx::empty((w as f32 / k, h as f32 / k));
        c.scale = k;
        c.cfg.decor = crate::ui::decor::Style::Off;
        c.back = Backdrop::part(Pixmap::from_vec(px.clone(), tiny_skia::IntSize::from_wh(w as u32, h as u32).unwrap()).unwrap(), 1, (0.0, 0.0), None);
        let icon = |f: &dyn Fn(f32, f32) -> [u8; 4]| {
            let mut p = Pixmap::new(256, 256).unwrap();
            p.data_mut().chunks_exact_mut(4).enumerate().for_each(|(n, o)| o.copy_from_slice(&f((n % 256) as f32 / 128.0 - 1.0, (n / 256) as f32 / 128.0 - 1.0)));
            Some(std::sync::Arc::new(crate::plate::plated(&p).unwrap()))
        };
        // BGRA: yesil daire, mor kare, ince kirmizi halka, turuncu yildiz, beyaz halka
        let icons = [
            icon(&|x, y| if x.hypot(y) > 1.0 { [0; 4] } else if (y + 0.2 * x * x).abs() < 0.1 { [10, 10, 10, 255] } else { [96, 215, 30, 255] }),
            icon(&|x, y| if x.hypot(y - 0.1) < 0.45 { [255; 4] } else { [242, 101, 88, 255] }),
            icon(&|x, y| if (0.6..0.95).contains(&x.hypot(y)) { [30, 60, 235, 255] } else { [0; 4] }),
            icon(&|x, y| if (x * y).abs() < 0.02 || (x - y).abs() < 0.08 || (x + y).abs() < 0.08 { [255; 4] } else { [80, 115, 218, 255] }),
            icon(&|x, y| if (0.5..0.9).contains(&x.hypot(y)) { [250, 250, 250, 255] } else { [0; 4] }),
        ];
        c.state.apps = icons.into_iter().enumerate().map(|(n, icon)| App { key: n.to_string(), name: String::new(), target: String::new(), icon, pinned: true, windows: vec![1], active: n == 1, attention: false }).collect();
        c.state.marks.insert("1".into(), Mark { badge: Some(Badge::Count(6)), ..Default::default() });
        c.state.marks.insert("2".into(), Mark { badge: Some(Badge::Count(12)), done: Some(0.6), ..Default::default() });
        c.state.marks.insert("3".into(), Mark { badge: Some(Badge::Count(3)), ..Default::default() });
        let mut d = Dock::new(&c);
        let b = d.bounds(&c);
        let (bw, bh) = ((b.w * k).ceil() as i32, (b.h * k).ceil() as i32);
        let mut buf = vec![0u8; (bw * bh * 4) as usize];
        let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
        d.paint(&c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, k, (b.x * k, b.y * k), &mut text, &mut cache).unwrap());
        for (n, q) in buf.chunks_exact(4).enumerate() {
            let (x, y) = ((b.x * k) as i32 + n as i32 % bw, (b.y * k) as i32 + n as i32 / bw);
            if (0..w).contains(&x) && (0..h).contains(&y) {
                let i = (y * w + x) as usize * 4;
                (0..3).for_each(|j| px[i + j] = (q[j] as u32 + px[i + j] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
            }
        }
        std::fs::write(file + ".dock", px).unwrap();
    }

    /// `cargo test --release sure -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cam_cizim_suresi() {
        let back = Backdrop::new(Pixmap::new(960, 540).unwrap());
        for (name, w, h, blur) in [("dock", 460.0, 49.0, 0.12), ("panel", 372.0, 590.0, 0.5), ("baslat", 640.0, 640.0, 0.5)] {
            let g = Glass { shadow: 1.0, clear: 0.7, blur, ..Default::default() };
            let (pw, ph) = (w as u32 + 40, h as u32 + 40);
            let mut buf = vec![0u8; (pw * ph * 4) as usize];
            let mut text = Text::new(&[], |_| None);
            let t = std::time::Instant::now();
            for n in 0..50 {
                let mut cache = GlassCache::default();
                let mut c = Canvas::new(&mut buf, pw, ph, 1.0, (n as f32, 0.0), &mut text, &mut cache).unwrap();
                c.glass(Rect::new(20.0, 16.0, w, h), 20.0, &back, &g);
            }
            println!("{name}: {:.2} ms", t.elapsed().as_secs_f32() * 20.0);
        }
        // Baslat menusu: arka degisince bastan cizmek ve kisa yol
        use crate::ui::{self, Surface};
        let mut c = crate::state::Ctx::empty((1920.0, 1080.0));
        c.state.entries = (0..60).map(|n| crate::state::Entry { name: format!("Uygulama {n}"), target: format!("t{n}"), uses: 0 }).collect::<Vec<_>>().into();
        let mut p: Box<dyn Surface> = ui::panel(crate::state::Panel::Start, &c);
        let b = p.bounds(&c);
        let (w, h) = (b.w.ceil() as u32, b.h.ceil() as u32);
        let (mut buf, mut text, mut cache) = (vec![0u8; (w * h * 4) as usize], Text::new(&[], |_| None), GlassCache::default());
        let backs: Vec<Backdrop> = (0..2).map(|n| Backdrop::new({ let mut m = Pixmap::new(960, 540).unwrap(); m.fill(Rgba(20 + n * 9, 20, 60, 1.0).sk()); m })).collect();
        for (name, quick) in [("bastan", false), ("kisa yol", true)] {
            let t = std::time::Instant::now();
            for n in 0..40 {
                std::mem::swap(&mut c.back, &mut Backdrop::part(backs[n % 2].fine.clone(), 2, (0.0, 0.0), None));
                let mut k = Canvas::new(&mut buf, w, h, 1.0, (b.x, b.y), &mut text, &mut cache).unwrap();
                if quick { assert!(k.relight(&c.back)) } else { p.paint(&c, &mut k) }
            }
            println!("baslat menusu {name}: {:.2} ms", t.elapsed().as_secs_f32() * 25.0);
        }
    }

    #[test]
    fn tek_gecisli_bulaniklik_ayni_sonucu_verir() {
        let mut a = Pixmap::new(61, 40).unwrap();
        a.data_mut().chunks_exact_mut(4).enumerate().for_each(|(n, p)| p.copy_from_slice(&[(n * 37 % 256) as u8, if n / 61 % 9 < 4 { 255 } else { 0 }, (n * n % 251) as u8, 255]));
        for r in [1, 2] {
            let (mut b, mut c) = (a.clone(), a.clone());
            soft_blur(&mut b, r);
            (0..3).for_each(|_| box_blur(&mut c, r));
            for y in 6..34 {
                for (p, q) in b.data()[(y * 61 + 6) * 4..(y * 61 + 55) * 4].iter().zip(&c.data()[(y * 61 + 6) * 4..]) {
                    assert!(p.abs_diff(*q) <= 2, "{r}: {p} {q}");
                }
            }
            let mut white = Pixmap::new(20, 20).unwrap();
            white.data_mut().fill(255);
            soft_blur(&mut white, r);
            assert!(white.data().iter().all(|v| *v == 255), "beyaz beyaz kalir");
        }
    }

    /// Arka degisince camin yenilenme suresi. `BUGU_CAM` klasorune pikselleri yazar ya da oradakiyle karsilastirir:
    /// hizlandirma goruntuyu bozmasin. `cargo test --release cam_yenileme -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cam_yenileme_suresi() {
        let dir = std::env::var("BUGU_CAM").ok();
        // Ince cizgili, renkli bir arka: her kayma belli olur.
        let view = |k: u32, seed: usize| {
            let mut m = Pixmap::new(700 / k, 400 / k).unwrap();
            for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                let (x, y) = (n % (700 / k as usize), n / (700 / k as usize));
                let v = if (x / 9 + y / 7 + seed) % 5 == 0 { 170 } else { 40 };
                p.copy_from_slice(&[(v + x % 60) as u8, (v / 2 + y % 50) as u8, (v / 3 + (x + y) % 80) as u8, 255]);
            }
            Backdrop::part(m, k, (0.0, 0.0), None)
        };
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), clear: 0.85, shadow: 1.0, ..Default::default() };
        let list = [
            ("widget", 260.0, 148.0, 26.0, 1, Glass { bezel: 30.0, lens: 0.9, split: 0.5, blur: 0.06, ..g }),
            ("bar", 600.0, 34.0, 17.0, 1, Glass { bezel: 15.0, blur: 0.12, ..g }),
            ("dock", 560.0, 60.0, 20.0, 1, Glass { bold: true, ..g }),
            ("panel", 372.0, 340.0, 22.0, 2, Glass { blur: 0.4, ..g }),
        ];
        for (name, w, h, rad, k, g) in list {
            let (pw, ph) = (w as u32 + 40, h as u32 + 40);
            let mut buf = vec![0u8; (pw * ph * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            let backs = [view(k, 0), view(k, 2)];
            let c = Canvas::new(&mut buf, pw, ph, 1.0, (0.0, 0.0), &mut text, &mut cache);
            c.unwrap().glass(Rect::new(20.0, 16.0, w, h), rad, &backs[0], &g);
            let mut best = f32::MAX;
            for n in 1..80 {
                let t = std::time::Instant::now();
                let c = Canvas::new(&mut buf, pw, ph, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
                assert!(c.relight(&backs[n % 2]));
                best = best.min(t.elapsed().as_secs_f32() * 1000.0);
            }
            let mut note = String::new();
            if let Some(d) = &dir {
                let f = format!("{d}/{name}.cam");
                match std::fs::read(&f) {
                    Ok(old) => {
                        let far = old.iter().zip(&buf).map(|(a, b)| a.abs_diff(*b));
                        note = format!("  en cok fark {}, farkli {}", far.clone().max().unwrap(), far.filter(|v| *v > 1).count());
                    }
                    _ => std::fs::write(&f, &buf).unwrap(),
                }
            }
            println!("{name}: {best:.2} ms{note}");
        }
    }

    /// Buyuk simge kucuk cizilince ayrintisi kaybolmaz, renk kaymaz; buyurken de asil resimden gelir.
    #[test]
    fn simge_her_boyda_nettir() {
        let mut m = Pixmap::new(256, 256).unwrap();
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            // 32 piksellik dama: 32'ye indirilince her kare tam 4 piksel olur.
            let v = if (n % 256 / 32 + n / 256 / 32) % 2 == 0 { 240 } else { 20 };
            p.copy_from_slice(&[v, v, v, 255]);
        }
        let small = resample(&m, 32).unwrap();
        assert!(small.data().chunks_exact(4).all(|p| p[3] == 255 && (p[0] == 240 || p[0] == 20)), "kareler birbirine karismaz");
        let icon = std::sync::Arc::new(m);
        let draw = |x: f32, size: f32| {
            let mut buf = vec![0u8; 100 * 100 * 4];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            Canvas::new(&mut buf, 100, 100, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap().picture(&icon, Rect::new(x, 10.0, size, size));
            buf
        };
        // Yarim piksele denk gelse de dururken izgaraya oturur.
        let buf = draw(10.4, 32.0);
        assert_eq!(buf[(12 * 100 + 12) * 4..][..4], [240, 240, 240, 255]);
        assert_eq!(buf[(12 * 100 + 15) * 4..][..4], [20, 20, 20, 255]);
        // Ara boyda keskin gecis en cok iki piksel surer.
        let buf = draw(10.0, 57.3);
        let soft = (12..60).filter(|x| (40..220).contains(&buf[(13 * 100 + x) * 4])).count();
        assert!(soft <= 14, "{soft}");
    }

    #[test]
    fn svg_yayi_daire_cizer() {
        let p = parse_svg("M10,50a40,40,0,1,1,80,0a40,40,0,1,1,-80,0Z");
        let b = p.bounds();
        assert!((b.left() - 10.0).abs() < 0.3 && (b.right() - 90.0).abs() < 0.3, "{b:?}");
        assert!((b.top() - 10.0).abs() < 0.3 && (b.bottom() - 90.0).abs() < 0.3, "{b:?}");
    }

    #[test]
    fn bitisik_yay_bayraklari_okunur() {
        // Kucultulmus SVG'lerde "0 01" gibi bitisik bayraklar olur.
        let a = parse_svg("M0,0a8,8,0,0,1,8,8Z").bounds();
        let b = parse_svg("M0,0a8,8 0 018,8Z").bounds();
        assert!((a.right() - b.right()).abs() < 0.01 && (a.bottom() - b.bottom()).abs() < 0.01);
    }

    /// Yarim daire uclu cam: golge acikken beyaz zeminde kenar pikselleri iki komsusunun arasinda kalmali.
    #[test]
    fn cam_kenarinda_koyu_nokta_kalmaz() {
        // Sol ucu beyaz, gerisi koyu duvar kagidi: ortalama koyu oldugu icin cam cok saydam kalir.
        let mut m = Pixmap::new(960, 540).unwrap();
        m.fill(Rgba(10, 60, 80, 1.0).sk());
        for (n, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
            if n % 960 < 28 {
                p.fill(255);
            }
        }
        let back = Backdrop::new(m);
        // Isik ve kirilma kapali: yalnizca kenar yumusatmasina bakilir.
        let g = Glass { tint: Rgba(9, 20, 32, 0.48), dye: Rgba(118, 196, 255, 1.0), shadow: 1.0, clear: 0.9, lens: 0.0, shine: 0.0, blur: 1.0, ..Default::default() };
        for (s, r) in [(1.0, Rect::new(23.0, 8.0, 160.0, 36.0)), (1.25, Rect::new(23.0, 8.0, 120.0, 36.0)), (1.0, Rect::new(23.4, 8.3, 120.0, 40.0)), (1.0, Rect::new(23.37, 8.0, 319.0, 36.0)), (1.0, Rect::new(23.8, 8.0, 319.0, 36.0))] {
            let (w, h) = (360u32, 90u32);
            let mut buf = vec![0u8; (w * h * 4) as usize];
            let mut text = Text::new(&[], |_| None);
            let mut cache = GlassCache::default();
            let mut c = Canvas::new(&mut buf, w, h, s, (0.0, 0.0), &mut text, &mut cache).unwrap();
            c.glass(r, r.h / 2.0, &back, &g);
            drop(c);
            // Beyaz masaustunun ustunde gorunen parlaklik
            let at = |x: i32, y: i32| {
                let i = ((y * w as i32 + x) * 4) as usize;
                buf[i + 1] as i32 + 255 - buf[i + 3] as i32
            };
            let mut worst = 0;
            for y in 1..h as i32 - 1 {
                for x in 1..w as i32 - 1 {
                    let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|d| *d != (0, 0));
                    let low = near.map(|(dx, dy)| at(x + dx, y + dy)).min().unwrap();
                    if low - at(x, y) > worst {
                        worst = low - at(x, y);
                        println!("{s} ({x},{y}) {} komsu {low}", at(x, y));
                    }
                }
            }
            println!("{s} {r:?} en kotu {worst}");
            assert!(worst <= 6, "olcek {s}: kenarda {worst} kadar koyu nokta");
        }
    }

    #[test]
    fn beyaz_duvar_kagidinda_yazi_okunur() {
        for clear in [0.0, 0.45, 0.9] {
            let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), clear, ..Default::default() };
            let on = |light: f32| {
                let t = readable(&g, light);
                g.dyed_light(light) * (1.0 - t) + 0.07 * t
            };
            for light in [0.3, 0.6, 1.0] {
                assert!(on(light) <= 0.47, "{clear} {light}: {}", on(light));
            }
        }
    }
}
