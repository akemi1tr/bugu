//! ayarlar.ini. Dosya kaydedilince program ayarlari kendiliginden yeniden okur.

use crate::gfx::Rgba;
use crate::ui::decor::Style;
use crate::weather::{round2, City};

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub name: String,
    /// Acilacak sey: .lnk, .exe, klasor, ya da `shell:AppsFolder\...`
    pub target: String,
    /// Acik pencereyle eslestirme anahtari: exe adi ya da uygulama kimligi, kucuk harf.
    pub key: String,
}

/// Sabiti verilen anahtarin onune koyar (None = sona); zaten varsa oradan alir.
pub fn put_pin(pins: &mut Vec<Pin>, pin: Pin, next: Option<&str>) {
    pins.retain(|p| p.key != pin.key);
    let at = next.and_then(|k| pins.iter().position(|p| p.key == k)).unwrap_or(pins.len());
    pins.insert(at, pin);
}

/// Arka plan ne zaman degissin: (ayardaki adi, gorunen adi)
pub const TURNS: [(&str, &str); 4] = [("kapali", "Kapalı"), ("saatlik", "Saatte bir"), ("gunluk", "Her gün"), ("gunduz_gece", "Gündüz ve gece")];

/// Dock kullanilmayinca saklansin mi: (ayardaki adi, gorunen adi)
/// Sozlerin gelisi: ayar dosyasindaki ad, gorunen ad
pub const VERSES: [(&str, &str); 4] = [("kendiliginden", "Şarkıya göre"), ("sakin", "Sakin"), ("pop", "Pop"), ("sert", "Sert")];
pub const HIDES: [(&str, &str); 3] = [("windows", "Windows gibi"), ("evet", "Hep gizlen"), ("hayir", "Hep dursun")];

/// Dock'un govdesi nasil gorunsun?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Glass,
    Black,
    /// Baslat, sabitler ve aciklar ayri ayri adalarda
    Islands,
    /// Her simge kendi baloncugunda
    Bubbles,
    /// Koyu govde, isikli kenar
    Neon,
    /// Yalnizca simgeler
    Bare,
}

