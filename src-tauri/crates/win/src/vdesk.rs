//! Virtual desktops (workspaces).
//!
//! Two backends:
//! - **Native** (Windows 11 24H2 and later, build 26100+): Explorer's own
//!   virtual desktop service (`IVirtualDesktopManagerInternal`, reached
//!   through the documented `IServiceProvider` of the immersive shell). It
//!   switches instantly, creates, removes and renames desktops, sets a
//!   wallpaper per desktop, moves windows of any app between desktops and
//!   pins windows to all desktops. These interfaces are undocumented and
//!   Microsoft changes their IDs between Windows releases; a different ID
//!   simply fails to resolve, so an unknown Windows build falls back
//!   cleanly instead of calling into the wrong layout.
//! - **Fallback**: reads the list from Explorer's state in HKCU (read-only)
//!   and switches by sending Windows' own Ctrl+Win+Left/Right shortcut.
//!
//! All COM objects live on one worker thread; a failed call drops them and
//! the next request reconnects (Explorer restarts are survived). Nothing in
//! Explorer is patched or injected.

use crate::reg::{self, HKCU};
use serde::Serialize;
use std::ffi::c_void;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{interface, IUnknown, IUnknown_Vtbl, Interface, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IServiceProvider, CLSCTX_ALL, CLSCTX_LOCAL_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::Common::IObjectArray;
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

const CLSID_IMMERSIVE_SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
const SID_VDM_INTERNAL: GUID = GUID::from_u128(0xC5E0CDCA_7B6E_41B2_9FC4_D93975CC467B);
const SID_PINNED_APPS: GUID = GUID::from_u128(0xB5A399E7_1C87_46B8_88E9_FC5747B171BD);

#[allow(non_snake_case, clippy::upper_case_acronyms)]
mod abi {
    use super::*;

    #[interface("3F07F4BE-B107-441A-AF0F-39D82529072C")]
    pub unsafe trait IVirtualDesktop: IUnknown {
        pub fn IsViewVisible(&self, view: *mut c_void, out: *mut i32) -> HRESULT;
        pub fn GetId(&self, out: *mut GUID) -> HRESULT;
        pub fn GetName(&self, out: *mut HSTRING) -> HRESULT;
        pub fn GetWallpaperPath(&self, out: *mut HSTRING) -> HRESULT;
        pub fn IsRemote(&self, out: *mut i32) -> HRESULT;
    }

    #[interface("53F5CA0B-158F-4124-900C-057158060B27")]
    pub unsafe trait IVirtualDesktopManagerInternal: IUnknown {
        pub fn GetCount(&self, out: *mut i32) -> HRESULT;
        pub fn MoveViewToDesktop(&self, view: *mut c_void, desktop: *mut c_void) -> HRESULT;
        pub fn CanViewMoveDesktops(&self, view: *mut c_void, out: *mut i32) -> HRESULT;
        pub fn GetCurrentDesktop(&self, out: *mut Option<IVirtualDesktop>) -> HRESULT;
        pub fn GetDesktops(&self, out: *mut Option<IObjectArray>) -> HRESULT;
        pub fn GetAdjacentDesktop(
            &self,
            from: *mut c_void,
            direction: i32,
            out: *mut Option<IVirtualDesktop>,
        ) -> HRESULT;
        pub fn SwitchDesktop(&self, desktop: *mut c_void) -> HRESULT;
        pub fn SwitchDesktopAndMoveForegroundView(&self, desktop: *mut c_void) -> HRESULT;
        pub fn CreateDesktop(&self, out: *mut Option<IVirtualDesktop>) -> HRESULT;
        pub fn MoveDesktop(&self, desktop: *mut c_void, index: i32) -> HRESULT;
        pub fn RemoveDesktop(&self, desktop: *mut c_void, fallback: *mut c_void) -> HRESULT;
        pub fn FindDesktop(&self, id: *const GUID, out: *mut Option<IVirtualDesktop>) -> HRESULT;
        pub fn GetDesktopSwitchIncludeExcludeViews(
            &self,
            desktop: *mut c_void,
            a: *mut *mut c_void,
            b: *mut *mut c_void,
        ) -> HRESULT;
        pub fn SetDesktopName(&self, desktop: *mut c_void, name: *mut c_void) -> HRESULT;
        pub fn SetDesktopWallpaper(&self, desktop: *mut c_void, path: *mut c_void) -> HRESULT;
        pub fn UpdateWallpaperPathForAllDesktops(&self, path: *mut c_void) -> HRESULT;
        pub fn CopyDesktopState(&self, a: *mut c_void, b: *mut c_void) -> HRESULT;
        pub fn CreateRemoteDesktop(&self, path: *mut c_void, out: *mut *mut c_void) -> HRESULT;
        pub fn SwitchRemoteDesktop(&self, desktop: *mut c_void, kind: *mut c_void) -> HRESULT;
        pub fn SwitchDesktopWithAnimation(&self, desktop: *mut c_void) -> HRESULT;
        pub fn GetLastActiveDesktop(&self, out: *mut Option<IVirtualDesktop>) -> HRESULT;
        pub fn WaitForAnimationToComplete(&self) -> HRESULT;
    }

    #[interface("1841C6D7-4F9D-42C0-AF41-8747538F10E5")]
    pub unsafe trait IApplicationViewCollection: IUnknown {
        pub fn GetViews(&self, out: *mut *mut c_void) -> HRESULT;
        pub fn GetViewsByZOrder(&self, out: *mut *mut c_void) -> HRESULT;
        pub fn GetViewsByAppUserModelId(&self, id: PCWSTR, out: *mut *mut c_void) -> HRESULT;
        pub fn GetViewForHwnd(&self, hwnd: HWND, out: *mut Option<IUnknown>) -> HRESULT;
    }

    #[interface("4CE81583-1E4C-4632-A621-07A53543148F")]
    pub unsafe trait IVirtualDesktopPinnedApps: IUnknown {
        pub fn IsAppIdPinned(&self, id: PCWSTR, out: *mut i32) -> HRESULT;
        pub fn PinAppID(&self, id: PCWSTR) -> HRESULT;
        pub fn UnpinAppID(&self, id: PCWSTR) -> HRESULT;
        pub fn IsViewPinned(&self, view: *mut c_void, out: *mut i32) -> HRESULT;
        pub fn PinView(&self, view: *mut c_void) -> HRESULT;
        pub fn UnpinView(&self, view: *mut c_void) -> HRESULT;
    }
}
use abi::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Desktops {
    pub count: usize,
    /// 0-based index of the desktop in front.
    pub current: usize,
    /// User-given names ("" when unnamed), in order.
    pub names: Vec<String>,
    /// Desktop GUIDs, in order (empty with a single fallback desktop).
    pub ids: Vec<String>,
    /// Per-desktop wallpaper paths Windows keeps ("" when shared).
    pub wallpapers: Vec<String>,
    /// True when the native service answered; false on the fallback.
    pub native: bool,
}

// ------------------------------------------------------------- fallback

fn guid_string(b: &[u8]) -> String {
    let d1 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let d2 = u16::from_le_bytes([b[4], b[5]]);
    let d3 = u16::from_le_bytes([b[6], b[7]]);
    format!(
        "{{{d1:08X}-{d2:04X}-{d3:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

fn guid_text(g: &GUID) -> String {
    format!("{{{g:?}}}").to_uppercase()
}

fn session_id() -> u32 {
    let mut id = 0u32;
    unsafe {
        let _ = windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(
            windows::Win32::System::Threading::GetCurrentProcessId(),
            &mut id,
        );
    }
    id
}

/// The registry view: the desktops and which one is in front. With a single
/// desktop Windows keeps no list, which reads as one desktop.
pub fn read_registry() -> Desktops {
    let ids = reg::get_binary(HKCU, KEY, "VirtualDesktopIDs").unwrap_or_default();
    let list: Vec<&[u8]> = ids.chunks_exact(16).collect();
    if list.len() < 2 {
        return Desktops {
            count: 1,
            current: 0,
            names: vec![String::new()],
            ids: vec![],
            wallpapers: vec![String::new()],
            native: false,
        };
    }
    let cur = reg::get_binary(HKCU, KEY, "CurrentVirtualDesktop").or_else(|| {
        let k = format!(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\{}\VirtualDesktops",
            session_id()
        );
        reg::get_binary(HKCU, &k, "CurrentVirtualDesktop")
    });
    let current = cur
        .filter(|c| c.len() >= 16)
        .and_then(|c| list.iter().position(|g| **g == c[..16]))
        .unwrap_or(0);
    let mut names = Vec::new();
    let mut walls = Vec::new();
    for g in &list {
        let k = format!(r"{KEY}\Desktops\{}", guid_string(g));
        names.push(reg::get_string(HKCU, &k, "Name").unwrap_or_default());
        walls.push(reg::get_string(HKCU, &k, "Wallpaper").unwrap_or_default());
    }
    Desktops {
        count: list.len(),
        current,
        names,
        ids: list.iter().map(|g| guid_string(g)).collect(),
        wallpapers: walls,
        native: false,
    }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                } | if vk == VK_LEFT || vk == VK_RIGHT {
                    KEYEVENTF_EXTENDEDKEY
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                // Glasswork's own hook must let this through to Windows.
                dwExtraInfo: crate::keyhook::OURS,
                ..Default::default()
            },
        },
    }
}

