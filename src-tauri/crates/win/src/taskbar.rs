//! The Windows taskbar's own auto-hide setting (the same switch as Settings >
//! Personalization > Taskbar > Automatically hide the taskbar). Glasswork
//! remembers the previous state and restores it on exit.

use windows::core::PCWSTR;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

const ABS_AUTOHIDE: u32 = 1;
const ABS_ALWAYSONTOP: u32 = 2;

fn data() -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: unsafe {
            FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()).unwrap_or_default()
        },
        ..Default::default()
    }
}

pub fn autohide() -> bool {
    let mut d = data();
    (unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) } as u32) & ABS_AUTOHIDE != 0
}

pub fn set_autohide(on: bool) {
    let mut d = data();
    d.lParam = LPARAM(if on { ABS_AUTOHIDE } else { ABS_ALWAYSONTOP } as isize);
    unsafe {
        SHAppBarMessage(ABM_SETSTATE, &mut d);
    }
}

/// Every taskbar window: the main one and those on other monitors.
fn bars() -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
    let mut out = Vec::new();
    unsafe {
        if let Ok(h) = FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()) {
            out.push(h);
        }
        let mut after = None;
        while let Ok(h) = FindWindowExW(
            None,
            after,
            windows::core::w!("Shell_SecondaryTrayWnd"),
            PCWSTR::null(),
        ) {
            if h.is_invalid() {
                break;
            }
            out.push(h);
            after = Some(h);
        }
    }
    out
}

/// True when any taskbar window is on screen.
pub fn bar_shown() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    bars()
        .into_iter()
        .any(|h| unsafe { IsWindowVisible(h).as_bool() })
}

/// Hides or shows the taskbar windows themselves. Used together with
/// auto-hide, so the taskbar does not slide up over the Dock. Nothing is
/// stored: restarting Explorer, or Glasswork quitting, brings it back.
pub fn set_bar_hidden(hidden: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNA};
    for h in bars() {
        unsafe {
            let _ = ShowWindow(h, if hidden { SW_HIDE } else { SW_SHOWNA });
        }
    }
}
