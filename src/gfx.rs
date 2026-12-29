//! Cizim yuzeyi. Pikseller dogrudan Windows'un bekledigi BGRA sirasinda tutulur,
//! boylece ekrana verirken hic kopya/donusum gerekmez. Renkler ve resimler girerken cevrilir.

use crate::icons::Icon;
use crate::text::{Line, Text, Weight};
use std::cell::RefCell;
use std::collections::HashMap;
use tiny_skia::{BlendMode, 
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

/// Bulanik duvar kagidi. Ekranin 1/8'i boyutunda tutulur (1080p'de ~130 KB) ve
/// yalnizca duvar kagidi degisince yeniden hesaplanir. Cam gorunumunun bedeli bu yuzden sifira yakin.
pub struct Backdrop {
    pub map: Pixmap,
    pub cell: f32,
    /// Duvar kagidinin baskin renk tonu; "renkler duvar kagidindan" temasi kullanir.
    pub hue: Option<f32>,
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
}

impl Backdrop {
    pub const CELL: u32 = 8;

    /// `map` onceden kucultulmus BGRA duvar kagididir.
    pub fn new(mut map: Pixmap) -> Self {
        for _ in 0..3 {
            box_blur(&mut map, 3);
        }
        saturate(&mut map, 1.25);
        // Kirmizi ile mavi yer degistirmis duruyor (BGRA).
        let hue = crate::theme::dominant(map.pixels().iter().map(|p| (p.blue(), p.green(), p.red())));
        Self { map, hue, cell: Self::CELL as f32, id: next_id() }
    }

    pub fn plain(w: u32, h: u32, c: Rgba) -> Self {
        let mut map = Pixmap::new((w / Self::CELL).max(1), (h / Self::CELL).max(1)).unwrap();
        map.fill(c.sk());
        Self { map, hue: None, cell: Self::CELL as f32, id: next_id() }
    }
}

fn box_blur(m: &mut Pixmap, r: usize) {
    let (w, h) = (m.width() as usize, m.height() as usize);
    let mut tmp = vec![0u8; w * h * 4];
    let pass = |src: &[u8], dst: &mut [u8], n: usize, lines: usize, step: usize, line: usize| {
        let win = (2 * r + 1) as u32;
        for l in 0..lines {
            let base = l * line;
            for ch in 0..4 {
                let at = |i: isize| src[base + i.clamp(0, n as isize - 1) as usize * step + ch] as u32;
                let mut sum: u32 = (-(r as isize)..=r as isize).map(at).sum();
                for i in 0..n {
                    dst[base + i * step + ch] = ((sum + win / 2) / win) as u8;
                    sum = sum + at((i + r + 1) as isize) - at(i as isize - r as isize);
                }
            }
        }
    };
    pass(m.data(), &mut tmp, w, h, 4, w * 4);
    pass(&tmp, m.data_mut(), h, w, w * 4, 4);
}

fn saturate(m: &mut Pixmap, k: f32) {
    for p in m.data_mut().chunks_exact_mut(4) {
        let (b, g, r) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let l = 0.114 * b + 0.587 * g + 0.299 * r;
        for (o, c) in p.iter_mut().zip([b, g, r]) {
            *o = (l + (c - l) * k).clamp(0.0, 255.0) as u8;
        }
        p[3] = 255;
    }
}

thread_local! {
    static ICONS: RefCell<HashMap<Icon, Path>> = RefCell::new(HashMap::new());
}

/// Cizilecek cam stili (ayarlardan gelir).
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    pub tint: Rgba,
    /// Temanin vurgu rengi: camin arkasindaki duvar kagidi bu tona boyanir.
    pub dye: Rgba,
    pub shadow: f32,
    /// 0 = buzlu cam, 1 = tamamen saydam: arkadaki pencere bu oranda gorunur.
    pub clear: f32,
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
    /// Henuz hicbir sey cizilmedi; tampon onceki kareden kalma olabilir.
    fresh: bool,
}