/// Moves `delta` desktops left (negative) or right, one shortcut per step.
pub fn switch_by(delta: i32) {
    let arrow = if delta < 0 { VK_LEFT } else { VK_RIGHT };
    for _ in 0..delta.unsigned_abs().min(20) {
        let seq = [
            key(VK_LCONTROL, false),
            key(VK_LWIN, false),
            key(arrow, false),
            key(arrow, true),
            key(VK_LWIN, true),
            key(VK_LCONTROL, true),
        ];
        unsafe {
            SendInput(&seq, size_of::<INPUT>() as i32);
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}

// --------------------------------------------------------------- native

struct Api {
    mgr: IVirtualDesktopManagerInternal,
    views: IApplicationViewCollection,
    pins: Option<IVirtualDesktopPinnedApps>,
    public: IVirtualDesktopManager,
}

impl Api {
    fn connect() -> windows::core::Result<Self> {
        unsafe {
            let sp: IServiceProvider =
                CoCreateInstance(&CLSID_IMMERSIVE_SHELL, None, CLSCTX_LOCAL_SERVER)?;
            let mgr: IVirtualDesktopManagerInternal = sp.QueryService(&SID_VDM_INTERNAL)?;
            let views: IApplicationViewCollection =
                sp.QueryService(&IApplicationViewCollection::IID)?;
            let pins = sp.QueryService(&SID_PINNED_APPS).ok();
            let public: IVirtualDesktopManager =
                CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL)?;
            Ok(Api {
                mgr,
                views,
                pins,
                public,
            })
        }
    }

    fn desktops(&self) -> windows::core::Result<Vec<IVirtualDesktop>> {
        unsafe {
            let mut arr = None;
            self.mgr.GetDesktops(&mut arr).ok()?;
            let arr = arr.ok_or_else(windows::core::Error::empty)?;
            let n = arr.GetCount()?;
            (0..n).map(|i| arr.GetAt::<IVirtualDesktop>(i)).collect()
        }
    }

    fn id(d: &IVirtualDesktop) -> windows::core::Result<GUID> {
        let mut g = GUID::zeroed();
        unsafe { d.GetId(&mut g).ok()? };
        Ok(g)
    }

    fn at(&self, i: usize) -> windows::core::Result<IVirtualDesktop> {
        self.desktops()?
            .into_iter()
            .nth(i)
            .ok_or_else(|| windows::core::Error::new(HRESULT(0x80070057u32 as i32), "no such desktop"))
    }

    fn state(&self) -> windows::core::Result<Desktops> {
        let list = self.desktops()?;
        let cur = unsafe {
            let mut c = None;
            self.mgr.GetCurrentDesktop(&mut c).ok()?;
            c.map(|c| Self::id(&c)).transpose()?
        };
        let mut d = Desktops {
            count: list.len(),
            native: true,
            ..Default::default()
        };
        for (i, x) in list.iter().enumerate() {
            let id = Self::id(x)?;
            if Some(id) == cur {
                d.current = i;
            }
            let mut name = HSTRING::new();
            let mut wall = HSTRING::new();
            unsafe {
                let _ = x.GetName(&mut name);
                let _ = x.GetWallpaperPath(&mut wall);
            }
            d.ids.push(guid_text(&id));
            d.names.push(name.to_string());
            d.wallpapers.push(wall.to_string());
        }
        Ok(d)
    }

    fn view(&self, h: isize) -> windows::core::Result<IUnknown> {
        let mut v = None;
        unsafe {
            self.views
                .GetViewForHwnd(HWND(h as *mut c_void), &mut v)
                .ok()?
        };
        v.ok_or_else(windows::core::Error::empty)
    }
}

fn hs_raw(h: &HSTRING) -> *mut c_void {
    // An HSTRING is a single handle; the callee does not take ownership.
    unsafe { std::mem::transmute_copy(h) }
}

type Job = Box<dyn FnOnce(&mut Worker) + Send>;
type Watcher = Box<dyn Fn(Desktops) + Send>;

struct Worker {
    api: Option<Api>,
    failed_at: Option<Instant>,
    watcher: Option<Watcher>,
    last: Option<Desktops>,
}

impl Worker {
    fn api(&mut self) -> Option<&Api> {
        if self.api.is_none() {
            if self.failed_at.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
                return None;
            }
            match Api::connect() {
                Ok(a) => {
                    self.api = Some(a);
                    self.failed_at = None;
                }
                Err(_) => {
                    self.failed_at = Some(Instant::now());
                    return None;
                }
            }
        }
        self.api.as_ref()
    }

    /// Runs `f` against the native service; a failure drops the
    /// connection so the next call reconnects.
    fn with<R>(&mut self, f: impl FnOnce(&Api) -> windows::core::Result<R>) -> Option<R> {
        let r = f(self.api()?);
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                // Bad arguments are the caller's mistake, not a dead link.
                if e.code() != HRESULT(0x80070057u32 as i32) {
                    self.api = None;
                }
                None
            }
        }
    }

    fn read(&mut self) -> Desktops {
        self.with(|a| a.state()).unwrap_or_else(read_registry)
    }
}

