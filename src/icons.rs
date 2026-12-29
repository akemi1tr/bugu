//! Tek renk isaretler. Her biri `assets/icons` icindeki kendi SVG dosyasidir: 24 birimlik izgara, yuvarlak
//! uclu cizgi. `currentColor` cizer, `#fff` alttakini keser (kilidin deligi, capraz cizginin payi).
//! Yeni isaret: dosyayi ekle, asagidaki listeye adini yaz.

macro_rules! signs {
    ($($name:ident => $file:literal,)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Icon {
            $($name,)*
        }

        impl Icon {
            pub fn svg(self) -> &'static str {
                match self {
                    $(Icon::$name => include_str!(concat!("../assets/icons/", $file, ".svg")),)*
                }
            }
            #[cfg(test)]
            pub const ALL: &'static [Icon] = &[$(Icon::$name,)*];
        }
    };
}

signs! {
    Windows => "windows",
    Search => "search",
    Play => "play",
    Pause => "pause",
    Prev => "prev",
    Next => "next",
    Wifi => "wifi",
    NoNet => "nonet",
    Lan => "lan",
    VolHigh => "volhigh",
    VolLow => "vollow",
    VolMute => "volmute",
    Bell => "bell",
    Caret => "caret",
    Music => "music",
    App => "app",
    Gauge => "gauge",
    Cpu => "cpu",
    Memory => "memory",
    Close => "close",
    Moon => "moon",
    Lock => "lock",
    Power => "power",
    Restart => "restart",
    Sun => "sun",
    Files => "files",
    Shot => "shot",
    Sleep => "sleep",
    Enter => "enter",
    Notes => "notes",
    Pin => "pin",
    PinOff => "pinoff",
    Check => "check",
    Plus => "plus",
    Trash => "trash",
    CaretLeft => "caretleft",
    CaretRight => "caretright",
    MoonStars => "moonstars",
    Cloud => "cloud",
    CloudSun => "cloudsun",
    CloudMoon => "cloudmoon",
    CloudFog => "cloudfog",
    CloudRain => "cloudrain",
    CloudSnow => "cloudsnow",
    CloudBolt => "cloudbolt",
    CloudOff => "cloudoff",
    Drop => "drop",
    Pencil => "pencil",
    City => "city",
    Palette => "palette",
    Grid => "grid",
    Timer => "timer",
    Tray => "tray",
    Gamepad => "gamepad",
    Sliders => "sliders",
    Coffee => "coffee",
    Target => "target",
    File => "file",
    Speaker => "speaker",
    Mic => "mic",
    MicOff => "micoff",
    Camera => "camera",
    Headphones => "headphones",
    Quotes => "quotes",
    Calculator => "calculator",
    Scan => "scan",
    Alarm => "alarm",
    Undo => "undo",
    Widgets => "widgets",
    Clipboard => "clipboard",
    Picker => "picker",
    Sparkle => "sparkle",
    Send => "send",
    Copy => "copy",
    Key => "key",
    Down => "down",
    Up => "up",
    Disk => "disk",
    Days => "days",
    Clock => "clock",
    Unlock => "unlock",
    Image => "image",
    Gear => "gear",
    Bin => "bin",
    Home => "home",
    Monitor => "monitor",
    HeartOff => "heartoff",
    Heart => "heart",
    Click => "click",
    Ban => "ban",
    Stretch => "stretch",
    Move => "move",
    Hand => "hand",
}
