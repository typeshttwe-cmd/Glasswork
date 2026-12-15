//! Detects a fullscreen app or game in front, so overlays can step aside.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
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

/// Windows' own full-monitor surfaces: Start and Search, Task View and
/// Alt+Tab, screen snipping, the lock screen. They cover the monitor but
/// are not fullscreen apps; treating them as such paused the shortcuts and
/// hid the shell each time one opened.
fn is_shell_surface(class: &str) -> bool {
    matches!(
        class,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "MultitaskingViewFrame"
            | "ForegroundStaging"
            | "TaskSwitcherWnd"
            | "LockScreenControllerProxyWindow"
    )
}

/// Windows Glasswork's window manager made fullscreen.
static MADE: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());

pub fn set_made(windows: Vec<isize>) {
    *MADE.lock().unwrap_or_else(|p| p.into_inner()) = windows;
}

/// True for windows Glasswork itself made fullscreen (not games).
pub fn made(h: isize) -> bool {
    MADE.lock().unwrap_or_else(|p| p.into_inner()).contains(&h)
}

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
        if is_shell_surface(&cls) {
            return None;
        }
        // After a desktop switch a game can stay the foreground window
        // although it is on the other desktop now.
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            fg,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        if cloaked != 0 {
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
        // Glasswork's own fullscreen windows keep their title bar style. The
        // "busy" state below would not do for them: it changes with the
        // overlays, which then showed and hid in turns.
        if covers && made(fg.0 as isize) {
            return Some(m);
        }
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
