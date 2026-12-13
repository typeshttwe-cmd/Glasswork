//! Top-level application windows (what the taskbar would show), their
//! process image and AppUserModelID, and activation.

use crate::from_wide;
use serde::Serialize;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VK_MENU,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppWindow {
    pub hwnd: isize,
    pub title: String,
    /// Lower-cased full path of the process image.
    pub exe: String,
    pub aumid: Option<String>,
    pub minimized: bool,
    pub foreground: bool,
}

pub fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                .is_ok();
        let _ = CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]).to_lowercase())
    }
}

pub fn window_aumid(h: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        let v = store.GetValue(&PKEY_AppUserModel_ID).ok()?;
        let s = v.to_string();
        (!s.is_empty()).then_some(s)
    }
}

fn is_cloaked(h: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4).is_ok()
            && cloaked != 0
    }
}

/// True for windows that would get a taskbar button.
pub fn is_app_window(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || is_cloaked(h) {
            return false;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_APPWINDOW.0 != 0 {
            return true;
        }
        if ex & WS_EX_TOOLWINDOW.0 != 0 || ex & WS_EX_NOACTIVATE.0 != 0 {
            return false;
        }
        let owner = GetWindow(h, GW_OWNER).unwrap_or_default();
        if !owner.is_invalid() {
            return false;
        }
        GetWindowTextLengthW(h) > 0
    }
}

pub fn list() -> Vec<AppWindow> {
    unsafe extern "system" fn cb(h: HWND, data: LPARAM) -> windows::core::BOOL {
        let v = &mut *(data.0 as *mut Vec<HWND>);
        v.push(h);
        true.into()
    }
    let mut handles: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut handles as *mut _ as isize));
    }
    let me = unsafe { GetCurrentProcessId() };
    let fg = unsafe { GetForegroundWindow() };
    let mut out = Vec::new();
    for h in handles {
        if !is_app_window(h) {
            continue;
        }
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
        }
        if pid == me {
            continue;
        }
        let mut title = [0u16; 512];
        let n = unsafe { GetWindowTextW(h, &mut title) };
        let exe = process_path(pid).unwrap_or_default();
        out.push(AppWindow {
            hwnd: h.0 as isize,
            title: from_wide(&title[..n.max(0) as usize]),
            exe,
            aumid: window_aumid(h),
            minimized: unsafe { IsIconic(h).as_bool() },
            foreground: h == fg,
        });
    }
    out
}

/// Brings a window to the front (restoring it if minimized). Clicking the
/// dock icon of the window that is already in front minimizes it, like the
/// Windows taskbar.
pub fn activate(h: isize, toggle: bool) {
    let h = hwnd(h);
    unsafe {
        let fg = GetForegroundWindow();
        if toggle && fg == h && !IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_MINIMIZE);
            return;
        }
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        if !SetForegroundWindow(h).as_bool() {
            // Foreground lock: a synthetic Alt press makes us the last
            // input source, which Windows accepts.
            keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_EXTENDEDKEY, 0);
            keybd_event(
                VK_MENU.0 as u8,
                0,
                KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                0,
            );
            let _ = SetForegroundWindow(h);
        }
        let _ = BringWindowToTop(h);
    }
}

pub fn minimize(h: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_MINIMIZE);
    }
}

/// Politely asks a window to close (same as clicking its X).
pub fn close(h: isize) {
    unsafe {
        let _ = PostMessageW(
            Some(hwnd(h)),
            WM_CLOSE,
            Default::default(),
            Default::default(),
        );
    }
}

pub fn rect(h: isize) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd(h), &mut r).ok().map(|_| r) }
}

/// The foreground window if it is an ordinary app window.
pub fn foreground_app() -> Option<isize> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || !is_app_window(h) {
            return None;
        }
        Some(h.0 as isize)
    }
}

/// The visible frame of a window (without the invisible resize borders),
/// as (left, top, right, bottom) in physical pixels. None when minimized.
pub fn frame_rect(h: isize) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
    let hw = hwnd(h);
    unsafe {
        if IsIconic(hw).as_bool() {
            return None;
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(
            hw,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
        .is_err()
        {
            GetWindowRect(hw, &mut r).ok()?;
        }
        Some((r.left, r.top, r.right, r.bottom))
    }
}

/// Work area (left, top, right, bottom) of the monitor a window is on.
pub fn work_area_of(h: isize) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    unsafe {
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(
            MonitorFromWindow(hwnd(h), MONITOR_DEFAULTTONEAREST),
            &mut mi,
        )
        .as_bool()
        {
            let r = mi.rcWork;
            Some((r.left, r.top, r.right, r.bottom))
        } else {
            None
        }
    }
}

pub fn is_maximized(h: isize) -> bool {
    unsafe { IsZoomed(hwnd(h)).as_bool() }
}

/// Moves a window to a rectangle in physical pixels, restoring it first if
/// it is maximized or minimized. The invisible resize borders Windows adds
/// around normal windows are compensated so the visible frame lands
/// exactly on the rectangle.
pub fn place(h: isize, x: i32, y: i32, w: i32, hgt: i32) {
    use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
    let hw = hwnd(h);
    unsafe {
        if IsZoomed(hw).as_bool() || IsIconic(hw).as_bool() {
            let _ = ShowWindow(hw, SW_RESTORE);
        }
        let mut outer = RECT::default();
        let mut frame = RECT::default();
        let (mut dl, mut dt, mut dr, mut db) = (0, 0, 0, 0);
        if GetWindowRect(hw, &mut outer).is_ok()
            && DwmGetWindowAttribute(
                hw,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut frame as *mut _ as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )
            .is_ok()
        {
            dl = frame.left - outer.left;
            dt = frame.top - outer.top;
            dr = outer.right - frame.right;
            db = outer.bottom - frame.bottom;
        }
        let _ = SetWindowPos(
            hw,
            None,
            x - dl,
            y - dt,
            w + dl + dr,
            hgt + dt + db,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

pub fn maximize(h: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_MAXIMIZE);
    }
}

pub fn restore(h: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_SHOWNOACTIVATE);
        if IsIconic(hwnd(h)).as_bool() {
            let _ = ShowWindow(hwnd(h), SW_RESTORE);
        }
    }
}

/// The foreground app window as (hwnd, exe path, AUMID, title), or None
/// when the desktop, the taskbar or a Glasswork window is in front.
pub fn foreground_info() -> Option<(isize, String, Option<String>, String)> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || !is_app_window(h) {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return None;
        }
        let mut title = [0u16; 512];
        let n = GetWindowTextW(h, &mut title);
        Some((
            h.0 as isize,
            process_path(pid).unwrap_or_default(),
            window_aumid(h),
            from_wide(&title[..n.max(0) as usize]),
        ))
    }
}