impl Shape {
    pub const ALL: [(Shape, &'static str, &'static str); 6] = [
        (Shape::Glass, "cam", "Cam"),
        (Shape::Black, "siyah", "Siyah"),
        (Shape::Islands, "adalar", "Adalar"),
        (Shape::Bubbles, "baloncuk", "Baloncuk"),
        (Shape::Neon, "neon", "Neon"),
        (Shape::Bare, "yalin", "Yalın"),
    ];
    fn key(self) -> &'static str {
        Self::ALL.iter().find(|s| s.0 == self).map_or("cam", |s| s.1)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub tint: Rgba,
    /// Camin saydamligi: 0 = temanin rengine boyali, 0.9 = saf cam.
    pub clear: f32,
    /// Kenarin isigi ne kadar kirdigi, 0..1
    pub lens: f32,
    /// Kirilan kenarin kalinligi
    pub bezel: f32,
    /// Arkadakinin bulanikligi, 0..1
    pub blur: f32,
    /// Kenarda renklerin ayrismasi, 0..1
    pub split: f32,
    /// Kenardaki isik yansimasi, 0..1
    pub shine: f32,
    /// Temanin rengi cama ne kadar islesin, 0..1; 0 = macOS gibi renksiz cam
    pub color: f32,
    /// Yazi ve simgeler arkanin parlakligina gore beyaz ya da koyu olsun
    pub adapt: bool,
    /// Cam arkasinda oynayani canli gostersin
    pub live: bool,
    pub accent: Rgba,
    /// Renkler duvar kagidindan alinsin; duvar kagidi degisince kendiliginden uyar.
    pub wallpaper_colors: bool,
    pub shadow: f32,
    pub icon: f32,
    pub zoom: f32,
    pub radius: f32,
    pub speed: f32,
    pub max_fps: u32,
    pub dock: bool,
    /// `HIDES` sirasi
    pub dock_hide: usize,
    /// Simgeler macOS'taki gibi ayni yuvarlak karenin icinde dursun.
    pub plates: bool,
    /// Kuculen pencere dock'taki simgesine aksin.
    pub genie: bool,
    /// Dock'un sonunda cop kutusu dursun.
    pub bin: bool,
    /// `lang::LANGS` sirasi
    pub lang: usize,
    pub island: bool,
    /// Ada her ekranda dursun; kapaliyken tektir ve ustu bos ekrana gecer.
    pub islands: bool,
    /// Fare ustune gelince ada tiklamadan acilsin.
    pub island_hover: bool,
    /// Sag alt kose masaustunu gostersin.
    pub desk_corner: bool,
    /// Win, Win+A, Win+S ve ses tuslari Buğu'nun parcalarini acsin.
    pub win_keys: bool,
    /// true: mac tarzi siyah ada, false: cam ada.
    pub mac_island: bool,
    pub dock_shape: Shape,
    /// Fare oku stili ("yok" = Windows'unki) ve boyu, yuzde
    pub arrow: String,
    pub arrow_size: u32,
    /// Son secilen sahnenin adi; bos = kendi resmi
    pub scene: String,
    /// Arka plan kendiliginden degissin: 0 kapali, 1 saatte bir, 2 her gun, 3 gunduz ve gece
    pub turn: usize,
    /// Hareketli arka plan; bos = kapali
    pub video: String,
    /// Bostaki adada arada goz kirpan yuz ve selam.
    pub face: bool,
    /// Dock'un ve adanin mevsim susu
    pub decor: Style,
    /// Fare gelince birkac parca dussun.
    pub flurry: bool,
    /// Dock'un ustunde gezen penguen
    pub pal: bool,
    pub bar: bool,
    pub hide_taskbar: bool,
    pub reserve: bool,
    /// Uygulama buyutulunce ada ve ust bar kalksin, ust taraf uygulamaya kalsin. Dock kalir.
    pub tuck: bool,
    pub clock24: bool,
    /// Dock simgesinin ustunde bekleyince pencerelerin kucuk goruntusu ciksin.
    pub peek: bool,
    /// Hava durumu sehri. None = hava durumu kapali, internete hic baglanilmaz.
    pub city: Option<City>,
    /// Windows bildirimleri adada da gorunsun.
    pub toasts: bool,
    /// Tam ekran oyun acilinca oyun modu kendiliginden acilsin.
    pub auto_game: bool,
    /// Odak dongusu, dakika
    pub focus: u32,
    pub rest: u32,
    /// Calan sarkinin sozleri; acikken sarkinin adi internete sorulur.
    pub lyrics: bool,
    /// `VERSES` sirasi
    pub verse: usize,
    /// Bir uygulama mikrofonu ya da kamerayi acinca haber ver.
    pub privacy: bool,
    /// Yeni surum kendiliginden insin
    pub update: bool,
    /// Alt basiliyken pencere neresinden tutulursa oradan tasinir.
    pub alt_move: bool,
    /// Son kopyalananlar hatirlansin (yalnizca bellekte)
    pub clips: bool,
    /// Kullanim gecmisi yazilsin mi?
    pub past: bool,
    pub clip_key: String,
    pub ask_key: String,
    pub color_key: String,
    /// Yapay zeka: hangi servis, hangi model (bos = servisin hazir modeli), "kendi" servisin adresi
    pub ai: String,
    pub ai_model: String,
    pub ai_url: String,
    /// Bunun calismayacagi programlar, exe adi
    pub alt_skip: Vec<String>,
    /// Hizli arama kisayolu, ornek "ctrl+space". Bos = kapali.
    pub search_key: String,
    pub system_key: String,
    pub top_key: String,
    pub read_key: String,
    /// None = dosyada hic `uygulama` satiri ve isaret yok, ilk acilis.
    pub pins: Option<Vec<Pin>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tint: Rgba(28, 28, 30, 0.45),
            clear: 0.85,
            lens: 0.8,
            bezel: 16.0,
            blur: 0.06,
            split: 0.1,
            shine: 0.85,
            live: true,
            adapt: true,
            color: 0.0,
            accent: Rgba(64, 156, 255, 1.0),
            wallpaper_colors: false,
            shadow: 1.0,
            icon: 40.0,
            zoom: 1.22,
            radius: 28.0,
            speed: 1.0,
            max_fps: 0,
            dock: true,
            dock_hide: 0,
            genie: true,
            plates: false,
            bin: true,
            lang: 0,
            island: true,
            islands: true,
            island_hover: true,
            desk_corner: true,
            win_keys: true,
            mac_island: true,
            dock_shape: Shape::Glass,
            arrow: "yok".into(),
            arrow_size: 100,
            scene: String::new(),
            turn: 0,
            video: String::new(),
            face: true,
            decor: Style::Auto,
            flurry: true,
            pal: true,
            bar: true,
            hide_taskbar: true,
            reserve: true,
            tuck: true,
            clock24: true,
            peek: true,
            city: None,
            toasts: true,
            auto_game: false,
            focus: 25,
            rest: 5,
            lyrics: false,
            verse: 0,
            privacy: true,
            update: true,
            alt_move: true,
            clips: true,
            past: true,
            clip_key: "win+alt+v".into(),
            ask_key: "win+alt+a".into(),
            color_key: "win+alt+c".into(),
            ai: "gemini".into(),
            ai_model: String::new(),
            ai_url: "http://localhost:11434/v1".into(),
            alt_skip: ALT_SKIP.split(", ").map(String::from).collect(),
            search_key: "ctrl+space".into(),
            system_key: "ctrl+shift+space".into(),
            top_key: "win+ctrl+t".into(),
            read_key: "win+ctrl+y".into(),
            pins: None,
        }
    }
}

