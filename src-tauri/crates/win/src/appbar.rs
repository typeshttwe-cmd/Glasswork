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

// ------------------------------------------------------------ edge strips

use std::sync::Mutex;

/// Screen edges for `reserve_edges`.
pub const LEFT: u32 = 0;
pub const TOP: u32 = 1;
pub const RIGHT: u32 = 2;
pub const BOTTOM: u32 = 3;

/// One hidden helper window per edge, created on demand on a thread with
/// its own message loop (Explorer sends AppBar notifications to them).
static STRIPS: Mutex<[isize; 4]> = Mutex::new([0; 4]);

unsafe extern "system" fn strip_proc(
    h: HWND,
    m: u32,
    w: windows::Win32::Foundation::WPARAM,
    l: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    windows::Win32::UI::WindowsAndMessaging::DefWindowProcW(h, m, w, l)
}

fn strips() -> [isize; 4] {
    {
        let s = STRIPS.lock().unwrap_or_else(|p| p.into_inner());
        if s[0] != 0 {
            return *s;
        }
    }
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("appbar-strips".into())
        .spawn(move || unsafe {
            use windows::core::w;
            use windows::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows::Win32::UI::WindowsAndMessaging::*;
            let inst = GetModuleHandleW(None).unwrap_or_default();
            let class = w!("GlassworkEdgeStrip");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(strip_proc),
                hInstance: inst.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let mut hs = [0isize; 4];
            for h in hs.iter_mut() {
                if let Ok(x) = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    class,
                    w!(""),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    Some(inst.into()),
                    None,
                ) {
                    *h = x.0 as isize;
                }
            }
            let _ = tx.send(hs);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .ok();
    let hs = rx.recv().unwrap_or([0; 4]);
    *STRIPS.lock().unwrap_or_else(|p| p.into_inner()) = hs;
    hs
}

/// Reserves `size` physical px along each edge of monitor `mon` (left, top,
/// right, bottom); 0 gives that edge back. Like the taskbar, maximized and
/// snapped windows then stop at the reserved strips.
pub fn reserve_edges(mon: (i32, i32, i32, i32), sizes: [i32; 4]) {
    let hs = strips();
    for (edge, (&h, &size)) in hs.iter().zip(sizes.iter()).enumerate() {
        if h == 0 {
            continue;
        }
        if size <= 0 {
            release(h);
            continue;
        }
        unsafe {
            let mut d = data(h);
            SHAppBarMessage(ABM_NEW, &mut d);
            d.uEdge = edge as u32;
            d.rc = RECT {
                left: mon.0,
                top: mon.1,
                right: mon.2,
                bottom: mon.3,
            };
            match edge as u32 {
                LEFT => d.rc.right = mon.0 + size,
                TOP => d.rc.bottom = mon.1 + size,
                RIGHT => d.rc.left = mon.2 - size,
                _ => d.rc.top = mon.3 - size,
            }
            SHAppBarMessage(ABM_QUERYPOS, &mut d);
            match edge as u32 {
                LEFT => d.rc.right = d.rc.left + size,
                TOP => d.rc.bottom = d.rc.top + size,
                RIGHT => d.rc.left = d.rc.right - size,
                _ => d.rc.top = d.rc.bottom - size,
            }
            SHAppBarMessage(ABM_SETPOS, &mut d);
        }
    }
}

/// Gives every edge back.
pub fn release_edges() {
    let hs = *STRIPS.lock().unwrap_or_else(|p| p.into_inner());
    for h in hs {
        if h != 0 {
            release(h);
        }
    }
}
