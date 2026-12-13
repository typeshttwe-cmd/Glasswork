//! Wallpaper (IDesktopWallpaper, the API Settings uses) and the desktop
//! WorkerW window that hosts animated wallpapers behind the icons.

use crate::{hstr, Ctx, Res};
use serde::Serialize;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper, DWPOS_FILL};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonitorWallpaper {
    pub path: String,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    /// fill, fit, stretch, tile, center, span
    pub position: String,
}

fn dw() -> Res<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ctx("desktop wallpaper") }
}

pub fn wallpapers() -> Res<Vec<MonitorWallpaper>> {
    let d = dw()?;
    let mut out = Vec::new();
    unsafe {
        let pos = match d.GetPosition().map(|p| p.0).unwrap_or(4) {
            0 => "center",
            1 => "tile",
            2 => "stretch",
            3 => "fit",
            5 => "span",
            _ => "fill",
        };
        let n = d.GetMonitorDevicePathCount().ctx("monitors")?;
        for i in 0..n {
            let Ok(id) = d.GetMonitorDevicePathAt(i) else {
                continue;
            };
            let rect = d.GetMonitorRECT(PCWSTR(id.0)).unwrap_or_default();
            let path = d
                .GetWallpaper(PCWSTR(id.0))
                .map(|p| {
                    let s = p.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(p.0 as _));
                    s
                })
                .unwrap_or_default();
            CoTaskMemFree(Some(id.0 as _));
            if rect.right > rect.left {
                out.push(MonitorWallpaper {
                    path,
                    left: rect.left,
                    top: rect.top,
                    right: rect.right,
                    bottom: rect.bottom,
                    position: pos.into(),
                });
            }
        }
    }
    Ok(out)
}

/// Sets the same wallpaper on every monitor, filled.
pub fn set_wallpaper(path: &str) -> Res<()> {
    let d = dw()?;
    unsafe {
        d.SetWallpaper(PCWSTR::null(), &hstr(path))
            .ctx("set wallpaper")?;
        let _ = d.SetPosition(DWPOS_FILL);
    }
    Ok(())
}

fn class_of(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// Finds (creating if needed) the WorkerW window that sits between the
/// wallpaper and the desktop icons. Works on both the classic layout and the
/// Windows 11 24H2+ layout where WorkerW became a child of Progman.
pub fn worker_w() -> Option<HWND> {
    unsafe {
        let progman = FindWindowW(windows::core::w!("Progman"), PCWSTR::null()).ok()?;
        // Ask Progman to spawn the WorkerW behind the icons.
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0xD),
            LPARAM(0x1),
            SMTO_NORMAL,
            1000,
            None,
        );
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0),
            LPARAM(0),
            SMTO_NORMAL,
            1000,
            None,
        );

        // 24H2+: WorkerW is a child of Progman.
        if let Ok(w) = FindWindowExW(
            Some(progman),
            None,
            windows::core::w!("WorkerW"),
            PCWSTR::null(),
        ) {
            return Some(w);
        }
        // Classic: the WorkerW that follows the window hosting SHELLDLL_DefView.
        unsafe extern "system" fn cb(h: HWND, data: LPARAM) -> windows::core::BOOL {
            let out = &mut *(data.0 as *mut Option<HWND>);
            if FindWindowExW(
                Some(h),
                None,
                windows::core::w!("SHELLDLL_DefView"),
                PCWSTR::null(),
            )
            .is_ok()
            {
                if let Ok(w) =
                    FindWindowExW(None, Some(h), windows::core::w!("WorkerW"), PCWSTR::null())
                {
                    *out = Some(w);
                }
            }
            true.into()
        }
        let mut found: Option<HWND> = None;
        let _ = EnumWindows(Some(cb), LPARAM(&mut found as *mut _ as isize));
        found.filter(|h| class_of(*h) == "WorkerW")
    }
}

/// Reparents `child` into the desktop layer behind the icons and sizes it
/// to `rect` (virtual-screen coordinates).
pub fn attach_behind_icons(child: isize, rect: RECT) -> Res<()> {
    let child = HWND(child as *mut _);
    let host = worker_w().ok_or("Could not find the desktop wallpaper layer")?;
    unsafe {
        let style = GetWindowLongPtrW(child, GWL_STYLE);
        SetWindowLongPtrW(
            child,
            GWL_STYLE,
            (style | WS_CHILD.0 as isize) & !(WS_POPUP.0 as isize),
        );
        SetParent(child, Some(host)).ctx("reparent")?;
        // WorkerW's client area starts at the virtual-screen origin.
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        SetWindowPos(
            child,
            None,
            rect.left - vx,
            rect.top - vy,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOZORDER,
        )
        .ctx("position")?;
    }
    Ok(())
}

pub fn detach(child: isize) {
    unsafe {
        let child = HWND(child as *mut _);
        let _ = SetParent(child, None);
        let _ = ShowWindow(child, SW_HIDE);
    }
}