static TX: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();

fn sender() -> mpsc::Sender<Job> {
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("vdesk".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                }
                let mut w = Worker {
                    api: None,
                    failed_at: None,
                    watcher: None,
                    last: None,
                };
                loop {
                    let wait = if w.watcher.is_some() {
                        Duration::from_millis(120)
                    } else {
                        Duration::from_secs(3600)
                    };
                    match rx.recv_timeout(wait) {
                        Ok(job) => job(&mut w),
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                    if w.watcher.is_some() {
                        let now = w.read();
                        if w.last.as_ref() != Some(&now) {
                            w.last = Some(now.clone());
                            if let Some(cb) = &w.watcher {
                                cb(now);
                            }
                        }
                    }
                }
            })
            .ok();
        Mutex::new(tx)
    })
    .lock()
    .map(|t| t.clone())
    .unwrap_or_else(|p| p.into_inner().clone())
}

/// Runs `f` on the worker and waits for its answer (at most 3 s).
fn run<R: Send + 'static>(f: impl FnOnce(&mut Worker) -> R + Send + 'static) -> Option<R> {
    let (tx, rx) = mpsc::sync_channel(1);
    sender()
        .send(Box::new(move |w| {
            let _ = tx.send(f(w));
        }))
        .ok()?;
    rx.recv_timeout(Duration::from_secs(3)).ok()
}

