//! Windows disinda calisir: ekrani PNG olarak cizer ve cizim surelerini olcer.
//! `cargo run --release -- cikti_klasoru`

use crate::config::Config;
use crate::gfx::{swap_rb, Backdrop, Canvas, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::*;
use crate::text::Text;
use crate::timer::{Kind, Timer};
use crate::ui::{self, Surface};
use crate::weather::{City, Day, Place, Weather};
use std::sync::Arc;
use std::time::Instant;
use tiny_skia::*;

/// Mor tonlu, kendi urettigimiz deneme duvar kagidi (BGRA).
fn wallpaper(w: u32, h: u32) -> Pixmap {
    let mut m = Pixmap::new(w, h).unwrap();
    let blobs = [
        (0.18, 0.25, 0.55, [120.0, 70.0, 190.0]),
        (0.80, 0.15, 0.50, [40.0, 60.0, 140.0]),
        (0.62, 0.80, 0.60, [190.0, 80.0, 150.0]),
        (0.10, 0.95, 0.45, [30.0, 110.0, 130.0]),
        (0.95, 0.75, 0.35, [230.0, 140.0, 110.0]),
    ];
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let mut c = [22.0f32, 18.0, 34.0];
            for (bx, by, r, k) in blobs {
                let d = (((u - bx) * 1.6).powi(2) + (v - by).powi(2)).sqrt() / r;
                let a = (1.0 - d).max(0.0).powi(2);
                for i in 0..3 {
                    c[i] += (k[i] - c[i]) * a;
                }
            }
            let ridge = ((u * 9.0 + (v * 6.0).sin() * 1.3).sin() * 0.5 + 0.5) * 16.0;
            let i = ((y * w + x) * 4) as usize;
            let d = &mut m.data_mut()[i..i + 4];
            d[0] = (c[2] + ridge).min(255.0) as u8;
            d[1] = (c[1] + ridge * 0.6).min(255.0) as u8;
            d[2] = (c[0] + ridge).min(255.0) as u8;
            d[3] = 255;
        }
    }
    m
}

fn shrink(src: &Pixmap, k: u32) -> Pixmap {
    let (w, h) = (src.width() / k, src.height() / k);
    let mut out = Pixmap::new(w, h).unwrap();
    for y in 0..h {
        for x in 0..w {
            let s = ((y * k + k / 2) * src.width() + x * k + k / 2) as usize * 4;
            let d = ((y * w + x) * 4) as usize;
            out.data_mut()[d..d + 4].copy_from_slice(&src.data()[s..s + 4]);
        }
    }
    out
}

fn fake_icon(size: u32, a: Rgba, b: Rgba, text: &mut Text, letter: &str) -> Pixmap {
    let mut m = Pixmap::new(size, size).unwrap();
    let mut cache = Default::default();
    {
        let mut c = Canvas::new(m.data_mut(), size, size, size as f32 / 48.0, (0.0, 0.0), text, &mut cache).unwrap();
        let r = crate::gfx::Rect::new(2.0, 2.0, 44.0, 44.0);
        c.fill_gradient(r, 12.0, a, b);
        let l = c.text.line(letter, 26.0 * c.s, crate::text::Weight::Bold);
        c.draw(&l, 24.0 - l.width / c.s / 2.0, 24.0, WHITE);
    }
    m
}

pub fn demo(screen: (u32, u32), scale: f32, text: &mut Text) -> (Ctx, Pixmap) {
    let wp = wallpaper(screen.0, screen.1);
    let back = Backdrop::new(shrink(&wp, Backdrop::CELL));
    let px = (34.0 * scale * 1.22).ceil() as u32;
    let app = |t: &mut Text, name: &str, l: &str, a, b, pinned, n: usize, active| App {
        key: name.to_lowercase(),
        name: name.into(),
        target: String::new(),
        icon: Some(Arc::new(fake_icon(px, a, b, t, l))),
        pinned,
        windows: (0..n as isize).collect(),
        active,
        attention: false,
    };
    let mut state = State {
        apps: vec![
            app(text, "Dosya Gezgini", "D", Rgba(255, 210, 90, 1.0), Rgba(240, 150, 40, 1.0), true, 1, false),
            app(text, "Tarayıcı", "T", Rgba(90, 180, 255, 1.0), Rgba(40, 90, 230, 1.0), true, 2, true),
            app(text, "Müzik", "M", Rgba(60, 220, 130, 1.0), Rgba(20, 150, 90, 1.0), true, 1, false),
            app(text, "Sohbet", "S", Rgba(130, 140, 255, 1.0), Rgba(80, 80, 220, 1.0), true, 0, false),
            app(text, "Oyunlar", "O", Rgba(70, 80, 110, 1.0), Rgba(30, 34, 54, 1.0), true, 0, false),
            app(text, "Terminal", ">", Rgba(70, 70, 78, 1.0), Rgba(24, 24, 28, 1.0), false, 1, false),
        ],
        active_name: "Tarayıcı".into(),
        battery: Some(Battery { percent: 84, charging: false }),
        volume: Some(Volume { level: 0.6, muted: false }),
        net: Net::Wifi,
        user: "Deniz".into(),
        clock: Clock { hour: 1, minute: 13, weekday: 0, day: 27, month: 12, year: 2026 },
        ..Default::default()
    };
    state.notes = Notes {
        open: true,
        items: [("Sunucuyu yedekle", true), ("Yeni bölümü yükle", false), ("28 Aralık 09:30 dişçi randevusu", false), ("Akşam için market alışverişi yap, süt ve ekmeği unutma", false), ("18:00 kargoyu ver", false)]
            .map(|(t, done)| Note { text: t.into(), done })
            .to_vec(),
        ..Default::default()
    };
    state.active_icon = state.apps[1].icon.clone();
    let day = |weekday, code, hi, lo, rain| Day { weekday, code, hi, lo, rain, ..Default::default() };
    state.weather = Some(Weather {
        temp: 7.4, feels: 4.6, humidity: 71, wind: 12.3, code: 2, day: false,
        days: vec![
            day(6, 2, 9.0, 1.0, Some(10)), day(0, 61, 7.0, 3.0, Some(70)), day(1, 73, 2.0, -4.0, Some(85)),
            day(2, 3, 3.0, -2.0, Some(5)), day(3, 0, 6.0, -1.0, Some(0)), day(4, 95, 8.0, 2.0, Some(60)),
        ],
        ..Default::default()
    });
    let mut art = Pixmap::new(160, 160).unwrap();
    let data = wallpaper(160, 160);
    art.data_mut().copy_from_slice(data.data());
    state.media = Some(Media {
        title: "Gece Yolculuğu".into(),
        artist: "Örnek Sanatçı".into(),
        art: Some(Arc::new(art)),
        playing: true,
        pos: 131.0,
        dur: 239.0,
        at: Instant::now(),
        can_seek: true,
    });
    let ctx = Ctx {
        cfg: Config { city: Some(City { name: "Ankara".into(), at: Some((39.92, 32.85)) }), ..Default::default() },
        state,
        back,
        screen: (screen.0 as f32 / scale, screen.1 as f32 / scale),
        scale,
        fit: 1.0,
        low: false,
        strip: false,
        at: 0,
        now: Instant::now(),
    };
    (ctx, wp)
}

