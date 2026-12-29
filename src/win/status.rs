//! Pil, ses, ag, saat ve karanlik mod. Hepsi Windows'un haber vermesiyle guncellenir.

use super::util::Target;
use crate::state::*;
use windows::core::{implement, w, Result, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Networking::WinSock::AF_UNSPEC;
use windows::Win32::System::Com::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn battery() -> Option<Battery> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    // 128: pil yok, 255: bilinmiyor.
    if s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 {
        return None;
    }
    Some(Battery { percent: s.BatteryLifePercent, charging: s.ACLineStatus == 1 })
}

pub fn net() -> Net {
    unsafe {
        let mut i = 0;
        // 8.8.8.8'e hangi baglantidan gidilirdi? Paket gonderilmez, yalnizca yonlendirme tablosuna bakilir.
        if GetBestInterface(0x0808_0808, &mut i) != 0 {
            return Net::Off;
        }
        let mut r = MIB_IF_ROW2 { InterfaceIndex: i, ..std::mem::zeroed() };
        if GetIfEntry2(&mut r).0 != 0 {
            return Net::Off;
        }
        if r.Type == IF_TYPE_IEEE80211 { Net::Wifi } else { Net::Wired }
    }
}

/// Takili Wi-Fi karti ve Bluetooth alicisi var mi? Sanal kartlar sayilmaz.
pub fn radios() -> Radios {
    use windows::Win32::Devices::Bluetooth::*;
    let mut r = Radios::default();
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut t).0 == 0 && !t.is_null() {
            let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
            // Ilk bit: gercek donanim
            r.wifi = rows.iter().any(|i| i.Type == IF_TYPE_IEEE80211 && i.InterfaceAndOperStatusFlags._bitfield & 1 != 0);
            FreeMibTable(t as *const _);
        }
        let p = BLUETOOTH_FIND_RADIO_PARAMS { dwSize: size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32 };
        let mut radio = HANDLE::default();
        if let Ok(f) = BluetoothFindFirstRadio(&p, &mut radio) {
            r.bluetooth = true;
            let _ = CloseHandle(radio);
            let _ = BluetoothFindRadioClose(f);
        }
    }
    r
}

pub fn watch_net(ui: Target, msg: u32) {
    static UI: std::sync::OnceLock<(Target, u32)> = std::sync::OnceLock::new();
    let _ = UI.set((ui, msg));
    unsafe extern "system" fn cb(_: *const core::ffi::c_void, _: *const MIB_IPINTERFACE_ROW, _: MIB_NOTIFICATION_TYPE) {
        if let Some((t, m)) = UI.get() {
            t.post(*m);
        }
    }
    let mut h = HANDLE::default();
    unsafe {
        let _ = NotifyIpInterfaceChange(AF_UNSPEC, Some(cb), None, 0, &mut h);
    }
}

pub fn clock() -> (Clock, u32) {
    let t = unsafe { GetLocalTime() };
    let c = Clock {
        hour: t.wHour as u8,
        minute: t.wMinute as u8,
        weekday: t.wDayOfWeek as u8,
        day: t.wDay as u8,
        month: t.wMonth as u8,
        year: t.wYear,
    };
    // Bir sonraki dakikaya kadar uyunacak sure.
    (c, 60_000 - (t.wSecond as u32 * 1000 + t.wMilliseconds as u32).min(59_999) + 30)
}

#[implement(IAudioEndpointVolumeCallback, IMMNotificationClient)]
struct Watch {
    ui: Target,
    msg: Msgs,
    /// Mikrofonu mu dinliyor, hoparloru mu?
    mic: bool,
}

#[derive(Clone, Copy)]
pub struct Msgs {
    pub volume: u32,
    /// Varsayilan cikis degisti
    pub device: u32,
    pub mic: u32,
    /// Varsayilan mikrofon degisti
    pub mic_device: u32,
    /// Bir ses aygiti takildi ya da cikti
    pub gear: u32,
}

impl IAudioEndpointVolumeCallback_Impl for Watch_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        self.ui.post(if self.mic { self.msg.mic } else { self.msg.volume });
        Ok(())
    }
}

