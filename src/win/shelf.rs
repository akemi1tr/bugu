//! Dosya rafinin Windows tarafi: adaya birakilan dosyalari alir, raftan disari surukletir.
//! Dosyalar kopyalanmaz ve yerinden oynatilmaz; yalnizca yollari tutulur.

use super::util::Target;
use super::window::{push, Event};
use crate::ui::Drops;
use std::cell::{Cell, OnceCell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use windows::core::{implement, Ref, Result, BOOL, HRESULT, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;

thread_local! {
    static DROPPED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// O an ustumuzde suruklenen dosya sayisi
    static COUNT: Cell<usize> = const { Cell::new(0) };
    /// Dock'un ustunde suruklenen dosyalarin adlari
    static CARRY: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Farenin su anki yerine birakilabilir mi? Ana dongu her harekette yeniden soyler.
    static WANT: Cell<bool> = const { Cell::new(true) };
    static LAST: Cell<(i32, i32)> = const { Cell::new((i32::MIN, 0)) };
    /// Suruklenen dosyanin soluk resmi bizim ustumuzde de gorunsun. Hepsi ana is parcaciginda.
    static GHOST: OnceCell<Option<IDropTargetHelper>> = const { OnceCell::new() };
}
/// Raftan disari surukleme suruyor; kendi dosyamizi geri almayalim.
static OUT: AtomicBool = AtomicBool::new(false);

pub fn file() -> PathBuf {
    super::util::data_dir().join("raf.txt")
}

/// Son birakilan dosyalar.
pub fn dropped() -> Vec<String> {
    DROPPED.take()
}

/// Dock'un ustunde suruklenen dosyalar.
pub fn carried() -> Vec<String> {
    CARRY.with_borrow(|c| c.clone())
}

/// Birakilabilir mi, farenin isareti buna gore degisir.
pub fn want(on: bool) {
    WANT.set(on);
}

/// Dosya silinmis mi? Takili olmayan disk ya da ag klasoru "silinmis" sayilmaz.
/// Agdaki dosyaya hic bakilmaz: ulasilamayan bir sunucu saniyelerce bekletir.
pub fn gone(path: &str) -> bool {
    if remote(path) {
        return false;
    }
    let p = Path::new(path);
    !p.exists() && p.parent().is_some_and(|d| d.exists())
}

fn remote(path: &str) -> bool {
    const DRIVE_REMOTE: u32 = 4;
    path.starts_with("\\\\") || path.get(..3).is_some_and(|r| unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(&HSTRING::from(r)) } == DRIVE_REMOTE)
}

fn hdrop() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0 as u32,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

/// Suruklenen dosyalar. `names` false ise yalnizca sayilir.
fn read(d: &IDataObject, names: bool) -> (usize, Vec<String>) {
    unsafe {
        let Ok(mut m) = d.GetData(&hdrop()) else { return (0, Vec::new()) };
        let h = HDROP(m.u.hGlobal.0 as _);
        let n = DragQueryFileW(h, u32::MAX, None);
        let mut v = Vec::new();
        for i in 0..if names { n } else { 0 } {
            let mut b = vec![0u16; DragQueryFileW(h, i, None) as usize + 1];
            let len = DragQueryFileW(h, i, Some(&mut b)) as usize;
            v.push(String::from_utf16_lossy(&b[..len]));
        }
        ReleaseStgMedium(&mut m);
        (n as usize, v)
    }
}

/// Windows'un surukleme olaylarini siraya koyar; is ana dongude yapilir.
#[implement(IDropTarget, Agile = false)]
struct Gate(Target, Drops);

fn ghost(f: impl FnOnce(&IDropTargetHelper) -> Result<()>) {
    GHOST.with(|g| {
        let g = g.get_or_init(|| unsafe { CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER).ok() });
        if let Some(g) = g {
            let _ = f(g);
        }
    });
}

