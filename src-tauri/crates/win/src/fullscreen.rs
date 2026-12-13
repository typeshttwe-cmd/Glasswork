//! Detects a fullscreen app or game in front, so overlays can step aside.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
    IsZoomed, GWL_STYLE, WS_CAPTION,
};

/// Returns the bounds of the monitor that has a fullscreen window in front,
/// or None.
pub fn fullscreen_monitor() -> Option<RECT> {
    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_invalid() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return None;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls);
        let cls = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
        if matches!(
            cls.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return None;
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return None;
        }
        let m = mi.rcMonitor;
        let covers =
            r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
        // A maximized window with a title bar also covers the monitor when
        // the taskbar auto-hides; that is not fullscreen.
        let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
        let has_caption = style & WS_CAPTION.0 == WS_CAPTION.0;
        let state = SHQueryUserNotificationState().ok();
        let exclusive = matches!(state, Some(s) if s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE);
        let busy = matches!(state, Some(s) if s == QUNS_BUSY);
        ((covers && (!has_caption || busy)) || exclusive).then_some(m)
    }
}

/// The bounds of the monitor whose foreground window (not the desktop or
/// taskbar) is maximized, which hides the desktop behind it.
pub fn foreground_maximized() -> Option<RECT> {
    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_invalid() {
            return None;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls);
        let cls = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
        if matches!(
            cls.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        if !IsZoomed(fg).as_bool() {
            return None;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST), &mut mi)
            .as_bool()
            .then_some(mi.rcMonitor)
    }
}

/// True while the Start menu, Search, or the taskbar itself has focus.
pub fn shell_ui_in_front() -> bool {
    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_invalid() {
            return false;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls);
        let cls = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
        matches!(
            cls.as_str(),
            "Windows.UI.Core.CoreWindow"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "XamlExplorerHostIslandWindow"
        )
    }
}