fn native<R: Send + 'static>(
    f: impl FnOnce(&Api) -> windows::core::Result<R> + Send + 'static,
) -> Option<R> {
    run(move |w| w.with(f)).flatten()
}

// ------------------------------------------------------------ public API

/// The desktops, from the native service when available.
pub fn read() -> Desktops {
    run(|w| w.read()).unwrap_or_else(read_registry)
}

/// True when the native service is reachable on this Windows build.
pub fn native_available() -> bool {
    native(|_| Ok(())).is_some()
}

/// Brings desktop `index` to the front. Without the native service this
/// presses Ctrl+Win+arrow as many times as needed.
pub fn switch_to(index: usize, animate: bool) -> Result<(), String> {
    let done = native(move |a| {
        let d = a.at(index)?;
        unsafe {
            if animate {
                a.mgr.SwitchDesktopWithAnimation(d.as_raw()).ok()
            } else {
                a.mgr.SwitchDesktop(d.as_raw()).ok()
            }
        }
    });
    if done.is_some() {
        return Ok(());
    }
    let d = read_registry();
    if index >= d.count {
        return Err("There is no such desktop".into());
    }
    switch_by(index as i32 - d.current as i32);
    Ok(())
}

/// Adds a desktop at the end; returns its index.
pub fn create() -> Result<usize, String> {
    native(|a| unsafe {
        let mut d = None;
        a.mgr.CreateDesktop(&mut d).ok()?;
        let mut n = 0;
        a.mgr.GetCount(&mut n).ok()?;
        Ok((n - 1).max(0) as usize)
    })
    .ok_or_else(|| "Creating desktops needs Windows 11 24H2 or later".into())
}

