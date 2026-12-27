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
    msg: u32,
}

impl IAudioEndpointVolumeCallback_Impl for Watch_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        self.ui.post(self.msg);
        Ok(())
    }
}

impl IMMNotificationClient_Impl for Watch_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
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
            self.ui.post(self.msg + 1);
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
}

impl Audio {
    /// `msg`: ses degisti, `msg + 1`: varsayilan aygit degisti.
    pub fn new(ui: Target, msg: u32) -> Option<Self> {
        unsafe {
            let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let cb: IAudioEndpointVolumeCallback = Watch { ui, msg }.into();
            let dev: IMMNotificationClient = Watch { ui, msg }.into();
            let _ = list.RegisterEndpointNotificationCallback(&dev);
            // Bildirimler program boyunca surer.
            std::mem::forget(dev);
            let mut a = Self { list, cb, vol: None };
            a.rebind();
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

pub fn set_autostart(on: bool) {
    unsafe {
        if !on {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Bugu"));
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let v: Vec<u16> = format!("\"{}\"\0", exe.display()).encode_utf16().collect();
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN,
            w!("Bugu"),
            REG_SZ.0,
            Some(v.as_ptr() as *const _),
            (v.len() * 2) as u32,
        );
    }
}