impl Gate_Impl {
    fn say(&self, msg: u32, n: usize) {
        push(Event { hwnd: self.0.hwnd(), msg, w: n, l: 0 });
    }
    /// Dock'un ustunde farenin yeri de onemlidir.
    fn walk(&self, msg: u32, p: &POINTL) {
        let to = (p.x, p.y);
        if LAST.replace(to) != to || msg == super::M_LAND {
            let l = (p.x as u16 as isize) | (p.y as u16 as isize) << 16;
            push(Event { hwnd: self.0.hwnd(), msg, w: 1, l });
        }
    }
    /// Asil dosyaya dokunulmasin diye asla "tasi" denmez.
    fn effect(&self, allowed: DROPEFFECT) -> DROPEFFECT {
        let ok = |e: DROPEFFECT| COUNT.get() > 0 && WANT.get() && allowed.0 & e.0 != 0;
        if ok(DROPEFFECT_LINK) {
            DROPEFFECT_LINK
        } else if ok(DROPEFFECT_COPY) {
            DROPEFFECT_COPY
        } else {
            DROPEFFECT_NONE
        }
    }
}

fn at(p: &POINTL) -> POINT {
    POINT { x: p.x, y: p.y }
}

impl IDropTarget_Impl for Gate_Impl {
    fn DragEnter(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, p: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        let apps = self.1 == Drops::Apps;
        let (n, names) = d.as_ref().filter(|_| !OUT.load(SeqCst)).map_or((0, Vec::new()), |d| read(d, apps));
        COUNT.set(n);
        WANT.set(!apps);
        if apps && n > 0 {
            CARRY.set(names);
            LAST.set((i32::MIN, 0));
            self.walk(super::M_CARRY, p);
        }
        unsafe {
            *fx = self.effect(*fx);
            if let Some(d) = d.as_ref() {
                ghost(|g| g.DragEnter(self.0.hwnd(), d, &at(p), *fx));
            }
            if !apps && *fx != DROPEFFECT_NONE {
                self.say(super::M_DRAG, n);
            }
        }
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, p: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        if self.1 == Drops::Apps && COUNT.get() > 0 {
            self.walk(super::M_CARRY, p);
        }
        unsafe {
            *fx = self.effect(*fx);
            ghost(|g| g.DragOver(&at(p), *fx));
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        ghost(|g| unsafe { g.DragLeave() });
        self.say(if self.1 == Drops::Apps { super::M_CARRY } else { super::M_DRAG }, 0);
        Ok(())
    }
    fn Drop(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, p: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            *fx = self.effect(*fx);
            if let Some(d) = d.as_ref() {
                ghost(|g| g.Drop(d, &at(p), *fx));
                if *fx != DROPEFFECT_NONE {
                    DROPPED.with_borrow_mut(|v| v.extend(read(d, true).1));
                }
            }
        }
        if self.1 == Drops::Apps {
            self.walk(super::M_LAND, p);
        } else {
            self.say(super::M_DROP, 0);
        }
        Ok(())
    }
}

#[implement(IDropSource)]
struct Hand;

impl IDropSource_Impl for Hand_Impl {
    fn QueryContinueDrag(&self, esc: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if esc.as_bool() {
            DRAGDROP_S_CANCEL
        } else if keys.0 & MK_LBUTTON.0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }
    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Pencere artik dosya kabul eder.
pub fn accept(hwnd: HWND, d: Drops) {
    unsafe {
        let g: IDropTarget = Gate(Target::new(hwnd), d).into();
        let _ = RegisterDragDrop(hwnd, &g);
    }
}

pub fn refuse(hwnd: HWND) {
    unsafe {
        let _ = RevokeDragDrop(hwnd);
    }
}

/// Dosya yollarini CF_HDROP bicimine koyar.
fn list(paths: &[String]) -> Result<HGLOBAL> {
    let mut w: Vec<u16> = Vec::new();
    for p in paths {
        w.extend(p.encode_utf16());
        w.push(0);
    }
    w.push(0);
    let head = size_of::<DROPFILES>();
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, head + w.len() * 2)?;
        let p = GlobalLock(g) as *mut u8;
        if p.is_null() {
            return Err(windows::core::Error::from_thread());
        }
        let d = DROPFILES { pFiles: head as u32, fWide: true.into(), ..Default::default() };
        std::ptr::write_unaligned(p as *mut DROPFILES, d);
        std::ptr::copy_nonoverlapping(w.as_ptr() as *const u8, p.add(head), w.len() * 2);
        let _ = GlobalUnlock(g);
        Ok(g)
    }
}

