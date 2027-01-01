//! Sarki sozu sahnesi, lyrics videolarindaki gibi: her kelime soylendigi anda buyukten kuculerek yerine
//! oturur, soylenirken kapagin renginde parlar. Gelisi sarkinin havasina uyar: sakin sarkida satir soluk
//! durur ve kelimeler yavasca aydinlanir, popta firlayip kivilcim sacar, sert sarkida kutu icinde carpar.
//! Geri vokal ana sozun altinda kucuk bir yanki olarak gecer.

use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::lyrics::{self, Line, Mood};
use crate::text::Weight;
use crate::theme::mix;

/// Kelime bu kadar erken gelir ki tam soylenirken yerine otursun.
const EARLY: f64 = lyrics::EARLY;
/// Kelimenin yerine oturmasi, saniye
const POP: f32 = 0.30;
/// Kivilcimlarin omru
const SPARK: f32 = 0.55;

/// Satirin sahnedeki bir parcasi
struct Piece {
    text: String,
    x: f32,
    w: f32,
    row: usize,
    from: f64,
    to: f64,
}

/// Bir kelime: yazi, basi, sonu, geri vokal mi?
type Word = (String, f64, f64, bool);

/// Kelimeler ve zamanlari. Servis kelime zamani vermediyse satir basinda hizla art arda gelirler.
fn split(l: &Line) -> Vec<Word> {
    let raw: Vec<(&str, f64, f64)> = if l.words.is_empty() {
        l.text.split_inclusive(' ').enumerate().map(|(n, w)| (w, l.at + n as f64 * 0.07, l.at + n as f64 * 0.07 + 0.35)).collect()
    } else {
        let mut a = 0;
        l.words.iter().map(|w| (l.text.get(std::mem::replace(&mut a, w.end)..w.end).unwrap_or(""), w.from, w.to)).collect()
    };
    let back = lyrics::backing(raw.iter().map(|w| w.0));
    // Parantez isareti ekranda gorunmez.
    raw.into_iter().zip(back).map(|((t, a, b), k)| (if k { t.replace(['(', ')'], "") } else { t.into() }, a, b, k)).collect()
}

/// Kelimeleri en cok iki satira, sigan en buyuk boyda dizer. Donen: parcalar, boy, satir sayisi.
fn lay(c: &mut Canvas, words: &[Word], room: f32, big: f32) -> (Vec<Piece>, f32, usize) {
    let mut size = big;
    loop {
        let mut wide = |s: &str| c.own(|c| c.text.line(s, size * c.s, Weight::Bold)).width / c.s;
        let gap = wide("n n") - wide("nn");
        let w: Vec<f32> = words.iter().map(|w| wide(w.0.trim())).collect();
        let step = |n: usize| w[n] + if words[n].0.ends_with(' ') { gap } else { 0.0 };
        let all: f32 = (0..w.len()).map(step).sum();
        // Iki satira bolunecekse satirlar birbirine yakin boyda olsun; hece ortasindan bolunmez.
        let cut = if all <= room {
            w.len()
        } else {
            let mut x = 0.0;
            let mut best = (f32::MAX, w.len());
            for n in 0..w.len().saturating_sub(1) {
                x += step(n);
                if words[n].0.ends_with(' ') {
                    best = if x.max(all - x) < best.0 { (x.max(all - x), n + 1) } else { best };
                }
            }
            best.1
        };
        let rows = [0..cut, cut..w.len()];
        let long = rows.iter().map(|r| r.clone().map(step).sum::<f32>()).fold(0.0, f32::max);
        if long > room + gap && size > 11.0 {
            size = (size * (room / long).max(0.7) - 0.25).max(11.0);
            continue;
        }
        let mut out = Vec::new();
        for (row, r) in rows.into_iter().enumerate() {
            let len: f32 = r.clone().map(step).sum::<f32>();
            let last = if r.end > r.start && words[r.end - 1].0.ends_with(' ') { gap } else { 0.0 };
            let mut x = -(len - last) / 2.0;
            for n in r {
                out.push(Piece { text: words[n].0.trim().into(), x, w: w[n], row, from: words[n].1, to: words[n].2 });
                x += step(n);
            }
        }
        return (out, size, if cut < w.len() { 2 } else { 1 });
    }
}