fn demo_panels(ctx: &mut Ctx) {
    let icon = |n: usize| ctx.state.apps[n].icon.clone();
    let row = |name: &str, i: Option<Arc<Pixmap>>, cpu, mb: u64, count, system| Proc {
        key: name.to_lowercase(), name: name.into(), icon: i, cpu, mem: mb << 20, count, pids: Vec::new(), system, ..Default::default()
    };
    let rows = vec![
        row("Tarayıcı", icon(1), 6.4, 2140, 23, false),
        row("Sohbet", icon(3), 1.8, 486, 6, false),
        row("Müzik", icon(2), 0.7, 312, 5, false),
        row("Oyunlar", icon(4), 0.2, 208, 3, false),
        row("Windows Gezgini", icon(0), 0.4, 164, 2, true),
        row("Masaüstü Pencere Yöneticisi", None, 2.1, 121, 1, true),
        row("Terminal", icon(5), 0.0, 88, 2, false),
        row("Hizmetler", None, 0.3, 71, 64, true),
    ];
    let wave = |a: f32, b: f32| (0..HISTORY).map(|i| a + b * ((i as f32 * 0.4).sin() * (i as f32 * 0.13).cos())).collect();
    ctx.state.sys = Sys {
        cpu: 14.0, mem_used: 9 << 30, mem_total: 16 << 30, own_mem: 0, own_cpu: 0.0,
        rows, cpu_hist: wave(24.0, 20.0), mem_hist: wave(56.0, 5.0), ..Default::default()
    };
    let names = ["Steam", "Stüdyo", "Sistem Bilgisi", "Fotoğraf Stüdyosu"];
    ctx.state.entries = Arc::new(
        names.iter().map(|n| Entry { name: n.to_string(), target: n.to_string(), uses: 0 }).collect(),
    );
    let voice = |n: usize, level, muted, live| Voice {
        key: ctx.state.apps[n].key.clone(), name: ctx.state.apps[n].name.clone(), icon: ctx.state.apps[n].icon.clone(), mic: false, level, muted, live,
    };
    ctx.state.mic = Some(0.8);
    ctx.state.voices_ready = true;
    ctx.state.voices = vec![
        voice(2, 0.72, false, true), voice(1, 0.4, false, true), voice(3, 1.0, true, false), voice(4, 0.55, false, false),
        Voice { key: "sistem".into(), name: "Sistem sesleri".into(), icon: None, mic: false, level: 0.3, muted: false, live: false },
        Voice { key: "mik|sohbet".into(), mic: true, ..voice(3, 1.0, false, true) },
    ];
    for (n, e) in names.iter().enumerate() {
        ctx.state.entry_icons.insert(e.to_string(), icon(n + 1).unwrap());
    }
}

pub struct Shot {
    pub ms: f32,
    pub px: (u32, u32),
}

/// Parcayi duvar kagidinin ustune cizer; ortalama cizim suresini doner.
pub fn stamp(dst: &mut Pixmap, ctx: &Ctx, s: &mut dyn Surface, text: &mut Text) -> Shot {
    s.changed(ctx);
    for _ in 0..240 {
        if !s.tick(ctx, 1.0 / 120.0) {
            break;
        }
    }
    let mut size = (0, 0);
    let mut buf = Vec::new();
    let mut origin = (0, 0);
    let mut took = 0.0;
    let mut cache = Default::default();
    const N: usize = 40;
    for n in 0..N + 3 {
        let b = s.bounds(ctx);
        size = ((b.w * ctx.scale).ceil() as u32, (b.h * ctx.scale).ceil() as u32);
        origin = ((b.x * ctx.scale).round() as i32, (b.y * ctx.scale).round() as i32);
        buf.resize((size.0 * size.1 * 4) as usize, 0);
        let t = Instant::now();
        let mut c =
            Canvas::new(&mut buf, size.0, size.1, ctx.scale, (origin.0 as f32, origin.1 as f32), text, &mut cache).unwrap();
        s.paint(ctx, &mut c);
        if n >= 3 {
            took += t.elapsed().as_secs_f32();
        }
        for _ in 0..120 {
            if !s.tick(ctx, 1.0 / 120.0) {
                break;
            }
        }
    }
    let img = PixmapRef::from_bytes(&buf, size.0, size.1).unwrap();
    dst.draw_pixmap(origin.0, origin.1, img, &PixmapPaint::default(), Transform::identity(), None);
    Shot { ms: took / N as f32 * 1000.0, px: size }
}

pub fn save(mut m: Pixmap, path: &str) {
    swap_rb(m.data_mut());
    #[cfg(not(windows))]
    m.save_png(path).unwrap();
    // Windows derlemesinde PNG yazicisi yoktur: en, boy (4'er bayt) ve ham RGBA.
    #[cfg(windows)]
    {
        let mut v = [m.width().to_le_bytes(), m.height().to_le_bytes()].concat();
        v.extend_from_slice(m.data());
        std::fs::write(path, v).unwrap();
    }
}