impl IMMNotificationClient_Impl for Watch_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.ui.post(self.msg.gear);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        // Kulaklik takildi/cikti: yeni aygita baglan.
        if flow == eRender && role == eMultimedia {
            self.ui.post(self.msg.device);
        }
        if flow == eCapture && (role == eMultimedia || role == eCommunications) {
            self.ui.post(self.msg.mic_device);
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

pub struct Audio {
    list: IMMDeviceEnumerator,
    cb: IAudioEndpointVolumeCallback,
    vol: Option<IAudioEndpointVolume>,
    mic_cb: IAudioEndpointVolumeCallback,
    mics: Vec<IAudioEndpointVolume>,
    /// Gorusme programlarinin kullandigi varsayilan mikrofon
    mic: Option<IAudioEndpointVolume>,
    /// Bizim susturdugumuz mikrofonlar; acarken yalnizca bunlar acilir.
    ours: Vec<IAudioEndpointVolume>,
}

impl Audio {
    pub fn new(ui: Target, msg: Msgs) -> Option<Self> {
        unsafe {
            let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let cb: IAudioEndpointVolumeCallback = Watch { ui, msg, mic: false }.into();
            let mic_cb: IAudioEndpointVolumeCallback = Watch { ui, msg, mic: true }.into();
            let dev: IMMNotificationClient = Watch { ui, msg, mic: false }.into();
            let _ = list.RegisterEndpointNotificationCallback(&dev);
            // Bildirimler program boyunca surer.
            std::mem::forget(dev);
            let mut a = Self { list, cb, vol: None, mic_cb, mics: Vec::new(), mic: None, ours: Vec::new() };
            a.rebind();
            a.rebind_mic();
            Some(a)
        }
    }
    pub fn rebind(&mut self) {
        unsafe {
            if let Some(v) = self.vol.take() {
                let _ = v.UnregisterControlChangeNotify(&self.cb);
            }
            self.vol = self
                .list
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None))
                .ok();
            if let Some(v) = &self.vol {
                let _ = v.RegisterControlChangeNotify(&self.cb);
            }
        }
    }
    /// Takili mikrofonlari bulur ve baska yerden acilip kapanmalarini dinler.
    pub fn rebind_mic(&mut self) {
        unsafe {
            for m in self.mics.drain(..) {
                let _ = m.UnregisterControlChangeNotify(&self.mic_cb);
            }
            self.mic = self
                .list
                .GetDefaultAudioEndpoint(eCapture, eCommunications)
                .and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None))
                .ok();
            let Ok(all) = self.list.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) else { return };
            for i in 0..all.GetCount().unwrap_or(0) {
                if let Ok(m) = all.Item(i).and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)) {
                    let _ = m.RegisterControlChangeNotify(&self.mic_cb);
                    self.mics.push(m);
                }
            }
        }
    }
    pub fn mic_level(&self) -> Option<f32> {
        unsafe { self.mic.as_ref()?.GetMasterVolumeLevelScalar().ok() }
    }
    /// Susturulmus mikrofonu acmaz: kisarken yanlislikla duyulmasin.
    pub fn set_mic_level(&self, x: f32) {
        if let Some(m) = &self.mic {
            unsafe {
                let _ = m.SetMasterVolumeLevelScalar(x.clamp(0.0, 1.0), std::ptr::null());
            }
        }
    }
    /// Takili mikrofonlarin hepsi susturulmus mu?
    pub fn mic_off(&self) -> bool {
        !self.mics.is_empty() && self.mics.iter().all(|m| unsafe { m.GetMute() }.is_ok_and(|b| b.as_bool()))
    }
    /// Butun mikrofonlari birden susturur ya da acar. Olmadiysa false (mikrofon yok gibi).
    pub fn set_mic(&mut self, off: bool) -> bool {
        let set = |m: &IAudioEndpointVolume, b: bool| unsafe { m.SetMute(b, std::ptr::null()).is_ok() };
        if off {
            for m in &self.mics {
                if unsafe { m.GetMute() }.is_ok_and(|b| !b.as_bool()) && set(m, true) {
                    self.ours.push(m.clone());
                }
            }
        } else {
            for m in std::mem::take(&mut self.ours) {
                set(&m, false);
            }
            // Baska yerden susturulmus olabilir: hala hepsi kapaliysa hepsini ac.
            if self.mic_off() {
                self.mics.iter().for_each(|m| { let _ = set(m, false); });
            }
        }
        self.mic_off() == off
    }
    pub fn get(&self) -> Option<Volume> {
        unsafe {
            let v = self.vol.as_ref()?;
            Some(Volume { level: v.GetMasterVolumeLevelScalar().ok()?, muted: v.GetMute().ok()?.as_bool() })
        }
    }
    pub fn set(&self, level: f32) {
        unsafe {
            if let Some(v) = &self.vol {
                let _ = v.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0), std::ptr::null());
                if level > 0.0 && v.GetMute().is_ok_and(|m| m.as_bool()) {
                    let _ = v.SetMute(false, std::ptr::null());
                }
            }
        }
    }
    pub fn toggle_mute(&self) {
        unsafe {
            if let Some(v) = &self.vol {
                let m = v.GetMute().is_ok_and(|m| m.as_bool());
                let _ = v.SetMute(!m, std::ptr::null());
            }
        }
    }
}

const THEME: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

/// Oturumu acan kisinin adi; bilgisayardan disari cikmaz, yalnizca menude yazar.
pub fn user() -> String {
    use windows::core::PWSTR;
    use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
    let mut b = [0u16; 256];
    let mut n = b.len() as u32;
    let ok = unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(b.as_mut_ptr())), &mut n) } != 0;
    let name = if ok { super::util::from_buf(&b) } else { String::new() };
    if name.trim().is_empty() { std::env::var("USERNAME").unwrap_or_default() } else { name }
}

pub fn dark() -> bool {
    let mut v = 1u32;
    let mut n = 4u32;
    unsafe {
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            THEME,
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as *mut _),
            Some(&mut n),
        );
        r.0 == 0 && v == 0
    }
}

pub fn set_dark(on: bool) {
    let v = !on as u32;
    unsafe {
        for name in [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")] {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, THEME, name, REG_DWORD.0, Some(&v as *const _ as *const _), 4);
        }
    }
    // Yanit vermeyen bir program yuzunden beklememek icin ayri is parcaciginda duyur.
    std::thread::spawn(|| unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("ImmersiveColorSet").0 as isize),
            SMTO_ABORTIFHUNG,
            200,
            None,
        );
    });
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Bugu"), RRF_RT_REG_SZ, None, None, None).0 == 0 }
}

/// Windows acilirken baslatilan exe
pub fn autostart_path() -> Option<String> {
    let (mut buf, mut n) = ([0u16; 1024], 2048u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Bugu"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut n)) };
    (r.0 == 0).then(|| super::util::from_buf(&buf).trim_matches('"').to_string())
}

pub fn set_autostart(on: bool) {
    if !on {
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Bugu")) };
    } else if let Ok(exe) = std::env::current_exe() {
        set_autostart_to(&exe);
    }
}

pub fn set_autostart_to(exe: &std::path::Path) {
    let v: Vec<u16> = format!("\"{}\"\0", exe.display()).encode_utf16().collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Bugu"), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32) };
}