/// Creates desktops until there are at least `n` (capped at 20).
pub fn ensure_count(n: usize) -> Result<usize, String> {
    let mut have = read().count;
    while have < n.min(20) {
        create()?;
        have += 1;
    }
    Ok(have)
}

/// Removes desktop `index`; its windows move to the neighbouring desktop.
pub fn remove(index: usize) -> Result<(), String> {
    native(move |a| {
        let list = a.desktops()?;
        if list.len() < 2 || index >= list.len() {
            return Err(windows::core::Error::new(
                HRESULT(0x80070057u32 as i32),
                "cannot remove the last desktop",
            ));
        }
        let fallback = if index == 0 { &list[1] } else { &list[index - 1] };
        unsafe {
            a.mgr
                .RemoveDesktop(list[index].as_raw(), fallback.as_raw())
                .ok()
        }
    })
    .ok_or_else(|| "Could not remove the desktop".into())
}

pub fn rename(index: usize, name: String) -> Result<(), String> {
    native(move |a| {
        let d = a.at(index)?;
        let h = HSTRING::from(name.as_str());
        unsafe { a.mgr.SetDesktopName(d.as_raw(), hs_raw(&h)).ok() }
    })
    .ok_or_else(|| "Renaming desktops needs Windows 11 24H2 or later".into())
}

/// Gives desktop `index` its own wallpaper (Windows keeps it per desktop).
pub fn set_wallpaper(index: usize, path: String) -> Result<(), String> {
    native(move |a| {
        let d = a.at(index)?;
        let h = HSTRING::from(path.as_str());
        unsafe { a.mgr.SetDesktopWallpaper(d.as_raw(), hs_raw(&h)).ok() }
    })
    .ok_or_else(|| "Per-desktop wallpapers need Windows 11 24H2 or later".into())
}

/// Moves a window of any app to desktop `index`.
pub fn move_window(hwnd: isize, index: usize) -> Result<(), String> {
    native(move |a| {
        let d = a.at(index)?;
        let v = a.view(hwnd)?;
        unsafe { a.mgr.MoveViewToDesktop(v.as_raw(), d.as_raw()).ok() }
    })
    .ok_or_else(|| "This window cannot move between desktops".into())
}

/// The index of the desktop a window is on (None for pinned windows,
/// windows Windows does not track, or without the native service).
pub fn window_desktop(hwnd: isize) -> Option<usize> {
    native(move |a| {
        let id = unsafe { a.public.GetWindowDesktopId(HWND(hwnd as *mut c_void))? };
        let list = a.desktops()?;
        for (i, d) in list.iter().enumerate() {
            if Api::id(d)? == id {
                return Ok(Some(i));
            }
        }
        Ok(None)
    })
    .flatten()
}

/// Desktop indexes for many windows in one trip (None where unknown).
pub fn windows_desktops(hwnds: Vec<isize>) -> Vec<Option<usize>> {
    let n = hwnds.len();
    native(move |a| {
        let ids: Vec<GUID> = a
            .desktops()?
            .iter()
            .map(Api::id)
            .collect::<windows::core::Result<_>>()?;
        Ok(hwnds
            .iter()
            .map(|&h| unsafe {
                a.public
                    .GetWindowDesktopId(HWND(h as *mut c_void))
                    .ok()
                    .and_then(|g| ids.iter().position(|x| *x == g))
            })
            .collect())
    })
    .unwrap_or_else(|| vec![None; n])
}

/// Shows a window on every desktop (Hyprland's "pin"), or undoes it.
pub fn pin_window(hwnd: isize, on: bool) -> Result<(), String> {
    native(move |a| {
        let p = a
            .pins
            .as_ref()
            .ok_or_else(windows::core::Error::empty)?;
        let v = a.view(hwnd)?;
        unsafe {
            if on {
                p.PinView(v.as_raw()).ok()
            } else {
                p.UnpinView(v.as_raw()).ok()
            }
        }
    })
    .ok_or_else(|| "This window cannot be pinned".into())
}