/// `cargo run -- klasor sahne`: yalnizca arka planlar
fn scenes(out: &str) {
    let d = Config::default();
    let tone = crate::scene::Tone { dark: d.tint, accent: d.accent };
    for (n, (s, name)) in crate::scene::Scene::ALL.into_iter().enumerate() {
        let t = Instant::now();
        let v = s.render(1920, 1080, &tone);
        println!("sahne {name}: {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
        save(Pixmap::from_vec(v, IntSize::from_wh(1920, 1080).unwrap()).unwrap(), &format!("{out}/sahne-{n}.png"));
    }
}

pub fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    if std::env::args().nth(2).as_deref() == Some("sahne") {
        return scenes(&out);
    }
    let mut text = Text::new(&["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"], |p| {
        std::fs::read(p).ok().map(|v| &*v.leak())
    });
    for (file, size, scale) in [("1080p", (1920, 1080), 1.0), ("1440p", (2560, 1440), 1.5)] {
        let (mut ctx, wp) = demo(size, scale, &mut text);
        // 1: normal gorunum
        let mut a = wp.clone();
        for (n, s) in ui::all(&ctx).iter_mut().enumerate() {
            let r = stamp(&mut a, &ctx, s.as_mut(), &mut text);
            println!("{file} parca {n}: {:.2} ms  {}x{}", r.ms, r.px.0, r.px.1);
        }
        save(a, &format!("{out}/{file}-normal.png"));
        // 2: ada acik, fare dock'ta
        let mut b = wp.clone();
        let mut dock = ui::dock::Dock::new(&ctx);
        let w = dock.bounds(&ctx);
        dock.hover(&ctx, Some((w.w / 2.0 + 8.0, w.h - 30.0)));
        let r = stamp(&mut b, &ctx, &mut dock, &mut text);
        println!("{file} dock uzerinde fare: {:.2} ms", r.ms);
        let mut isl = ui::island::Island::new(&ctx);
        isl.force_open(&ctx, 0);
        let r = stamp(&mut b, &ctx, &mut isl, &mut text);
        println!("{file} ada acik: {:.2} ms", r.ms);
        ctx.state.media = None;
        ctx.state.battery = None;
        ctx.state.active_name = String::new();
        stamp(&mut b, &ctx, &mut ui::bar::Active::new(), &mut text);
        stamp(&mut b, &ctx, &mut ui::bar::Status::new(), &mut text);
        save(b, &format!("{out}/{file}-acik.png"));
        // 3: paneller
        let (mut ctx, _) = demo(size, scale, &mut text);
        ctx.state.brightness = Some(0.72);
        demo_panels(&mut ctx);
        for (name, which) in [("sistem", Panel::System), ("hizli", Panel::Quick), ("arama", Panel::Launcher), ("baslat", Panel::Start), ("takvim", Panel::Calendar), ("tema", Panel::Themes), ("sehir", Panel::Calendar), ("mikser", Panel::Mixer), ("hesap", Panel::Launcher)] {
            let mut m = wp.clone();
            ctx.state.notes.open = false;
            for s in ui::all(&ctx).iter_mut() {
                stamp(&mut m, &ctx, s.as_mut(), &mut text);
            }
            let mut p = ui::panel(which, &ctx);
            let b = p.bounds(&ctx);
            match which {
                Panel::System => drop(p.hover(&ctx, Some((b.w - 60.0, 118.0 + 36.0 * 2.0 + 20.0)))),
                Panel::Launcher if name == "hesap" => "250*18 + %20".chars().for_each(|c| drop(p.key(&ctx, ui::Key::Char(c)))),
                Panel::Launcher => "st".chars().for_each(|c| drop(p.key(&ctx, ui::Key::Char(c)))),
                Panel::Quick | Panel::Themes | Panel::Start | Panel::Widgets | Panel::Walls | Panel::Settings | Panel::Clips | Panel::Ask | Panel::Style | Panel::Weather => {}
                Panel::Calendar if name == "sehir" => {
                    let place = |n: &str, a: &str| Place { city: City { name: n.into(), at: None }, area: a.into() };
                    ctx.state.places =
                        Places::Found(vec![place("Çankaya", "Ankara, Türkiye"), place("Çanakkale", "Türkiye"), place("Çankırı", "Türkiye")]);
                    p.click(&ctx, (80.0, 336.0), ui::Button::Left);
                    "çank".chars().for_each(|c| drop(p.key(&ctx, ui::Key::Char(c))));
                }
                Panel::Calendar | Panel::Mixer => {}
            }
            let r = stamp(&mut m, &ctx, p.as_mut(), &mut text);
            println!("{file} panel {name}: {:.2} ms  {}x{}", r.ms, r.px.0, r.px.1);
            save(m, &format!("{out}/{file}-{name}.png"));
        }
        if scale == 1.0 {
            let mut m = wp.clone();
            let (mut c, _) = demo(size, scale, &mut text);
            c.state.notes.open = false;
            c.state.timer = Some(Timer::new(Kind::Focus, 25, Instant::now() - std::time::Duration::from_secs(400)));
            c.state.vitals = Vitals { cpu: 0.27, mem: 0.62, disk: Some(189), down: 3_600_000, up: 146_000 };
            c.cfg.city = Some(City { name: "Ankara".into(), at: Some((39.93, 32.86)) });
            c.state.board.water = 3;
            c.state.clock.hour = 14;
            c.state.words = Words::Lines(Arc::new(crate::lyrics::lrc("[00:01.00] Yollar uzar gece boyu\n[02:00.00] Bir ışık yanar uzakta\n[03:00.00] Bekler beni sabaha kadar")));
            c.cfg.lyrics = true;
            for (k, ..) in ui::widgets::Kind::ALL {
                let pos = match k {
                    ui::widgets::Kind::Day => (670.0, 120.0),
                    ui::widgets::Kind::Lyrics => (670.0, 800.0),
                    _ => ui::widgets::free_spot(&c.state.board, k, 0, c.screen),
                };
                c.state.board.items.push(Widget { kind: k, pos, screen: 0, size: 1 });
            }
            for s in ui::all(&c).iter_mut() {
                stamp(&mut m, &c, s.as_mut(), &mut text);
            }
            for w in c.state.board.items.clone() {
                let r = stamp(&mut m, &c, &mut ui::widgets::Card::new(&w), &mut text);
                println!("{file} widget {}: {:.2} ms", w.kind.name(), r.ms);
            }
            c.state.timer = None;
            let mut w = c.state.board.items[5];
            w.pos = (620.0, 300.0);
            stamp(&mut m, &c, &mut ui::widgets::Card::new(&w), &mut text);
            stamp(&mut m, &c, &mut ui::widgets::Gallery::new(&c), &mut text);
            save(m, &format!("{out}/{file}-widget.png"));
            // Vitrin: kendi sahnemiz, widget'lar, ada ve dock
            let (mut c, _) = demo(size, scale, &mut text);
            let tone = crate::scene::Tone { dark: c.cfg.tint, accent: c.cfg.accent };
            let mut m = Pixmap::from_vec(crate::scene::Scene::Aurora.render(size.0, size.1, &tone), IntSize::from_wh(size.0, size.1).unwrap()).unwrap();
            c.back = Backdrop::new(shrink(&m, Backdrop::CELL));
            crate::theme::ALL[2].look.put(&mut c.cfg);
            (c.state.notes.open, c.state.clock.hour) = (false, 21);
            c.state.vitals = Vitals { cpu: 0.12, mem: 0.41, disk: Some(189), down: 3_600_000, up: 146_000 };
            c.cfg.city = Some(City { name: "Ankara".into(), at: Some((39.93, 32.86)) });
            c.cfg.decor = ui::decor::Style::Only(ui::decor::Kind::Snow);
            use ui::widgets::Kind as W;
            for (kind, pos) in [(W::Day, (670.0, 150.0)), (W::Weather, (24.0, 64.0)), (W::System, (24.0, 234.0)), (W::Clock, (1636.0, 64.0)), (W::Music, (1636.0, 192.0))] {
                c.state.board.items.push(Widget { kind, pos, screen: 0, size: 1 });
            }
            for s in ui::all(&c).iter_mut() {
                stamp(&mut m, &c, s.as_mut(), &mut text);
            }
            for w in c.state.board.items.clone() {
                stamp(&mut m, &c, &mut ui::widgets::Card::new(&w), &mut text);
            }
            save(m, &format!("{out}/{file}-vitrin.png"));
            // Dock stilleri, stil paneli ve buyuk oklar
            let mut m = wp.clone();
            for (n, s) in crate::config::Shape::ALL.into_iter().enumerate() {
                let (mut c, _) = demo(size, scale, &mut text);
                c.cfg.dock_shape = s.0;
                c.cfg.decor = ui::decor::Style::Only(ui::decor::Kind::Snow);
                let mut d = ui::dock::Dock::new(&c);
                let b = d.bounds(&c);
                d.hover(&c, Some((b.w / 2.0 + 30.0, b.h - 30.0)));
                let mut one = Pixmap::new(size.0, size.1).unwrap();
                let r = stamp(&mut one, &c, &mut d, &mut text);
                println!("{file} dock {}: {:.2} ms", s.2, r.ms);
                m.draw_pixmap(-620, -(5 - n as i32) * 150, one.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            let (mut c, _) = demo(size, scale, &mut text);
            (c.cfg.arrow, c.cfg.dock_shape) = ("tema".into(), crate::config::Shape::Neon);
            stamp(&mut m, &c, ui::panel(Panel::Style, &c).as_mut(), &mut text);
            for (y, a) in crate::pointer::ALL[1..].iter().enumerate() {
                let k = crate::pointer::paint(a.0, c.cfg.accent).unwrap();
                for (x, r) in crate::pointer::Role::ALL.iter().enumerate() {
                    let (p, _) = crate::pointer::draw(r.0, &k, 48, 0.2).unwrap();
                    m.draw_pixmap(700 + x as i32 * 58, 60 + y as i32 * 62, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
            }
            save(m, &format!("{out}/{file}-stil.png"));
            // Yeni paneller yan yana
            let mut m = wp.clone();
            let (mut c, _) = demo(size, scale, &mut text);
            c.state.notes.open = false;
            c.cfg.scene = "Kutup Işığı".into();
            let tone = crate::scene::Tone { dark: c.cfg.tint, accent: c.cfg.accent };
            c.state.walls = crate::scene::Scene::ALL.iter().map(|s| Arc::new(Pixmap::from_vec(s.0.render(167, 94, &tone), IntSize::from_wh(167, 94).unwrap()).unwrap())).collect();
            c.state.clips = ["#C4A0FF", "https://github.com", "Akşam yedide kapıda ol", "fn main() {\n    println!(\"selam\");\n}", "Toplantı notları: bütçe, takvim, sorumlular"].map(|t| crate::state::Kept { what: crate::state::Clip::Text(t.into()), at: Instant::now(), app: String::new(), icon: None }).to_vec();
            c.state.talk.has_key = true;
            let say = |me, t: &str| crate::ask::Turn { me, text: t.into() };
            c.state.talk.turns = vec![say(true, "Kutup ışığı nasıl oluşur?"), say(false, "Güneş'ten gelen yüklü parçacıklar Dünya'nın manyetik alanına takılıp kutuplara yönelir.\n\n•  Oksijen yeşil ve kırmızı\n•  Azot mavi ve mor ışır"), say(true, "En iyi nerede görülür?")];
            c.state.talk.busy = true;
            for (which, dx) in [(Panel::Walls, 0.0), (Panel::Settings, -400.0), (Panel::Ask, -850.0), (Panel::Quick, -1320.0)] {
                let mut p = ui::panel(which, &c);
                let mut one = Pixmap::new(size.0, size.1).unwrap();
                let r = stamp(&mut one, &c, p.as_mut(), &mut text);
                println!("{file} yeni panel {which:?}: {:.2} ms", r.ms);
                m.draw_pixmap(dx as i32, 0, one.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            save(m, &format!("{out}/{file}-paneller.png"));
            let mut m = wp.clone();
            stamp(&mut m, &c, ui::panel(Panel::Clips, &c).as_mut(), &mut text);
            c.state.talk.has_key = false;
            stamp(&mut m, &c, ui::panel(Panel::Ask, &c).as_mut(), &mut text);
            save(m, &format!("{out}/{file}-pano.png"));
            // Susler: her satirda uc sus, ustte ada altta dock
            let mut m = Pixmap::new(1920, 1080).unwrap();
            m.draw_pixmap(0, 0, wp.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            for (n, k) in ui::decor::Kind::ALL.iter().enumerate() {
                let (mut c, _) = demo((640, 270), 1.0, &mut text);
                c.back = Backdrop::plain(640, 270, Rgba(70, 60, 110, 1.0));
                c.cfg.decor = ui::decor::Style::Only(k.0);
                c.state.media = None;
                c.state.hello = (n % 3 == 1).then(|| k.2.to_string());
                let mut p = Pixmap::new(640, 270).unwrap();
                p.fill(Color::from_rgba8(58, 44, 40, 255));
                let mut i = ui::island::Island::new(&c);
                if n % 3 == 0 {
                    c.state.media = ctx.state.media.clone();
                    i.changed(&c);
                }
                stamp(&mut p, &c, &mut i, &mut text);
                let mut d = ui::dock::Dock::new(&c);
                d.hover(&c, Some((400.0, 4.0)));
                (0..60).for_each(|_| drop(d.tick(&c, 1.0 / 60.0)));
                stamp(&mut p, &c, &mut d, &mut text);
                m.draw_pixmap((n % 3) as i32 * 640, (n / 3) as i32 * 270, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            save(m, &format!("{out}/{file}-sus.png"));
        }
        // Adanin halleri
        let ago = |s| Instant::now() - std::time::Duration::from_secs(s);
        let files = ["C:\\B\\Tatil planı 2027.docx", "C:\\B\\fatura.pdf", "C:\\B\\kedi.jpg", "C:\\B\\Proje", "C:\\B\\ses kaydı.mp3", "C:\\B\\not.txt", "C:\\B\\arsiv.zip"];
        let shelf: Vec<Item> = files.iter().enumerate().map(|(n, f)| Item { icon: ctx.state.apps.get(n).and_then(|a| a.icon.clone()), ..Item::new(f) }).collect();
        for (name, mac) in [("ada-haller", true), ("ada-haller-hap", false)] {
            let mut m = wp.clone();
            let (mut c, _) = demo(size, scale, &mut text);
            c.cfg.mac_island = mac;
            let song = c.state.media.take();
            let step = 142.0 * scale;
            for n in 0..16 {
                c.state.media = None;
                c.state.timer = None;
                c.state.shelf = Vec::new();
                (c.state.dropping, c.state.toast, c.state.toasts_more) = (None, None, 0);
                let mut open = None;
                match n {
                    0 => {}
                    1 => c.state.media = song.clone(),
                    2 => c.state.timer = Some(Timer::new(Kind::Focus, 25, ago(400))),
                    3 => (c.state.media, c.state.timer, c.state.shelf) = (song.clone(), Some(Timer::new(Kind::Count, 10, ago(137))), shelf[..3].to_vec()),
                    4 => c.state.shelf = shelf[..2].to_vec(),
                    5 => c.state.dropping = Some(3),
                    6 => c.state.toast = Some(Toast { id: 1, app: "Sohbet".into(), title: "Ayşe".into(), body: "Akşam geliyor musun? Bilet aldım, yedide kapıda ol, geç kalırsan ararım".into(), icon: c.state.apps[3].icon.clone(), glyph: Icon::Bell, act: None, stay: false, now: false, extra: None }),
                    7 => (c.state.toast, c.state.toasts_more) = (Some(Toast { id: 2, app: "Odak".into(), title: "Mola vakti, 5 dakika".into(), body: String::new(), icon: None, glyph: Icon::Coffee, act: None, stay: false, now: false, extra: None }), 2),
                    8 => open = Some(1),
                    9 => (c.state.timer, open) = (Some(Timer::new(Kind::Focus, 25, ago(400))), Some(1)),
                    10 => (c.state.timer, open) = (Some(Timer::new(Kind::Count, 90, ago(137))), Some(1)),
                    11 => open = Some(2),
                    14 => (c.state.vitals, open) = (Vitals { cpu: 0.27, mem: 0.62, ..Default::default() }, Some(4)),
                    15 => (c.state.mic, open) = (Some(0.8), Some(5)),
                    12 => (c.state.shelf, open) = (shelf.clone(), Some(2)),
                    _ => (c.state.media, c.state.timer, c.state.shelf, open) = (song.clone(), Some(Timer::new(Kind::Count, 5, ago(20))), shelf[..1].to_vec(), Some(0)),
                }
                let mut i = ui::island::Island::new(&c);
                if let Some(p) = open {
                    i.force_open(&c, p);
                    if n == 12 {
                        stamp(&mut wp.clone(), &c, &mut i, &mut text);
                        i.hover(&c, Some((400.0, 40.0)));
                    }
                }
                let mut one = Pixmap::new(wp.width(), wp.height()).unwrap();
                let r = stamp(&mut one, &c, &mut i, &mut text);
                if mac {
                    println!("{file} ada {n}: {:.2} ms", r.ms);
                }
                let dx = if n < 8 { -0.25 } else { 0.25 } * wp.width() as f32;
                m.draw_pixmap(dx as i32, ((n % 8) as f32 * step * 0.94) as i32, one.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            save(m, &format!("{out}/{file}-{name}.png"));
        }
        // Sozler, mikrofon, kulaklik, hatirlatma
        {
            let mut m = wp.clone();
            let (mut c, _) = demo(size, scale, &mut text);
            let song = c.state.media.take();
            let lines = |s: &str| Words::Lines(Arc::new(crate::lyrics::lrc(s)));
            let words = lines("[02:00.00] Işıklar sönerken yola çıktım\n[02:10.50] Gece uzun, yol bizim\n[02:20.00] Rüzgâr anlatır gerisini\n[03:00.00] son");
            let long = lines("[02:10.50] Bu satır öyle uzun ki adaya sığmıyor, önce küçülüyor sonra kesiliyor işte\n[02:20.00] kısa");
            let one = |n: &str, mic, cam| Use { key: n.into(), name: n.into(), mic, cam };
            let set = Some(Headset { name: "Kulaklık".into(), percent: 80 });
            let toast = |a: &str, t: &str, b: &str, g| Some(Toast::new(a, t, b, g));
            for n in 0..15usize {
                let s = &mut c.state;
                (s.media, s.timer, s.toast, s.headset) = (None, None, None, None);
                (s.uses, s.mic_off, s.words) = (Vec::new(), false, Words::None);
                c.cfg.lyrics = false;
                let mut open = None;
                match n {
                    0 => (s.media, s.words, c.cfg.lyrics) = (song.clone(), words.clone(), true),
                    1 => (s.media, s.words, c.cfg.lyrics, s.uses) = (song.clone(), words.clone(), true, vec![one("Discord", true, false)]),
                    2 => (s.media, s.words, c.cfg.lyrics) = (song.clone(), long.clone(), true),
                    3 => (s.media, s.words, c.cfg.lyrics, open, s.headset) = (song.clone(), words.clone(), true, Some(0), set.clone()),
                    4 => (s.media, s.words, c.cfg.lyrics, open) = (song.clone(), Words::Missing, true, Some(0)),
                    5 => (s.media, s.headset, open) = (song.clone(), set.clone(), Some(0)),
                    6 => (s.uses, open) = (vec![one("Discord", true, false), one("Google Chrome", true, true)], Some(3)),
                    7 => (s.mic_off, s.uses, open) = (true, ["Discord", "Zoom", "Steam", "OBS Studio"].iter().map(|n| one(n, true, false)).collect(), Some(3)),
                    8 => s.mic_off = true,
                    9 => (s.uses, s.timer) = (vec![one("Discord", true, true)], Some(Timer::new(Kind::Count, 10, ago(137)))),
                    10 => s.toast = toast("Hatırlatma · 18:00", "kargoyu ver", "Bitti saymak için tıkla", Icon::Alarm),
                    11 => s.toast = toast("Kulaklık bağlandı", "WH-1000XM4", "Şarjı %80", Icon::Headphones),
                    12 => s.toast = toast("Mikrofon", "Discord mikrofonunu açtı", "Susturmak için tıkla", Icon::Mic),
                    13 => s.toast = toast("Ekrandaki yazı", "Kopyalandı", "Wi-Fi şifresi: kahve2027, misafir ağı akşam 11'de kapanır", Icon::Scan),
                    _ => (s.media, open) = (song.clone(), Some(0)),
                }
                let mut i = ui::island::Island::new(&c);
                if let Some(p) = open {
                    i.force_open(&c, p);
                }
                let mut one = Pixmap::new(wp.width(), wp.height()).unwrap();
                stamp(&mut one, &c, &mut i, &mut text);
                let dx = ((n % 3) as f32 - 1.0) * wp.width() as f32 / 3.0;
                m.draw_pixmap(dx as i32, ((n / 3) as f32 * 205.0 * scale) as i32, one.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            save(m, &format!("{out}/{file}-ada-yeni.png"));
        }
        // Ada acilirken ve kapanirken ara kareler
        for mac in [true, false] {
            let mut m = wp.clone();
            let (mut c, _) = demo(size, scale, &mut text);
            c.cfg.mac_island = mac;
            c.state.shelf = shelf[..3].to_vec();
            let mut i = ui::island::Island::new(&c);
            stamp(&mut wp.clone(), &c, &mut i, &mut text);
            for n in 0..14 {
                if n == 0 {
                    i.force_open(&c, 2);
                }
                if n == 7 {
                    (0..200).for_each(|_| drop(i.tick(&c, 1.0 / 120.0)));
                    i.hover(&c, None);
                    i.tick(&c, 0.4);
                }
                (0..4).for_each(|_| drop(i.tick(&c, 1.0 / 120.0)));
                let b = i.bounds(&c);
                let (w, h) = ((b.w * scale).ceil() as u32, (b.h * scale).ceil() as u32);
                let mut one = Pixmap::new(wp.width(), h).unwrap();
                one.draw_pixmap(0, 0, wp.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                let mut buf = vec![0; (w * h * 4) as usize];
                let at = ((b.x * scale).round(), 0.0);
                i.paint(&c, &mut Canvas::new(&mut buf, w, h, scale, at, &mut text, &mut Default::default()).unwrap());
                one.draw_pixmap(at.0 as i32, 0, PixmapRef::from_bytes(&buf, w, h).unwrap(), &PixmapPaint::default(), Transform::identity(), None);
                let dx = if n < 7 { -0.25 } else { 0.25 } * wp.width() as f32;
                m.draw_pixmap(dx as i32, ((n % 7) as f32 * 142.0 * scale) as i32, one.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            save(m, &format!("{out}/{file}-ada-hareket-{}.png", if mac { "mac" } else { "hap" }));
        }
        // 4: pencere onizleme; canli goruntunun yerine duvar kagidindan bir parca konur.
        let mut m = wp.clone();
        let mut dock = ui::dock::Dock::new(&ctx);
        let b = dock.bounds(&ctx);
        dock.hover(&ctx, Some((b.w / 2.0 - 30.0, b.h - 30.0)));
        let (key, x) = dock.over_app(&ctx).flatten().unwrap_or(("tarayıcı".into(), ctx.screen.0 / 2.0));
        let win = |id, t: &str, ratio, live| PeekWin { id, title: t.into(), ratio, live };
        let peek = Peek {
            key,
            icon: ctx.state.apps[1].icon.clone(),
            x,
            wins: vec![win(1, "Yeni sekme", 16.0 / 9.0, true), win(2, "Haftalık plan ve alışveriş listesi", 1.2, true), win(3, "İndirilenler", 1.6, false)],
        };
        ctx.state.peek = Some(peek.clone());
        stamp(&mut m, &ctx, &mut dock, &mut text);
        let mut card = ui::peek::Card::new(&ctx, peek);
        let q = card.bounds(&ctx);
        card.hover(&ctx, Some((150.0, 80.0)));
        let r = stamp(&mut m, &ctx, &mut card, &mut text);
        println!("{file} onizleme: {:.2} ms  {}x{}  {:?}", r.ms, r.px.0, r.px.1, (q.x, q.y));
        for (_, h, _) in card.holes() {
            let (sx, sy) = (h.w * scale / wp.width() as f32, h.h * scale / wp.height() as f32);
            let t = Transform::from_scale(sx, sy).post_translate(h.x * scale, h.y * scale);
            m.draw_pixmap(0, 0, wp.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, t, None);
        }
        save(m, &format!("{out}/{file}-onizleme.png"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::Hour;

    /// README'nin resimleri, ornek verilerle. Ekrana hicbir sey acmaz.
    /// `BUGU_RESIM=klasor cargo test readme_resimleri -- --ignored`
    #[test]
    #[ignore]
    fn readme_resimleri() {
        let out = std::env::var("BUGU_RESIM").unwrap();
        // `BUGU_DIL=1`: ayni resimler Azerice
        crate::lang::set(std::env::var("BUGU_DIL").map_or(0, |v| v.parse().unwrap()));
        let (size, scale) = ((2880u32, 1620u32), 1.5f32);
        let mut text = Text::new(&[], |_| None);
        let (mut c, _) = demo(size, scale, &mut text);
        let tone = crate::scene::Tone { dark: c.cfg.tint, accent: c.cfg.accent };
        let wall = |s: crate::scene::Scene| Pixmap::from_vec(s.render(size.0, size.1, &tone), IntSize::from_wh(size.0, size.1).unwrap()).unwrap();
        let bg = wall(crate::scene::Scene::Aurora);
        c.back = Backdrop::new(shrink(&bg, Backdrop::CELL));
        demo_panels(&mut c);
        (c.state.notes.open, c.state.clock.hour, c.state.brightness) = (false, 21, Some(0.72));
        c.state.vitals = Vitals { cpu: 0.12, mem: 0.41, disk: Some(189), down: 3_600_000, up: 146_000 };
        c.state.board.water = 5;
        c.cfg.scene = "Kutup Işığı".into();
        c.cfg.decor = ui::decor::Style::Only(ui::decor::Kind::Snow);
        c.cfg.lyrics = true;
        c.state.words = Words::Lines(Arc::new(crate::lyrics::lrc("[02:00.00] Işıklar sönerken\n[02:08.50] Gece uzun, yol bizim\n[02:20.00] Rüzgâr anlatır gerisini\n[03:00.00] son")));
        // Kar yalnizca simgeleri degil, saatleri de tutsun: hava kis gununden.
        let w = c.state.weather.as_mut().unwrap();
        (w.minute, w.gust, w.dir, w.press, w.view, w.dew) = (21 * 60 + 13, Some(24.0), Some(320), Some(1016.0), Some(18_000.0), Some(2.4));
        w.hours = (0..25)
            .map(|n| Hour {
                hour: ((21 + n) % 24) as u8,
                temp: 4.0 + 3.6 * ((n as f32 - 1.0) / 4.0).cos(),
                code: [2, 3, 61, 61, 73, 73, 3, 2, 1, 0, 2, 3, 3][n / 2],
                rain: Some([5, 30, 70, 65, 40, 10, 0][n / 4]),
                wind: 12.0,
                day: (11..20).contains(&n),
            })
            .collect();
        for (hi, lo, code, rain) in [(9.0, 3.0, 61, 55), (11.0, 4.0, 2, 10), (12.0, 5.0, 0, 0), (7.0, 1.0, 3, 20)] {
            w.days.push(Day { weekday: (6 + w.days.len() as u8) % 7, code, hi, lo, rain: Some(rain), ..Default::default() });
        }
        w.days.iter_mut().for_each(|d| (d.sun, d.uv, d.sum) = (Some((488, 1050)), Some(1.6), Some(2.8)));
        let s = &mut c.state.sys;
        let wave = |a: f32, b: f32, k: f32| (0..HISTORY).map(|i| a + b * (i as f32 * k).sin() + b * 0.5 * (i as f32 * k * 2.7 + 1.0).sin()).collect::<Vec<_>>();
        (s.cpu, s.gpu, s.cards) = (27.0, Some(41.0), vec![Card { name: "GeForce RTX".into(), load: 41.0, used: 3 << 30, total: 12 << 30 }]);
        (s.cpu_hist, s.mem_hist, s.gpu_hist, s.net_hist) = (wave(30.0, 16.0, 0.35), wave(54.0, 2.0, 0.1), wave(44.0, 25.0, 0.22), wave(3e6, 2e6, 0.4));
        s.cores = wave(40.0, 30.0, 0.9)[..16].to_vec();
        (s.down, s.up, s.disk, s.procs, s.threads, s.uptime, s.own_mem, s.own_cpu, s.tick) = (2_400_000, 180_000, 9_000_000, 212, 3120, 15_300, 37 << 20, 0.8, 9);
        for (n, r) in s.rows.iter_mut().enumerate() {
            r.open = !r.system;
            (r.gpu, r.io) = ([12.0, 3.0, 0.4, 0.0][n % 4], [900_000, 40_000, 0, 3_000_000][n % 4]);
        }
        c.state.walls = crate::scene::Scene::ALL.iter().map(|s| Arc::new(Pixmap::from_vec(s.0.render(251, 141, &tone), IntSize::from_wh(251, 141).unwrap()).unwrap())).collect();
        let small = |s: crate::scene::Scene, w: u32, h: u32| Arc::new(Pixmap::from_vec(s.render(w, h, &tone), IntSize::from_wh(w, h).unwrap()).unwrap());
        let kept = |what, app: usize| Kept { what, at: Instant::now(), app: c.state.apps[app].name.clone(), icon: c.state.apps[app].icon.clone() };
        let shot = crate::state::Shot { png: vec![0; 410_000], small: small(crate::scene::Scene::ALL[1].0, 168, 104), size: (1920, 1080), mark: 1 };
        c.state.clips = vec![
            kept(Clip::Image(Arc::new(shot)), 1),
            kept(Clip::Text("Akşam yedide kapıda ol".into()), 3),
            kept(Clip::Text("#40A0FF".into()), 1),
            kept(Clip::Files(vec!["C:\\Belgeler\\rapor.pdf".into(), "C:\\Belgeler\\tablo.xlsx".into()]), 0),
            kept(Clip::Text("fn main() {\n    println!(\"selam\");\n}".into()), 5),
        ];
        c.state.clip_big = Some((1, small(crate::scene::Scene::ALL[1].0, 1200, 675)));
        c.state.talk.has_key = true;
        let say = |me, t: &str| crate::ask::Turn { me, text: t.into() };
        c.state.talk.turns = vec![say(true, "Kutup ışığı nasıl oluşur?"), say(false, "Güneş'ten gelen yüklü parçacıklar Dünya'nın manyetik alanına takılıp kutuplara yönelir.\n\n•  Oksijen yeşil ve kırmızı\n•  Azot mavi ve mor ışır"), say(true, "En iyi nerede görülür?")];

        // Masaustu
        let mut m = bg.clone();
        use ui::widgets::Kind as W;
        for (kind, pos) in [(W::Day, (670.0, 150.0)), (W::Weather, (24.0, 64.0)), (W::System, (24.0, 234.0)), (W::Clock, (1636.0, 64.0)), (W::Music, (1636.0, 192.0)), (W::Water, (1636.0, 316.0))] {
            c.state.board.items.push(Widget { kind, pos, screen: 0, size: 1 });
        }
        // Serit yalnizca buyutulmus pencerenin ustunde gorunur.
        for s in ui::all(&c).iter_mut().filter(|s| !s.strip()) {
            (0..400).for_each(|_| s.play(&c, 0.05));
            stamp(&mut m, &c, s.as_mut(), &mut text);
        }
        for w in c.state.board.items.clone() {
            stamp(&mut m, &c, &mut ui::widgets::Card::new(&w), &mut text);
        }
        save(m, &format!("{out}/masaustu.png"));

        // Paneller: her biri kendi yerinde cizilir, cevresinden kesilir.
        let cut = |m: &Pixmap, b: crate::gfx::Rect, name: &str| {
            let k = |v: f32| (v * scale) as i32;
            let (x0, y0) = (k(b.x).max(0), k(b.y).max(0));
            let (x1, y1) = (k(b.x + b.w).min(size.0 as i32), k(b.y + b.h).min(size.1 as i32));
            let r = IntRect::from_ltrb(x0, y0, x1, y1).unwrap();
            save(m.clone_rect(r).unwrap(), &format!("{out}/{name}.png"));
        };
        for (name, which) in [
            ("hava", Panel::Weather), ("sistem", Panel::System), ("hizli", Panel::Quick), ("arama", Panel::Launcher), ("baslat", Panel::Start), ("takvim", Panel::Calendar), ("tema", Panel::Themes),
            ("ses", Panel::Mixer), ("arkaplan", Panel::Walls), ("ayarlar", Panel::Settings), ("pano", Panel::Clips), ("yapayzeka", Panel::Ask), ("stil", Panel::Style),
        ] {
            let mut m = bg.clone();
            let mut p = ui::panel(which, &c);
            if which == Panel::Launcher {
                "250*18 + %20".chars().for_each(|k| drop(p.key(&c, ui::Key::Char(k))));
            }
            if which == Panel::Clips {
                p.key(&c, ui::Key::Down);
                p.key(&c, ui::Key::Up);
            }
            let b = p.bounds(&c);
            stamp(&mut m, &c, p.as_mut(), &mut text);
            cut(&m, b, name);
        }
        // Aramada dosyalar
        let hit = |n: &str, p: &str| FileHit { name: n.into(), place: p.into(), path: n.into() };
        c.state.files = vec![hit("Tatil planı.docx", "Belgeler"), hit("Tatil 2026", "Resimler"), hit("tatil-butce.xlsx", "Belgeler › Hesap")];
        (0..3).for_each(|n| drop(c.state.entry_icons.insert(c.state.files[n].path.clone(), c.state.apps[n].icon.clone().unwrap())));
        let mut m = bg.clone();
        let mut p = ui::panel(Panel::Start, &c);
        "tatil".chars().for_each(|k| drop(p.key(&c, ui::Key::Char(k))));
        stamp(&mut m, &c, p.as_mut(), &mut text);
        cut(&m, p.bounds(&c), "arama-dosya");
        let mut m = bg.clone();
        let mut i = ui::island::Island::new(&c);
        i.force_open(&c, 0);
        stamp(&mut m, &c, &mut i, &mut text);
        cut(&m, i.bounds(&c), "ada");
        // Dock stilleri alt alta
        let row = (118.0 * scale) as i32;
        let mut m = Pixmap::new((760.0 * scale) as u32, 6 * row as u32).unwrap();
        for (n, s) in crate::config::Shape::ALL.into_iter().enumerate() {
            c.cfg.dock_shape = s.0;
            let mut one = bg.clone();
            stamp(&mut one, &c, &mut ui::dock::Dock::new(&c), &mut text);
let x = (size.0 - m.width()) as i32 / 2;
            let part = one.clone_rect(IntRect::from_xywh(x, size.1 as i32 - row, m.width(), row as u32).unwrap()).unwrap();
            m.draw_pixmap(0, n as i32 * row, part.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        save(m, &format!("{out}/dock.png"));
    }
}