impl<'a> Canvas<'a> {
    pub fn new(data: &'a mut [u8], w: u32, h: u32, s: f32, origin: (f32, f32), text: &'a mut Text, cache: &'a mut GlassCache) -> Option<Self> {
        let px = PixmapMut::from_bytes(data, w, h)?;
        Some(Self { px, s, origin, text, alpha: 1.0, cache, fresh: true })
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

    fn fill_with(&mut self, path: &Path, shader: Shader<'_>, blend: BlendMode) {
        self.touch();
        let p = Paint { blend_mode: blend, ..Self::paint(shader) };
        self.px.fill_path(path, &p, FillRule::Winding, Transform::identity(), None);
    }
    fn fill_path(&mut self, path: &Path, shader: Shader<'_>, t: Transform) {
        self.touch();
        self.px.fill_path(path, &Self::paint(shader), FillRule::Winding, t, None);
    }

    pub fn fill(&mut self, r: Rect, radius: f32, c: Rgba) {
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

    /// Cam panel: bulanik duvar kagidi + renk + isikli kenar.
    pub fn glass(&mut self, r: Rect, radius: f32, back: &Backdrop, g: &Glass) {
        // Cam karenin ilk cizimiyse sonucu sakla ya da saklanani kullan.
        let key = (self.fresh && self.alpha == 1.0).then(|| {
            let f = |x: f32| x.to_bits();
            let t = g.tint;
            vec![
                self.px.width(), self.px.height(), f(r.x), f(r.y), f(r.w), f(r.h), f(radius), f(self.s),
                f(self.origin.0), f(self.origin.1), f(g.shadow), f(t.3), f(g.clear),
                u32::from_be_bytes([0, t.0, t.1, t.2]), u32::from_be_bytes([0, g.dye.0, g.dye.1, g.dye.2]), back.id as u32,
            ]
        });
        if let Some(k) = &key {
            if *k == self.cache.key {
                self.px.data_mut().copy_from_slice(&self.cache.data);
                self.fresh = false;
                return;
            }
        }
        self.glass_draw(r, radius, back, g);
        if let Some(k) = key {
            self.cache.key = k;
            self.cache.data.clear();
            self.cache.data.extend_from_slice(self.px.data_mut());
        }
    }

    fn glass_draw(&mut self, r: Rect, radius: f32, back: &Backdrop, g: &Glass) {
        if g.shadow > 0.0 {
            self.shadow(r, radius, 14.0, 0.34 * g.shadow);
        }
        let q = self.phys(r);
        let Some(path) = rounded(q, radius * self.s) else { return };
        let (tint, clear) = readable(g, back.light(&q, self.origin));
        // Desenin kendi saydamlik ayari kullanilmaz: tiny-skia onu yumusatilan kenar piksellerinde
        // unutur, yuvarlak uclarda koyu noktalar kalir. Saydamlik resme onceden islenir.
        let Some((map, at)) = back.faded(&q, self.origin, self.alpha * (1.0 - clear), g) else { return };
        let t = Transform::from_translate(at.0, at.1)
            .post_scale(back.cell, back.cell)
            .post_translate(-self.origin.0, -self.origin.1);
        let pat = Pattern::new(map.as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1.0, t);
        // Source: govdenin altinda kalan golgeyi siler, yoksa saydam camda koyu koseler gorunur.
        let under = if g.shadow > 0.0 { BlendMode::Source } else { BlendMode::SourceOver };
        self.fill_with(&path, pat, under);
        // SourceAtop: rengi karistirir ama saydamligi oldugu gibi birakir.
        self.fill_with(&path, Shader::SolidColor(Rgba(g.tint.0, g.tint.1, g.tint.2, tint).sk()), BlendMode::SourceAtop);
        // Ustten vuran isik.
        if let Some(sh) = gradient(q, WHITE.a(0.10 * self.alpha), WHITE.a(0.015 * self.alpha)) {
            self.fill_path(&path, sh, Transform::identity());
        }
        let lw = self.s.max(1.0);
        let e = Rect::new(q.x + lw / 2.0, q.y + lw / 2.0, q.w - lw, q.h - lw);
        if let (Some(p), Some(sh)) = (
            rounded(e, radius * self.s - lw / 2.0),
            gradient(q, WHITE.a(0.42 * self.alpha), WHITE.a(0.10 * self.alpha)),
        ) {
            let st = Stroke { width: lw, ..Default::default() };
            self.px.stroke_path(&p, &Self::paint(sh), &st, Transform::identity(), None);
        }
    }

    /// Yuvarlak koseli ince cerceve.
    pub fn outline(&mut self, r: Rect, radius: f32, width: f32, c: Rgba) {
        if let Some(p) = rounded(self.phys(r), radius * self.s) {
            self.touch();
            let st = Stroke { width: width * self.s, ..Default::default() };
            self.px.stroke_path(&p, &Self::paint(Shader::SolidColor(c.a(self.alpha).sk())), &st, Transform::identity(), None);
        }
    }

    /// Mac tarzi siyah ada govdesi. `lift` 0..1: acildikca golge belirir.
    pub fn notch(&mut self, r: Rect, radius: f32, ear: f32, lift: f32) {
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
        for (part, col) in [(1.0f32, track), (f.clamp(0.0, 1.0), c)] {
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
        if c.3 <= 0.002 {
            return;
        }
        let (p, r) = (Point::from_xy(at.0 * self.s, at.1 * self.s), radius * self.s);
        let stops = vec![GradientStop::new(0.0, c.sk()), GradientStop::new(0.45, c.a(0.36).sk()), GradientStop::new(1.0, c.a(0.0).sk())];
        let g = RadialGradient::new(p, 0.0, p, r, stops, SpreadMode::Pad, Transform::identity());
        if let (Some(g), Some(k)) = (g, PathBuilder::from_circle(p.x, p.y, r)) {
            self.fill_path(&k, g, Transform::identity());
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
        if self.alpha <= 0.0 {
            return;
        }
        self.touch();
        let k = size * self.s / 256.0;
        let t = Transform::from_scale(k, k).post_translate(
            (center.0 - size / 2.0) * self.s,
            (center.1 - size / 2.0) * self.s,
        );
        let sh = Shader::SolidColor(c.a(self.alpha).sk());
        ICONS.with_borrow_mut(|m| {
            let p = m.entry(icon).or_insert_with(|| parse_svg(icon.path()));
            self.px.fill_path(p, &Self::paint(sh), FillRule::Winding, t, None);
        });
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
        if self.alpha <= 0.0 {
            return;
        }
        self.touch();
        let c = c.a(self.alpha);
        // Urbanist'te buyuk harf yuksekligi ~0.70em; ortalamayi buna gore yap.
        let base = (cy * self.s + line.size * 0.35).round() as i32;
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let col = [c.2 as u32, c.1 as u32, c.0 as u32, 255];
        let a256 = (c.3 * 256.0) as u32;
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
                    let a = gl.alpha[(row * gl.w as i32 + cx) as usize] as u32 * a256 / 256;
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


/// Phosphor ikonlarinda gecen komutlar icin kucuk bir SVG yolu okuyucu.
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

impl Glass {
    /// Duvar kagidinin kendi rengi ne kadar kaybolur? Tamami degil: az bir renk oyunu camda derinlik birakir.
    const DYE: f32 = 0.88;

    /// Duvar kagidinin bir pikseli (0..255), temanin tonuna boyanmis. Acik koyu farki kalir;
    /// en koyu yer camin kendi rengi, en acik yer vurgu rengidir.
    fn dyed(&self, r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        let t = 0.14 + 0.86 * luma(r, g, b) / 255.0;
        let f = |own: f32, dark: u8, bright: u8| own + (dark as f32 + (bright as f32 - dark as f32) * t - own) * Self::DYE;
        (f(r, self.tint.0, self.dye.0), f(g, self.tint.1, self.dye.1), f(b, self.tint.2, self.dye.2))
    }

    /// `light` parlakligindaki duvar kagidi boyaninca ne kadar parlak olur? 0..1
    fn dyed_light(&self, light: f32) -> f32 {
        let v = light * 255.0;
        let (r, g, b) = self.dyed(v, v, v);
        luma(r, g, b) / 255.0
    }
}

fn luma(r: f32, g: f32, b: f32) -> f32 {
    r * 0.3 + g * 0.59 + b * 0.11
}

/// Beyaz yazi her duvar kagidinda okunsun: arka plan parlaksa cam gerektigi kadar koyulasir.
/// (renk miktari, saydamlik) dondurur.
fn readable(g: &Glass, light: f32) -> (f32, f32) {
    const MAX: f32 = 0.36;
    let ink = (g.tint.0 as f32 * 0.3 + g.tint.1 as f32 * 0.59 + g.tint.2 as f32 * 0.11) / 255.0;
    let (mut tint, mut clear) = (g.tint.3, g.clear);
    // Saydam kisimda arkadaki gercek renk, camda boyanmis hali gorunur.
    let dyed = g.dyed_light(light);
    let result = |tint: f32, clear: f32| light * clear + (1.0 - clear) * (dyed * (1.0 - tint) + ink * tint);
    while result(tint, clear) > MAX && (tint < 0.85 || clear > 0.05) {
        if tint < 0.85 {
            tint += 0.03;
        }
        clear = (clear - 0.02).max(0.0);
    }
    (tint, clear)
}

impl Backdrop {
    /// Verilen alanin altindaki parca, temanin tonuna boyanmis ve `k` kadar saydamlastirilmis;
    /// ve haritadaki yeri.
    fn faded(&self, r: &Rect, origin: (f32, f32), k: f32, g: &Glass) -> Option<(Pixmap, (f32, f32))> {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        // Komsu hucreler de karistigi icin her yandan ikiser hucre fazla alinir.
        let at = |v: f32, more: i32, max: i32| ((v / self.cell).floor() as i32 + more).clamp(0, max - 1);
        let (x0, x1) = (at(r.x + origin.0, -2, w), at(r.x + r.w + origin.0, 2, w));
        let (y0, y1) = (at(r.y + origin.1, -2, h), at(r.y + r.h + origin.1, 2, h));
        let mut m = Pixmap::new((x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32)?;
        let row = m.width() as usize * 4;
        for (y, out) in (y0..=y1).zip(m.data_mut().chunks_exact_mut(row)) {
            let i = (y * w + x0) as usize * 4;
            for (o, c) in out.chunks_exact_mut(4).zip(self.map.data()[i..i + row].chunks_exact(4)) {
                // Harita BGRA
                let (r, g, b) = g.dyed(c[2] as f32, c[1] as f32, c[0] as f32);
                for (o, v) in o.iter_mut().zip([b, g, r, c[3] as f32]) {
                    *o = (v * k + 0.5) as u8;
                }
            }
        }
        Some((m, (x0 as f32, y0 as f32)))
    }

    /// Verilen alanin altindaki duvar kagidinin en parlak ceyreginin ortalamasi, 0..1. Butun
    /// alanin ortalamasi yetmez: cubugun yalnizca bir ucu parlaksa oradaki simgeler kaybolurdu.
    fn light(&self, r: &Rect, origin: (f32, f32)) -> f32 {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        let at = |v: f32, max: i32| ((v / self.cell) as i32).clamp(0, max - 1);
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
        let cut = all.len() - n;
        all.select_nth_unstable(cut);
        all[cut..].iter().map(|v| *v as f32).sum::<f32>() / n as f32 / 2550.0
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
        let b = Backdrop { map: m, hue: None, cell: 8.0, id: 0 };
        assert!(b.light(&Rect::new(0.0, 0.0, 799.0, 79.0), (0.0, 0.0)) > 0.9);
        assert!(b.light(&Rect::new(300.0, 0.0, 400.0, 79.0), (0.0, 0.0)) < 0.15);
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), shadow: 1.0, clear: 0.45 };
        let (tint, clear) = readable(&g, 0.95);
        assert!(tint > 0.75 && clear < 0.25);
        assert_eq!(readable(&g, 0.1), (0.45, 0.45), "koyu duvar kagidinda cam aynen kalir");
    }

    /// Mor-kirmizi duvar kagidinda bile cam temanin rengini tasir.
    #[test]
    fn cam_temanin_rengini_alir() {
        let of = |n: &str| crate::theme::ALL.iter().find(|t| t.name == n).unwrap().look;
        let paint = |n: &str, wall: Rgba| {
            let l = of(n);
            let g = Glass { tint: l.tint, dye: crate::theme::vivid(l.accent), shadow: 0.0, clear: 0.0 };
            let (w, h) = (80u32, 80u32);
            let mut buf = vec![0u8; (w * h * 4) as usize];
            let (mut text, mut cache) = (Text::new(&[], |_| None), GlassCache::default());
            let mut c = Canvas::new(&mut buf, w, h, 1.0, (0.0, 0.0), &mut text, &mut cache).unwrap();
            c.glass(Rect::new(0.0, 0.0, 80.0, 80.0), 8.0, &Backdrop::plain(1920, 1080, wall), &g);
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
        let mut back = Backdrop::plain(1920, 1080, Rgba(10, 60, 80, 1.0));
        let w = back.map.width() as usize;
        for (n, p) in back.map.data_mut().chunks_exact_mut(4).enumerate() {
            if n % w < 7 {
                p.fill(255);
            }
        }
        let g = Glass { tint: Rgba(9, 20, 32, 0.48), dye: Rgba(118, 196, 255, 1.0), shadow: 1.0, clear: 0.9 };
        for (s, r) in [(1.0, Rect::new(23.0, 8.0, 160.0, 36.0)), (1.25, Rect::new(23.0, 8.0, 120.0, 36.0)), (1.0, Rect::new(23.4, 8.3, 120.0, 40.0)), (1.0, Rect::new(23.37, 8.0, 319.0, 36.0)), (1.0, Rect::new(23.8, 8.0, 319.0, 36.0))] {
            let (w, h) = (360u32, 90u32);
            let mut buf = vec![0u8; (w * h * 4) as usize];
            let mut text = Text::new(&[], |_| None);
            let mut cache = GlassCache::default();
            let mut c = Canvas::new(&mut buf, w, h, s, (0.0, 0.0), &mut text, &mut cache).unwrap();
            c.glass(r, r.h / 2.0, &back, &g);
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
        let g = Glass { tint: Rgba(18, 17, 26, 0.45), dye: Rgba(196, 160, 255, 1.0), shadow: 1.0, clear: 0.45 };
        let on = |light: f32| {
            let (t, c) = readable(&g, light);
            light * c + (1.0 - c) * (g.dyed_light(light) * (1.0 - t) + 0.07 * t)
        };
        assert!(on(1.0) <= 0.43, "{}", on(1.0));
        assert!(on(0.6) <= 0.43);
        assert_eq!(readable(&g, 0.2), (0.45, 0.45), "koyu duvar kagidinda ayara dokunulmaz");
    }
}
