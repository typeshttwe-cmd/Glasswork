//! Registers a window as an application desktop toolbar ("AppBar"), the
//! documented way to reserve a strip of the screen: maximized windows stop
//! at its edge, like they do at the taskbar. Removing it gives the space
//! back; if the owning window is destroyed (also by a crash), Explorer
//! drops the reservation itself.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

fn data(hwnd: isize) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: HWND(hwnd as *mut _),
        uCallbackMessage: WM_APP + 0x47,
        ..Default::default()
    }
}

/// Reserves `height` physical pixels at the top of the monitor `mon`
/// (left, top, right, bottom). Returns the rectangle granted, which the
/// caller moves the window to. Calling it again updates the reservation.
pub fn reserve_top(hwnd: isize, mon: (i32, i32, i32, i32), height: i32) -> (i32, i32, i32, i32) {
    unsafe {
        let mut d = data(hwnd);
        // ABM_NEW on an already registered window just fails; harmless.
        SHAppBarMessage(ABM_NEW, &mut d);
        d.uEdge = ABE_TOP;
        d.rc = RECT {
            left: mon.0,
            top: mon.1,
            right: mon.2,
            bottom: mon.1 + height,
        };
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        d.rc.bottom = d.rc.top + height;
        SHAppBarMessage(ABM_SETPOS, &mut d);
        let _ = LPARAM(0);
        (d.rc.left, d.rc.top, d.rc.right, d.rc.bottom)
    }
}

/// Gives the reserved space back.
pub fn release(hwnd: isize) {
    unsafe {
        let mut d = data(hwnd);
        SHAppBarMessage(ABM_REMOVE, &mut d);
    }
}