/// Yalnizca dosya yollarini tasiyan sade paket.
#[implement(IDataObject)]
struct Parcel(Vec<String>);

fn wanted(f: *const FORMATETC) -> bool {
    unsafe { (*f).cfFormat == CF_HDROP.0 && (*f).tymed & TYMED_HGLOBAL.0 as u32 != 0 }
}

impl IDataObject_Impl for Parcel_Impl {
    fn GetData(&self, f: *const FORMATETC) -> Result<STGMEDIUM> {
        if !wanted(f) {
            return Err(DV_E_FORMATETC.into());
        }
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: list(&self.0)? },
            pUnkForRelease: std::mem::ManuallyDrop::new(None),
        })
    }
    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn QueryGetData(&self, f: *const FORMATETC) -> HRESULT {
        if wanted(f) { S_OK } else { DV_E_FORMATETC }
    }
    fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, out: *mut FORMATETC) -> HRESULT {
        unsafe { (*out).ptd = std::ptr::null_mut() };
        E_NOTIMPL
    }
    fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn EnumFormatEtc(&self, way: u32) -> Result<IEnumFORMATETC> {
        if way != DATADIR_GET.0 as u32 {
            return Err(E_NOTIMPL.into());
        }
        unsafe { SHCreateStdEnumFmtEtc(&[hdrop()]) }
    }
    fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Ref<IAdviseSink>) -> Result<u32> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn DUnadvise(&self, _: u32) -> Result<()> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
}

/// Windows'un kendi paketi: dosyanin resmi ve kabuk bilgileri de icinde olur.
fn shell_package(paths: &[String]) -> Result<IDataObject> {
    unsafe {
        let mut ids: Vec<*const ITEMIDLIST> = Vec::new();
        for p in paths {
            let mut id = std::ptr::null_mut();
            if SHParseDisplayName(&HSTRING::from(p.as_str()), None::<&IBindCtx>, &mut id, 0, None).is_ok() {
                ids.push(id);
            }
        }
        let d = SHCreateShellItemArrayFromIDLists(&ids).and_then(|a| a.BindToHandler(None::<&IBindCtx>, &BHID_DataObject));
        ids.iter().for_each(|i| ILFree(Some(*i)));
        d
    }
}

/// Dosyalar ayri klasorlerdeyken Windows'un paketi eksik kalabilir; programlar yanlis dosya
/// almasin diye icindekiler istenenle karsilastirilir, tutmazsa sade paket verilir.
fn package(paths: &[String]) -> IDataObject {
    let low = |v: &[String]| v.iter().map(|p| p.to_lowercase()).collect::<std::collections::BTreeSet<_>>();
    match shell_package(paths) {
        Ok(d) if low(&read(&d, true).1) == low(paths) => d,
        _ => Parcel(paths.to_vec()).into(),
    }
}

/// Dosyalari farenin ucuna takar, birakilana kadar bekler. Bir yere birakildiysa true.
/// Normalde kopyalanir; Shift basiliyken baslatilirsa tasinabilir.
pub fn drag_out(owner: HWND, paths: &[String]) -> bool {
    OUT.store(true, SeqCst);
    let d = package(paths);
    let r = unsafe {
        let mut fx = DROPEFFECT_COPY.0 | DROPEFFECT_LINK.0;
        if GetKeyState(VK_SHIFT.0 as i32) < 0 {
            fx |= DROPEFFECT_MOVE.0;
        }
        let hand: IDropSource = Hand.into();
        // Ilki dosyanin resmini de farenin ucuna takar; kabuk desteklemiyorsa sade surukleme.
        SHDoDragDrop(Some(owner), &d, &hand, DROPEFFECT(fx)).or_else(|_| {
            let mut out = DROPEFFECT_NONE;
            DoDragDrop(&d, &hand, DROPEFFECT(fx), &mut out).ok().map(|_| out)
        })
    };
    OUT.store(false, SeqCst);
    r.is_ok_and(|e| e.0 & 7 != 0)
}