/// Hedefi biraz asip geri oturan gecis, 0..1
fn settle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.3 * t * t * t + 1.3 * t * t
}

fn chance(n: usize) -> f32 {
    let mut h = (n as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    ((h >> 40) & 0xffff) as f32 / 65535.0
}

/// Sahnenin gorunusu
pub struct Look {
    /// En buyuk yazi boyu
    pub size: f32,
    /// Kelimenin ve kivilcimlarin rengi
    pub glow: Rgba,
    /// Duvar kagidinin ustunde yazinin altina golge girer.
    pub shade: bool,
    /// Isigin tasmayacagi alan ve kosesi
    pub clip: Option<(Rect, f32)>,
    pub mood: Mood,
}

/// Ayar "kendiliginden" degilse secilen hava, oyleyse sarkininki.
pub fn mood(ctx: &crate::state::Ctx, lines: &[Line]) -> Mood {
    match ctx.cfg.verse {
        1 => Mood::Calm,
        2 => Mood::Pop,
        3 => Mood::Hard,
        _ => lyrics::mood(lines),
    }
}

fn glow(c: &mut Canvas, k: &Look, at: (f32, f32), radius: f32, a: f32) {
    match k.clip {
        Some((r, corner)) => c.glow_in(r, corner, at, radius, k.glow.a(a)),
        None => c.glow(at, radius, k.glow.a(a)),
    }
}

/// `n`. satiri `r` icine cizer. `t`: bu satira gecis, 0..1; onceki satir bu sirada ucup gider.
pub fn stage(c: &mut Canvas, r: Rect, lines: &[Line], n: usize, pos: f64, t: f32, k: &Look) {
    let part = |l: &Line| -> (Vec<Word>, Vec<Word>) { split(l).into_iter().partition(|w| !w.3) };
    // Sakin sarkida eski satir yavas soner, digerlerinde cabuk kacar.
    let (out, fly) = if k.mood == Mood::Calm { (0.7, 9.0) } else { (0.4, 20.0) };
    if n > 0 && !lines[n - 1].text.is_empty() {
        let (main, back) = part(&lines[n - 1]);
        if t < out {
            let f = t / out;
            let up = Rect { y: r.y - fly * f, ..r };
            c.with_alpha((1.0 - f).powi(2), |c| words(c, up, &main, !back.is_empty(), n - 1, f64::MAX, 1.0 - 0.14 * f, k));
        }
        // Satirin sonundaki yanki, yeni satir gelse de duyuldugu kadar durur.
        if back.last().is_some_and(|w| pos < w.1 + lyrics::ECHO) && !main.is_empty() {
            echo(c, r, &back, pos, true, k);
        }
    }
    let Some(l) = lines.get(n) else { return };
    if l.text.is_empty() {
        // Calgi arasi
        let z = settle(t);
        glow(c, k, (r.cx(), r.cy()), 34.0 * z, 0.5 * t);
        return c.icon(crate::icons::Icon::Music, (r.cx(), r.cy()), k.size * z, WHITE.a(0.92 * t));
    }
    let (main, back) = part(l);
    if k.mood == Mood::Calm {
        c.with_alpha((t * 1.4).min(1.0), |c| words(c, r, &main, !back.is_empty(), n, pos, 1.0, k));
    } else {
        words(c, r, &main, !back.is_empty(), n, pos, 1.0, k);
    }
    echo(c, r, &back, pos, !main.is_empty(), k);
}

/// Geri vokal: ana sozun altinda kucuk ve soluk. `under` degilse (satir bastan sona koro) ortada durur.
fn echo(c: &mut Canvas, r: Rect, w: &[Word], pos: f64, under: bool, k: &Look) {
    if w.is_empty() {
        return;
    }
    let (all, size, rows) = lay(c, w, r.w - 40.0, k.size * if under { 0.5 } else { 0.72 });
    let high = size * 1.2;
    let rows = high * (rows as f32 - 1.0);
    let top = if under { r.y + r.h - size * 1.05 - rows } else { r.cy() - rows / 2.0 };
    let col = mix(k.glow, WHITE, 0.6);
    // Son kelimeden sonra butunu birlikte soner.
    let gone = if under { ((pos - w[w.len() - 1].1 - lyrics::ECHO + 0.5) / 0.5).clamp(0.0, 1.0) as f32 } else { 0.0 };
    for p in &all {
        let age = (pos - p.from + EARLY) as f32;
        if age <= 0.0 {
            continue;
        }
        let show = (age / 0.35).min(1.0);
        let ease = 1.0 - (1.0 - show).powi(3);
        let q = c.own(|c| c.text.line(&p.text, (size * c.s).round(), Weight::SemiBold));
        let (x, y) = (r.cx() + p.x + (1.0 - ease) * 10.0, top + p.row as f32 * high);
        c.with_alpha(ease * (1.0 - gone), |c| {
            if k.shade {
                c.draw(&q, x, y + 1.2, crate::gfx::BLACK.a(0.4 * (1.0 - c.tone())));
            }
            c.draw(&q, x, y, col.a(if under { 0.72 } else { 0.86 }));
        });
    }
}

/// `low`: altta yankiya yer birakilir.
#[allow(clippy::too_many_arguments)]
fn words(c: &mut Canvas, r: Rect, w: &[Word], low: bool, n: usize, pos: f64, zoom: f32, k: &Look) {
    if w.is_empty() {
        return;
    }
    let r = if low { Rect { h: r.h - k.size * 0.62, ..r } } else { r };
    let (all, size, rows) = lay(c, w, r.w - 12.0, k.size * if low { 0.92 } else { 1.0 });
    let high = size * 1.22;
    let top = r.cy() - high * (rows as f32 - 1.0) / 2.0;
    let light = mix(k.glow, WHITE, 0.45);
    // Sirasi gelmemis kelime; duvar kagidinin ustunde daha belirgin durmazsa kaybolur.
    let rest = if k.shade { 0.46 } else { 0.2 };
    let (pop, cool) = match k.mood {
        Mood::Calm => (0.75, 0.85),
        Mood::Pop => (POP, 0.45),
        Mood::Hard => (0.13, 0.12),
    };
    for (i, w) in all.iter().enumerate() {
        let age = (pos - w.from + EARLY) as f32;
        let (mx, my) = (r.cx() + (w.x + w.w / 2.0) * zoom, top + w.row as f32 * high * zoom);
        let put = |c: &mut Canvas, z: f32, (dx, dy): (f32, f32), a: f32, col: Rgba| {
            // Boy tam piksele yuvarlanir; her karede yeni harf resmi cikarilmasin.
            let q = c.own(|c| c.text.line(&w.text, (size * zoom * z * c.s).round().max(6.0), Weight::Bold));
            let (x, y) = (mx - q.width / c.s / 2.0 + dx, my + dy);
            c.with_alpha(a, |c| {
                if k.shade && col.0 > 120 {
                    c.draw(&q, x, y + 1.5, crate::gfx::BLACK.a(0.45 * (1.0 - c.tone())));
                }
                c.draw(&q, x, y, col);
            });
        };
        if age <= 0.0 {
            if k.mood == Mood::Calm {
                put(c, 1.0, (0.0, 0.0), rest, WHITE);
            }
            continue;
        }
        // Soylenen kelime renkli durur, bitince yavasca beyazlar.
        let hot = 1.0 - ((pos - w.to) as f32 / cool).clamp(0.0, 1.0);
        let u = (age / pop).clamp(0.0, 1.0);
        // Cercevesiz widget'ta isik pencerenin kenarinda kesilmesin.
        let most = if k.clip.is_some() { f32::MAX } else { (my - r.y).min(r.y + r.h - my) + 14.0 };
        match k.mood {
            Mood::Calm => {
                let e = u * u * (3.0 - 2.0 * u);
                glow(c, k, (mx, my), (w.w * 0.7 + size * 0.9).min(most), 0.26 * hot * e);
                // Boy degismez: kelime durdugu yerde aydinlanir, bir an hafifce yukselir.
                put(c, 1.0, (0.0, -2.5 * (e * std::f32::consts::PI).sin()), rest + (1.0 - rest) * e, mix(WHITE, light, 0.7 * hot));
            }
            Mood::Pop => {
                let p = settle(u);
                let show = (age / 0.10).clamp(0.0, 1.0);
                if hot > 0.01 {
                    let beat = 1.0 + 0.6 * (1.0 - (age / 0.4).min(1.0));
                    glow(c, k, (mx, my), ((w.w * 0.62 + size * 0.7) * beat).min(most), 0.50 * hot * show);
                }
                if age < SPARK {
                    sparks(c, (mx, my), (w.w / 2.0, size), age / SPARK, n * 31 + i, light);
                }
                // Satirdan satira degisen gelis: buyukten, asagidan, yukaridan
                let (from, drop) = match n % 3 {
                    0 => (1.75, 0.0),
                    1 => (1.25, size * 0.9),
                    _ => (0.45, -size * 0.5),
                };
                let z = (from + (1.0 - from) * p) * (1.0 + 0.05 * hot * u);
                put(c, z, (0.0, drop * (1.0 - p)), show, mix(WHITE, light, hot));
            }
            Mood::Hard => {
                // Buyukten carpar, kisa bir an titrer; soylenen kelime dolu kutudadir.
                let e = u * u;
                let shake = 3.0 * (1.0 - ((age - pop) / 0.16).clamp(0.0, 1.0)) * u * (age * 95.0).sin();
                let z = 2.1 - 1.1 * e;
                if hot > 0.01 && pos < f64::MAX {
                    let (bw, bh) = ((w.w + size * 0.34) * (0.9 + 0.1 * e), size * 1.12);
                    c.fill(Rect::new(mx - bw / 2.0 + shake, my - bh / 2.0, bw, bh), size * 0.2, light.a(hot * e));
                }
                put(c, z, (shake, 0.0), (0.25 + 0.75 * u).min(1.0), mix(WHITE, Rgba(14, 14, 18, 1.0), if e > 0.8 { hot } else { 0.0 }));
            }
        }
    }
}

/// Kelimenin cevresinden sacilan isik taneleri.
fn sparks(c: &mut Canvas, at: (f32, f32), half: (f32, f32), t: f32, seed: usize, col: Rgba) {
    let far = 1.0 - (1.0 - t).powi(3);
    for i in 0..9 {
        let f = |k: usize| chance(seed * 97 + i * 7 + k);
        let turn = (i as f32 + f(0)) / 9.0 * std::f32::consts::TAU;
        let run = 6.0 + (8.0 + 18.0 * f(1)) * far;
        let p = (at.0 + turn.cos() * (half.0 + run), at.1 + turn.sin() * (half.1 * 0.45 + run * 0.7) + 7.0 * t * t);
        let d = (2.2 + 2.6 * f(2)) * (1.0 - t);
        c.fill(Rect::new(p.0 - d / 2.0, p.1 - d / 2.0, d, d), d / 2.0, col.a((1.0 - t) * 0.95));
    }
}

#[cfg(test)]
mod tests {
    use crate::gfx::{Canvas, GlassCache};
    use crate::lyrics::{Line, Word};
    use crate::state::{Ctx, Media, Words};
    use crate::text::Text;
    use crate::ui::{island::Island, widgets, Surface};
    use std::time::Instant;

    /// Uydurma sozlerle acik adanin birkac ani, kapali ada ve widget; `BUGU_RESIM` verilen yere yan yana yazar (2400x2160 BGRA).
    #[test]
    #[ignore]
    fn soz_resmi() {
        let file = std::env::var("BUGU_RESIM").unwrap();
        let line = |at: f64, s: &str| {
            let (mut end, mut words) = (0, Vec::new());
            for (n, w) in s.split_inclusive(' ').enumerate() {
                end += w.len();
                words.push(Word { end, from: at + n as f64 * 0.5, to: at + n as f64 * 0.5 + 0.5 });
            }
            Line { at, text: s.into(), words }
        };
        let k = 2.0f32;
        let (w, h) = (2400usize, 2160usize);
        let mut px = [70u8, 50, 40, 255].repeat(w * h);
        let mut text = Text::new(&[], |_| None);
        // (acik mi, sarkinin ani, satir gecisi icin beklenen kare, efekt)
        let shots = [(true, 10.6f64, 60, 1), (true, 21.2, 60, 1), (true, 10.6, 60, 2), (true, 11.75, 60, 2), (true, 10.6, 60, 3), (true, 21.2, 60, 3), (true, 40.9, 60, 2), (false, 11.1, 60, 3)];
        for (at, (open, pos, wait, mood)) in shots.into_iter().enumerate() {
            let now = Instant::now();
            let mut c = Ctx::empty((600.0, 500.0));
            c.scale = k;
            (c.cfg.lyrics, c.cfg.verse) = (true, mood);
            c.cfg.decor = crate::ui::decor::Style::Off;
            let mut cover = tiny_skia::Pixmap::new(64, 64).unwrap();
            cover.data_mut().chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[150, 40, 230, 255]));
            let art = Some(std::sync::Arc::new(cover));
            let song = |pos| Some(Media { title: "Deneme Şarkısı".into(), artist: "Buğu".into(), art: art.clone(), playing: false, pos, dur: 200.0, at: now, can_seek: true });
            let mut last = line(30.0, "Bu satırın kelime zamanı yok hepsi birden gelir");
            last.words.clear();
            c.state.words = Words::Lines(std::sync::Arc::new(vec![line(2.0, "Yollar uzar gece boyu"), line(10.0, "Bir ışık yanar (hey, hey)"), line(20.0, "Sabaha kadar söyler rüzgar bu şehrin sokaklarında"), last, line(40.0, "(Uzaktan gelen koro)")]));
            let mut run = |s: &mut dyn Surface, c: &mut Ctx, x0: usize, y0: usize| {
                c.now = now;
                c.state.media = song(pos.floor() - 2.0);
                s.changed(c);
                let b = s.bounds(c);
                let (bw, bh) = ((b.w * k) as usize, (b.h * k) as usize);
                let mut buf = vec![0u8; bw * bh * 4];
                let mut cache = GlassCache::default();
                let mut go = |s: &mut dyn Surface, c: &Ctx, n: usize| {
                    s.paint(c, &mut Canvas::new(&mut buf, bw as u32, bh as u32, k, (0.0, 0.0), &mut text, &mut cache).unwrap());
                    for _ in 0..n {
                        s.tick(c, 1.0 / 60.0);
                    }
                };
                go(s, c, 200);
                c.state.media = song(pos);
                s.changed(c);
                go(s, c, wait);
                go(s, c, 0);
                for (n, q) in buf.chunks_exact(4).enumerate() {
                    let (x, y) = ((n % bw + x0) as isize - bw as isize / 2, n / bw + y0);
                    if x >= 0 && (x as usize) < w && y < h {
                        let i = (y * w + x as usize) * 4;
                        (0..3).for_each(|j| px[i + j] = (q[j] as u32 + px[i + j] as u32 * (255 - q[3] as u32) / 255).min(255) as u8);
                    }
                }
            };
            let mut i = Island::new(&c);
            if open {
                i.force_open(&c, crate::ui::island::MUSIC);
            }
            let (x0, y0) = (w / 4 + at % 2 * w / 2, at / 2 * 540);
            run(&mut i, &mut c, x0, y0);
            if !open {
                let mut card = widgets::Card::new(&crate::state::Widget { kind: widgets::Kind::Lyrics, pos: (0.0, 0.0), screen: 0, size: 1 });
                run(&mut card, &mut c, x0, y0 + 120);
            }
        }
        std::fs::write(file, px).unwrap();
    }
}