fn color(s: &str) -> Option<(u8, u8, u8)> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some(((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

fn shortcut(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect()
}

/// Alt ile suruklemeyi kendi isi icin kullanan programlar.
const ALT_SKIP: &str = "photoshop.exe, illustrator.exe, afterfx.exe, blender.exe, maya.exe, 3dsmax.exe, figma.exe, krita.exe";

/// Eski surumlerin dosyaya yazdigi aciklamalar; kullanicininki sanilmasin.
const OLD: [&str; 2] = ["# saydamlik: 0 temanın rengine boyalı cam, 90 saf cam", "# saydamlik: 0 buzlu cam, 90 neredeyse tamamen saydam"];

impl Config {
    /// Hatali ya da eksik deger varsayilana duser; bozuk dosya programi durdurmaz.
    /// Dosya eski bir surumden mi kaldi? Yeni ayarlardan biri icinde yoksa evet.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn outdated(src: &str) -> bool {
        let keys = |s: &str| -> Vec<String> {
            s.lines().filter_map(|l| Some(l.split_once('=')?.0.trim().to_string())).filter(|k| !k.starts_with('#')).collect()
        };
        let have = keys(src);
        // Uygulama satirlari istege bagli; kalan her ayar dosyada yazar.
        keys(&Self::default().render()).iter().any(|k| k != "uygulama" && !have.contains(k))
    }

    pub fn parse(src: &str) -> Self {
        let mut c = Config::default();
        let mut liquid = false;
        for line in src.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(['#', ';', '[']) {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "uygulama" {
                let mut p = v.splitn(3, '|').map(|s| s.trim().to_string());
                if let (Some(name), Some(target), Some(key)) = (p.next(), p.next(), p.next()) {
                    let (key, pins) = (key.to_lowercase(), c.pins.get_or_insert_default());
                    // Elle iki kez yazilan uygulama dock'ta bir kez durur.
                    if !target.is_empty() && !key.is_empty() && !pins.iter().any(|p| p.key == key) {
                        pins.push(Pin { name, target, key });
                    }
                }
                continue;
            }
            // Dosya adinda # olabilir.
            if k == "video" {
                c.video = v.trim_matches('"').into();
                continue;
            }
            if k == "sehir" {
                let p: Vec<&str> = v.split('|').map(str::trim).collect();
                let num = |i: usize, max: f32| {
                    let x: f32 = p.get(i)?.replace(',', ".").parse().ok()?;
                    (x.abs() <= max).then(|| round2(x))
                };
                if !p[0].is_empty() {
                    c.city = Some(City { name: p[0].chars().take(60).collect(), at: num(1, 90.0).zip(num(2, 180.0)) });
                }
                continue;
            }
            let v = v.split('#').next().filter(|x| !x.trim().is_empty()).unwrap_or(v).trim();
            let num = |lo: f32, hi: f32, d: f32| {
                v.replace(',', ".").parse::<f32>().ok().filter(|x| x.is_finite()).map_or(d, |x| x.clamp(lo, hi))
            };
            let yes = |d: bool| match v.to_lowercase().as_str() {
                "evet" | "1" | "true" | "acik" | "açık" => true,
                "hayir" | "hayır" | "0" | "false" | "kapali" | "kapalı" => false,
                _ => d,
            };
            match k {
                "cam_rengi" => {
                    if let Some((r, g, b)) = color(v) {
                        c.tint = Rgba(r, g, b, c.tint.3);
                    }
                }
                "cam_koyulugu" => c.tint.3 = num(0.0, 100.0, 45.0) / 100.0,
                "saydamlik" => c.clear = num(0.0, 90.0, 85.0) / 100.0,
                "kirilma" => (c.lens, liquid) = (num(0.0, 100.0, 80.0) / 100.0, true),
                "cam_kenari" => c.bezel = num(4.0, 40.0, 16.0),
                "bulaniklik" => c.blur = num(0.0, 100.0, 6.0) / 100.0,
                "renk_ayrismasi" => c.split = num(0.0, 100.0, 10.0) / 100.0,
                "isik" => c.shine = num(0.0, 100.0, 85.0) / 100.0,
                "cam_boyasi" => c.color = num(0.0, 100.0, 0.0) / 100.0,
                "kare_simgeler" => c.plates = yes(false),
                "cin_efekti" => c.genie = yes(true),
                "cop_kutusu" => c.bin = yes(true),
                "uyumlu_yazi" => c.adapt = yes(true),
                "canli_cam" => c.live = yes(true),
                "dock_gizlen" => c.dock_hide = HIDES.iter().position(|h| h.0 == v.to_lowercase()).unwrap_or(0),
                "ada_her_ekranda" => c.islands = yes(true),
                "ada_ustune_gelince" => c.island_hover = yes(true),
                "masaustu_kosesi" => c.desk_corner = yes(true),
                "windows_tuslari" => c.win_keys = yes(true),
                "vurgu_rengi" => {
                    if let Some((r, g, b)) = color(v) {
                        c.accent = Rgba(r, g, b, 1.0);
                    }
                }
                "golge" => c.shadow = num(0.0, 200.0, 100.0) / 100.0,
                "simge_boyutu" => c.icon = num(20.0, 64.0, 40.0),
                "simge_buyutme" => c.zoom = num(100.0, 220.0, 122.0) / 100.0,
                "kose_yuvarlakligi" => c.radius = num(0.0, 40.0, 28.0),
                "animasyon_hizi" => c.speed = num(25.0, 400.0, 100.0) / 100.0,
                "en_fazla_fps" => c.max_fps = num(0.0, 500.0, 0.0) as u32,
                "dock" => c.dock = yes(true),
                "dil" => c.lang = crate::lang::LANGS.iter().position(|l| l.0 == v.to_lowercase()).unwrap_or(0),
                "ada" => c.island = yes(true),
                "ada_stili" => c.mac_island = !v.eq_ignore_ascii_case("cam"),
                "dock_stili" => c.dock_shape = Shape::ALL.iter().find(|s| s.1 == v.to_lowercase()).map_or(Shape::Glass, |s| s.0),
                "fare_oku" => c.arrow = v.to_lowercase(),
                "fare_oku_boyu" => c.arrow_size = num(100.0, 250.0, 100.0) as u32,
                "arka_plan_degisim" => c.turn = TURNS.iter().position(|t| t.0 == v.to_lowercase()).unwrap_or(0),
                "arka_plan" => c.scene = v.into(),
                "canli_ada" => c.face = yes(true),
                "sus" => c.decor = Style::parse(v),
                "sus_hareketi" => c.flurry = yes(true),
                "penguen" => c.pal = yes(true),
                "ust_bar" => c.bar = yes(true),
                "gorev_cubugunu_gizle" => c.hide_taskbar = yes(true),
                "yer_ayir" => c.reserve = yes(true),
                "uygulamada_gizlen" => c.tuck = yes(true),
                "arama_tusu" => c.search_key = shortcut(v),
                "sistem_tusu" => c.system_key = shortcut(v),
                "ustte_tut_tusu" => c.top_key = shortcut(v),
                "yazi_oku_tusu" => c.read_key = shortcut(v),
                "sarki_sozleri" => c.lyrics = yes(false),
                "soz_efekti" => c.verse = VERSES.iter().position(|h| h.0 == v.to_lowercase()).unwrap_or(0),
                "oto_guncelleme" => c.update = yes(true),
                "mikrofon_uyarisi" => c.privacy = yes(true),
                "pano_gecmisi" => c.clips = yes(true),
                "kullanim_gecmisi" => c.past = yes(true),
                "pano_tusu" => c.clip_key = shortcut(v),
                "sor_tusu" => c.ask_key = shortcut(v),
                "renk_tusu" => c.color_key = shortcut(v),
                "yapay_zeka" => c.ai = v.to_lowercase(),
                "yapay_zeka_modeli" => c.ai_model = v.into(),
                "yapay_zeka_adresi" => c.ai_url = v.trim_end_matches('/').into(),
                "alt_tasima" => c.alt_move = yes(true),
                "alt_tasima_haric" => {
                    c.alt_skip = v.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty() && s != "yok").collect();
                }
                "renk_duvardan" => c.wallpaper_colors = yes(false),
                "pencere_onizleme" => c.peek = yes(true),
                "bildirimler" => c.toasts = yes(true),
                "oyun_otomatik" => c.auto_game = yes(false),
                "odak_dakika" => c.focus = num(1.0, 180.0, 25.0) as u32,
                "mola_dakika" => c.rest = num(1.0, 60.0, 5.0) as u32,
                "saat_24" => c.clock24 = yes(true),
                "sabitler_hazir" => {
                    if yes(false) {
                        c.pins.get_or_insert_default();
                    }
                }
                _ => {}
            }
        }
        // Eski dosyada saydamlik baska bir seydi; dokunulmamis degeri yeni camin degerine gecer.
        if !liquid && (c.clear - 0.45).abs() < 0.001 {
            c.clear = Config::default().clear;
        }
        c
    }

    /// Yalnizca gorunumu degistiren ayarlar disinda kalanlar. Bu ayni kaldiysa pencereleri
    /// yeniden kurmaya gerek yoktur, yeniden cizmek yeter.
    pub fn layout(&self) -> Config {
        let d = Config::default();
        Config {
            tint: d.tint,
            clear: d.clear,
            lens: d.lens,
            bezel: d.bezel,
            blur: d.blur,
            split: d.split,
            shine: d.shine,
            live: true,
            adapt: true,
            color: 0.0,
            genie: true,
            plates: false,
            island_hover: true,
            win_keys: true,
            accent: d.accent,
            wallpaper_colors: false,
            shadow: d.shadow,
            radius: d.radius,
            speed: d.speed,
            max_fps: 0,
            mac_island: true,
            dock_shape: Shape::Glass,
            arrow: String::new(),
            arrow_size: 100,
            scene: String::new(),
            turn: 0,
            video: String::new(),
            face: true,
            decor: Style::Auto,
            flurry: true,
            pal: true,
            clock24: true,
            peek: true,
            city: None,
            toasts: true,
            auto_game: false,
            focus: 0,
            rest: 0,
            lyrics: false,
            verse: 0,
            privacy: true,
            update: true,
            alt_move: true,
            clips: true,
            past: true,
            clip_key: String::new(),
            ask_key: String::new(),
            color_key: String::new(),
            ai: String::new(),
            ai_model: String::new(),
            ai_url: String::new(),
            alt_skip: Vec::new(),
            pins: None,
            ..self.clone()
        }
    }

    /// Dosyaya yazilacak hali; kullanicinin kendi ekledigi aciklama satirlari sonda durur.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn render_over(&self, old: &str) -> String {
        let mut s = self.render();
        let mine = "# Senin eklediğin satırlar:";
        let known = Self::default().render() + &s;
        let own: Vec<&str> = old.lines().map(str::trim).filter(|l| l.starts_with(['#', ';']) && *l != mine && !OLD.contains(l) && !known.lines().any(|k| k.trim() == *l)).collect();
        if !own.is_empty() {
            s = format!("{}\n\n{mine}\n{}\n", s.trim_end(), own.join("\n"));
        }
        s
    }

    pub fn render(&self) -> String {
        let hex = |c: Rgba| format!("{:02x}{:02x}{:02x}", c.0, c.1, c.2);
        let pct = |v: f32| (v * 100.0).round() as i32;
        let yn = |b: bool| if b { "evet" } else { "hayir" };
        let city = match &self.city {
            Some(City { name, at: Some((lat, lon)) }) => format!("{name} | {lat:.2} | {lon:.2}"),
            Some(c) => c.name.clone(),
            None => String::new(),
        };
        let mut s = format!(
            "# Buğu ayarları. Kaydettiğin an uygulanır, programı yeniden açmana gerek yok.\n\
             # Bozarsan dosyayı sil, varsayılanlar geri gelir.\n\n\
             [gorunum]\n\
             cam_rengi = {}\n\
             cam_koyulugu = {}\n\
             # saydamlik: 0 dolgun buzlu cam, 90 saf cam\n\
             saydamlik = {}\n\
             # sıvı cam: kenarın ışığı kırması, kırılan kenarın kalınlığı (4 - 40), bulanıklık,\n\
             # kenarda renklerin ayrışması ve ışık yansıması; hepsi 0 - 100\n\
             kirilma = {}\n\
             cam_kenari = {}\n\
             bulaniklik = {}\n\
             renk_ayrismasi = {}\n\
             isik = {}\n\
             # canli_cam: arkada oynayan video camın içinde de oynar; hayir dersen görüntü durur\n\
             canli_cam = {}\n\
             # uyumlu_yazi: camın arkası parlaksa yazı ve simgeler koyulaşır; hayir dersen hep beyaz kalır\n\
             uyumlu_yazi = {}\n\
             # cam_boyasi: temanın rengi cama ne kadar işlesin; 0 renksiz cam (macOS gibi), 100 tamamen boyalı\n\
             cam_boyasi = {}\n\
             vurgu_rengi = {}\n\
             # renk_duvardan: evet dersen iki rengi de duvar kâğıdından alır\n\
             renk_duvardan = {}\n\
             golge = {}\n\
             kose_yuvarlakligi = {}\n\
             simge_boyutu = {}\n\
             simge_buyutme = {}\n\n\
             # animasyon_hizi: 100 normal, 200 iki kat hızlı. en_fazla_fps: 0 = ekranın hızı.\n\
             animasyon_hizi = {}\n\
             en_fazla_fps = {}\n\n\
             [parcalar]\n\
             dock = {}\n\
             # dock_stili: {}\n\
             dock_stili = {}\n\
             # dock_gizlen: windows (Windows çubuğun kendiliğinden gizleniyorsa dock da gizlenir), evet, hayir\n\
             dock_gizlen = {}\n\
             cop_kutusu = {}\n\
             # cin_efekti: küçülen pencere macOS'taki gibi dock'taki simgesine akar\n\
             cin_efekti = {}\n\
             # kare_simgeler: evet dersen her simge macOS'taki gibi aynı yuvarlak karenin içinde durur\n\
             kare_simgeler = {}\n\
             # masaustu_kosesi: farenin sağ alt köşeye tıklaması masaüstünü gösterir\n\
             masaustu_kosesi = {}\n\
             # fare_oku: {}. boyu yüzde, 100 - 250\n\
             fare_oku = {}\n\
             fare_oku_boyu = {}\n\
             # dil: {}\n\
             dil = {}\n\
             ada = {}\n# ada_her_ekranda: hayir dersen ada tektir, ana ekranda durur\nada_her_ekranda = {}\n# ada_stili: mac (siyah, üste yapışık) ya da cam\nada_stili = {}\n\
             # ada_ustune_gelince: fare üstüne gelince tıklamadan açılsın\n\
             ada_ustune_gelince = {}\n\
             # video: hareketli arka plan, dosyanın yolu. Boşsa kapalıdır.\n\
             video = {}\n\
             arka_plan = {}\n\
             # arka_plan_degisim: {}. Favorilerin varsa onlardan, yoksa Buğu'nun sahnelerinden seçer\n\
             arka_plan_degisim = {}\n\
             # canli_ada: boşken arada göz kırpar, bilgisayarı açınca selam verir\n\
             canli_ada = {}\n\
             # sus: mevsim (kendiliğinden), yok ya da {}\n\
             sus = {}\n\
             # sus_hareketi: fare gelince birkaç kar, yaprak düşsün\n\
             sus_hareketi = {}\n\
             # penguen: dock'un üstünde gezer, karla oynar; tıklarsan sevinir\n\
             penguen = {}\n\
             ust_bar = {}\nsaat_24 = {}\n\
             pencere_onizleme = {}\n\
             # sehir: hava durumu için, örnek: sehir = Ankara. Boşsa hava durumu kapalıdır.\n\
             sehir = {}\n\
             # bildirimler: Windows bildirimleri adada da görünsün\n\
             bildirimler = {}\n\
             # odak döngüsü: kaç dakika çalışma, kaç dakika mola\n\
             odak_dakika = {}\n\
             mola_dakika = {}\n\
             # sarki_sozleri: evet dersen çalan şarkının adı ve sanatçısı lrclib.net'e sorulur\n\
             sarki_sozleri = {}\n\
             # soz_efekti: kendiliginden (şarkıya göre), sakin, pop, sert\n\
             soz_efekti = {}\n\
             # mikrofon_uyarisi: bir uygulama mikrofonu ya da kamerayı açınca haber ver\n\
             mikrofon_uyarisi = {}\n\
             # pano_gecmisi: son kopyaladıkların hatırlansın; yalnızca bellekte durur, diske yazılmaz\n\
             pano_gecmisi = {}\n\n\
             # kullanim_gecmisi: görev yöneticisindeki 30 günlük geçmiş; gecmis.txt, yalnızca bu bilgisayarda\n\
             kullanim_gecmisi = {}\n\n\
             [yapay_zeka]\n\
             # {} ya da kendi. Anahtarını Buğu'nun içinden gir, buraya yazma.\n\
             yapay_zeka = {}\n\
             # model boşsa hazır olan kullanılır; adres yalnızca \"kendi\" seçiliyken geçerlidir\n\
             yapay_zeka_modeli = {}\n\
             yapay_zeka_adresi = {}\n\n\
             [oyun]\n\
             # oyun_otomatik: tam ekran oyun açılınca oyun modu kendiliğinden açılsın\n\
             oyun_otomatik = {}\n\n\
             [windows]\n\
             # oto_guncelleme: yeni sürüm GitHub'dan kendiliğinden insin, sonraki açılışta geçilsin\n\
             oto_guncelleme = {}\n\
             gorev_cubugunu_gizle = {}\n\
             # windows_tuslari: Win, Win+A, Win+S, Win+V ve ses tuşları Windows'unkini değil Buğu'nunkini açsın\n\
             windows_tuslari = {}\n\
             # uygulamada_gizlen: bir uygulama büyütülünce üst taraf ona kalır: ada kalkar, saatli bar\n\
             # dock'un hizasına, sağ alta iner. Uygulama küçülünce yerlerine dönerler.\n\
             uygulamada_gizlen = {}\n\
             # yer_ayir: büyütülen pencereler dock'un ve üst barın altına girmesin.\n\
             yer_ayir = {}\n\
             # alt_tasima: Alt'a basılı tutup pencereyi neresinden istersen sürükle.\n\
             # Bu programlarda çalışmaz, çünkü Alt'ı kendileri kullanıyor:\n\
             alt_tasima = {}\n\
             alt_tasima_haric = {}\n\n\
             [kisayollar]\n\
             # örnek: ctrl+space, alt+space, ctrl+shift+a. Kapatmak için: yok\n\
             arama_tusu = {}\n\
             sistem_tusu = {}\n\
             ustte_tut_tusu = {}\n\
             yazi_oku_tusu = {}\n\
             pano_tusu = {}\n\
             sor_tusu = {}\n\
             renk_tusu = {}\n\n\
             [uygulamalar]\n\
             # uygulama = görünen ad | açılacak dosya | exe adı\n\
             sabitler_hazir = {}\n",
            hex(self.tint),
            pct(self.tint.3),
            pct(self.clear),
            pct(self.lens),
            self.bezel,
            pct(self.blur),
            pct(self.split),
            pct(self.shine),
            yn(self.live),
            yn(self.adapt),
            pct(self.color),
            hex(self.accent),
            yn(self.wallpaper_colors),
            pct(self.shadow),
            self.radius,
            self.icon,
            pct(self.zoom),
            pct(self.speed),
            self.max_fps,
            yn(self.dock),
            Shape::ALL.map(|s| s.1).join(", "),
            self.dock_shape.key(),
            HIDES[self.dock_hide.min(2)].0,
            yn(self.bin),
            yn(self.genie),
            yn(self.plates),
            yn(self.desk_corner),
            crate::pointer::ALL.map(|s| s.0).join(", "),
            self.arrow,
            self.arrow_size,
            crate::lang::LANGS.map(|l| l.0).join(", "),
            crate::lang::LANGS[self.lang.min(crate::lang::LANGS.len() - 1)].0,
            yn(self.island),
            yn(self.islands),
            if self.mac_island { "mac" } else { "cam" },
            yn(self.island_hover),
            self.video,
            self.scene,
            TURNS.map(|t| t.0).join(", "),
            TURNS[self.turn.min(3)].0,
            yn(self.face),
            crate::ui::decor::Kind::ALL.map(|k| k.1).join(", "),
            self.decor.key(),
            yn(self.flurry),
            yn(self.pal),
            yn(self.bar),
            yn(self.clock24),
            yn(self.peek),
            city,
            yn(self.toasts),
            self.focus,
            self.rest,
            yn(self.lyrics),
            VERSES[self.verse.min(3)].0,
            yn(self.privacy),
            yn(self.clips),
            yn(self.past),
            crate::ask::ALL.map(|p| p.key).into_iter().filter(|k| *k != "kendi").collect::<Vec<_>>().join(", "),
            self.ai,
            self.ai_model,
            self.ai_url,
            yn(self.auto_game),
            yn(self.update),
            yn(self.hide_taskbar),
            yn(self.win_keys),
            yn(self.tuck),
            yn(self.reserve),
            yn(self.alt_move),
            if self.alt_skip.is_empty() { "yok".into() } else { self.alt_skip.join(", ") },
            self.search_key,
            self.system_key,
            self.top_key,
            self.read_key,
            self.clip_key,
            self.ask_key,
            self.color_key,
            yn(self.pins.is_some()),
        );
        for p in self.pins.iter().flatten() {
            s += &format!("uygulama = {} | {} | {}\n", p.name.replace('|', " "), p.target, p.key);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kullanicinin_aciklamalari_durur() {
        let mut c = Config::default();
        let old = c.render().replace("[parcalar]", "# benim notum\n[parcalar]") + "\r\n#uygulama = X | x.exe | x.exe\r\n";
        c.icon = 60.0;
        let new = c.render_over(&old);
        assert!(new.contains("# benim notum\n#uygulama = X | x.exe | x.exe"));
        assert_eq!(Config::parse(&new), Config::parse(&c.render()));
        assert_eq!(c.render_over(&new), new, "her kayitta cogalmaz");
        assert_eq!(c.render_over(&c.render()), c.render());
        assert_eq!(c.render_over(OLD[0]), c.render(), "eski surumun aciklamasi tasinmaz");
    }

    #[test]
    fn sabit_istenen_yere_konur() {
        let p = |k: &str| Pin { name: k.into(), target: k.into(), key: k.into() };
        let mut v = vec![p("a"), p("b"), p("c")];
        let keys = |v: &[Pin]| v.iter().map(|p| p.key.clone()).collect::<String>();
        put_pin(&mut v, p("c"), Some("a"));
        assert_eq!(keys(&v), "cab");
        put_pin(&mut v, p("c"), None);
        assert_eq!(keys(&v), "abc");
        put_pin(&mut v, p("x"), Some("yok"));
        assert_eq!(keys(&v), "abcx");
        put_pin(&mut v, p("b"), Some("b"));
        assert_eq!(v.len(), 4);
    }

    #[test]
    fn yazilan_ayar_ayni_okunur() {
        let mut c = Config::default();
        c.icon = 40.0;
        c.hide_taskbar = false;
        c.accent = Rgba(1, 2, 255, 1.0);
        c.pins = Some(vec![Pin { name: "Not Defteri #1".into(), target: r"C:\a b\x.lnk".into(), key: "notepad.exe".into() }]);
        c.city = Some(City { name: "Çeşme".into(), at: Some((38.32, 26.31)) });
        c.wallpaper_colors = true;
        assert!(!Config::outdated(&c.render()));
        assert!(!Config::outdated(&c.render().replace('\n', "\r\n")));
        assert!(Config::outdated(&c.render().replace("oyun_otomatik", "eski")));
        assert!(Config::outdated("tema = koyu"));
        c.peek = false;
        c.toasts = false;
        c.auto_game = true;
        c.focus = 50;
        c.rest = 10;
        c.lyrics = true;
        c.verse = 3;
        c.privacy = false;
        c.alt_move = false;
        c.tuck = false;
        c.alt_skip = vec!["oyun.exe".into()];
        c.top_key = "f9".into();
        assert_eq!(Config::parse(&c.render()), c);
        let mut e = Config::default();
        e.pins = Some(vec![]);
        assert_eq!(Config::parse(&e.render()), e, "tum sabitler kaldirilinca yeniden iceri alinmamali");
    }

    #[test]
    fn bozuk_dosya_varsayilana_duser() {
        let c = Config::parse("\u{feff}simge_boyutu = abc\ncam_rengi = zzz\n====\ndock\nuygulama = eksik\nsimge_buyutme=NaN\nen_fazla_fps = 9999");
        assert_eq!(c.icon, 40.0);
        assert_eq!(c.tint, Config::default().tint);
        assert_eq!(c.zoom, 1.22);
        assert_eq!(c.max_fps, 500);
        assert!(c.pins.is_none());
    }

    #[test]
    fn sehir_okunur() {
        let c = |s: &str| Config::parse(s).city;
        assert_eq!(c("sehir ="), None);
        assert_eq!(c("sehir = Van"), Some(City { name: "Van".into(), at: None }));
        assert_eq!(c("sehir = Van | 38,49 | 43.38"), Some(City { name: "Van".into(), at: Some((38.49, 43.38)) }));
        assert_eq!(c("sehir = Van | 999 | x"), Some(City { name: "Van".into(), at: None }));
        assert_eq!(c("sehir = Van | NaN | 1"), Some(City { name: "Van".into(), at: None }));
    }

    #[test]
    fn eski_saydamlik_yeni_cama_gecer() {
        let d = Config::default();
        assert_eq!(Config::parse("saydamlik = 45").clear, d.clear);
        assert_eq!(Config::parse("saydamlik = 60").clear, 0.6, "elle secilen deger durur");
        assert_eq!(Config::parse("saydamlik = 45\nkirilma = 60").clear, 0.45);
        let mut c = d;
        (c.dock_hide, c.bezel, c.lens, c.win_keys) = (2, 30.0, 0.2, false);
        assert_eq!(Config::parse(&c.render()), c);
    }

    #[test]
    fn turkce_evet_hayir() {
        assert!(!Config::parse("dock = hayır").dock);
        assert!(!Config::parse("dock = hayir # yorum").dock);
        assert!(Config::parse("dock = belki").dock);
    }
}