pub fn is_pinned(hwnd: isize) -> bool {
    native(move |a| {
        let Some(p) = a.pins.as_ref() else {
            return Ok(false);
        };
        let v = a.view(hwnd)?;
        let mut out = 0;
        unsafe { p.IsViewPinned(v.as_raw(), &mut out).ok()? };
        Ok(out != 0)
    })
    .unwrap_or(false)
}

/// Calls `cb` (on the worker thread) whenever the desktops change: count,
/// names, wallpapers or the one in front. Polled every 120 ms, which costs
/// a single call into Explorer. Replaces any previous watcher; `None`
/// stops watching.
pub fn watch(cb: Option<Box<dyn Fn(Desktops) + Send>>) {
    let _ = sender().send(Box::new(move |w| {
        w.watcher = cb;
        w.last = None;
    }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn guid_formats_like_the_registry() {
        let b = [
            0x75, 0x15, 0x66, 0x38, 0x85, 0xDF, 0x90, 0x4D, 0x8A, 0x81, 0xC7, 0x28, 0x8C, 0xF1,
            0x1D, 0xFA,
        ];
        assert_eq!(
            super::guid_string(&b),
            "{38661575-DF85-4D90-8A81-C7288CF11DFA}"
        );
    }

    #[test]
    fn guid_text_matches_registry_format() {
        let g = windows::core::GUID::from_u128(0x38661575_DF85_4D90_8A81_C7288CF11DFA);
        assert_eq!(super::guid_text(&g), "{38661575-DF85-4D90-8A81-C7288CF11DFA}");
    }

    /// Read-only: the native service answers on this machine (24H2+),
    /// and agrees with the registry on the number of desktops.
    #[test]
    #[ignore = "talks to Explorer; run with --ignored on a 24H2 PC"]
    fn native_service_reads_desktops() {
        let n = super::read();
        assert!(n.native, "native service unavailable");
        assert!(n.count >= 1 && n.current < n.count);
        assert_eq!(n.ids.len(), n.count);
    }

    /// Changes real desktops but never switches the one in front: adds a
    /// desktop at the end, renames it, moves a test window (its handle in
    /// GW_TEST_HWND) there and back, pins and unpins it, then removes the
    /// desktop again. Every step checks that the active desktop and the
    /// existing desktops are unchanged.
    #[test]
    #[ignore = "changes real virtual desktops; needs GW_TEST_HWND"]
    fn native_mutations_without_switching() {
        use super::*;
        let hwnd: isize = std::env::var("GW_TEST_HWND")
            .expect("GW_TEST_HWND")
            .parse()
            .expect("hwnd");
        let before = read();
        assert!(before.native);
        struct Cleanup(usize, usize);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                // Leave the PC as it was even if an assertion failed.
                if read().count > self.1 {
                    let _ = remove(self.0);
                }
            }
        }
        let idx = create().expect("create");
        let _guard = Cleanup(idx, before.count);
        let after_create = read();
        assert_eq!(after_create.count, before.count + 1);
        assert_eq!(idx, before.count, "new desktop goes last");
        assert_eq!(after_create.current, before.current, "create must not switch");
        assert_eq!(&after_create.ids[..before.count], &before.ids[..]);

        rename(idx, "GW test".into()).expect("rename");
        assert_eq!(read().names[idx], "GW test");

        move_window(hwnd, idx).expect("move there");
        assert_eq!(window_desktop(hwnd), Some(idx));
        assert_eq!(read().current, before.current, "move must not switch");

        pin_window(hwnd, true).expect("pin");
        assert!(is_pinned(hwnd));
        pin_window(hwnd, false).expect("unpin");
        assert!(!is_pinned(hwnd));

        move_window(hwnd, before.current).expect("move back");
        assert_eq!(window_desktop(hwnd), Some(before.current));

        remove(idx).expect("remove");
        let end = read();
        assert_eq!(end.count, before.count);
        assert_eq!(end.current, before.current);
        assert_eq!(end.ids, before.ids);
        assert_eq!(end.names, before.names);
    }
}
