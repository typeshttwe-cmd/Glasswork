//! Window-manager primitives: which windows can be managed, monitors, fast
//! asynchronous placement, DWM frame colour and corners, window thumbnails
//! and a window-event feed.
//!
//! Everything here uses documented Win32/DWM calls on other apps' top-level
//! windows. Placement uses `SWP_ASYNCWINDOWPOS`, so a hung app can never
//! stall Glasswork. Frame colour and corner changes are undone with
//! `reset_frame` (DWM's own "default" values).

use serde::Serialize;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Win {
    pub hwnd: isize,
    pub title: String,
    pub class: String,
    /// Lower-cased file name of the process image ("code.exe").
    pub exe: String,
    /// Visible frame (left, top, right, bottom), physical px.
    pub frame: (i32, i32, i32, i32),
    pub minimized: bool,
    pub maximized: bool,
    /// Has a sizing border (tileable). Fixed-size dialogs float.
    pub resizable: bool,
    /// Hidden by Windows because it lives on another virtual desktop.
    pub other_desktop: bool,
    /// Owned popup or dialog (floats).
    pub dialog: bool,
    /// Covers its whole monitor without a frame (games, video players).
    pub fullscreen: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub handle: isize,
    pub full: (i32, i32, i32, i32),
    pub work: (i32, i32, i32, i32),
    pub primary: bool,
    pub dpi_scale: f64,
}

fn cloak(h: HWND) -> u32 {
    let mut c = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut _ as _, 4);
    }
    c
}

fn text(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn class(h: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

pub(crate) fn exe_of(h: HWND) -> String {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::*;
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
            .is_ok();
        let _ = CloseHandle(p);
        if !ok {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        full.rsplit('\\').next().unwrap_or("").to_string()
    }
}

pub fn frame(h: isize) -> Option<(i32, i32, i32, i32)> {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(
            hwnd(h),
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            size_of::<RECT>() as u32,
        )
        .is_err()
        {
            GetWindowRect(hwnd(h), &mut r).ok()?;
        }
    }
    Some((r.left, r.top, r.right, r.bottom))
}

fn monitor_rect(h: HWND) -> Option<RECT> {
    unsafe {
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi)
            .as_bool()
            .then_some(mi.rcMonitor)
    }
}

fn own_pid() -> u32 {
    static P: OnceLock<u32> = OnceLock::new();
    *P.get_or_init(|| unsafe { windows::Win32::System::Threading::GetCurrentProcessId() })
}

/// Describes a window if it is an app window a window manager should know
/// about (what would get a taskbar button), else None. Windows hidden on
/// other virtual desktops are included and flagged.
pub fn describe(h: isize) -> Option<Win> {
    let w = hwnd(h);
    unsafe {
        if !IsWindow(Some(w)).as_bool() || !IsWindowVisible(w).as_bool() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(w, Some(&mut pid));
        if pid == own_pid() {
            return None;
        }
        let c = cloak(w);
        // 2 = cloaked by the shell (another virtual desktop); anything else
        // (app-cloaked UWP frames, suspended apps) is not a real window.
        if c != 0 && c & DWM_CLOAKED_SHELL == 0 {
            return None;
        }
        let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
        let style = GetWindowLongPtrW(w, GWL_STYLE) as u32;
        let owner = GetWindow(w, GW_OWNER).unwrap_or_default();
        let app = ex & WS_EX_APPWINDOW.0 != 0;
        if !app {
            if ex & WS_EX_TOOLWINDOW.0 != 0 || ex & WS_EX_NOACTIVATE.0 != 0 {
                return None;
            }
            if !owner.is_invalid() {
                return None;
            }
        }
        let title = text(w);
        let class = class(w);
        if title.is_empty() && class != "ApplicationFrameWindow" {
            return None;
        }
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        let fr = frame(h)?;
        let fullscreen = style & WS_CAPTION.0 != WS_CAPTION.0
            && monitor_rect(w).is_some_and(|m| {
                fr.0 <= m.left && fr.1 <= m.top && fr.2 >= m.right && fr.3 >= m.bottom
            });
        Some(Win {
            hwnd: h,
            title,
            exe: exe_of(w),
            class,
            frame: fr,
            minimized: IsIconic(w).as_bool(),
            maximized: IsZoomed(w).as_bool(),
            resizable: style & WS_THICKFRAME.0 != 0,
            other_desktop: c & DWM_CLOAKED_SHELL != 0,
            dialog: !owner.is_invalid() || style & WS_POPUP.0 != 0 && style & WS_CAPTION.0 == 0,
            fullscreen,
        })
    }
}

unsafe extern "system" fn collect(h: HWND, l: LPARAM) -> BOOL {
    let v = &mut *(l.0 as *mut Vec<isize>);
    v.push(h.0 as isize);
    BOOL(1)
}

/// Every manageable window, in z-order (front first), on all virtual
/// desktops of this Win32 desktop.
pub fn windows() -> Vec<Win> {
    let mut hs: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut hs as *mut _ as isize));
    }
    hs.into_iter().filter_map(describe).collect()
}

unsafe extern "system" fn mon_proc(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let v = &mut *(l.0 as *mut Vec<Monitor>);
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(m, &mut mi).as_bool() {
        let mut dx = 96u32;
        let mut dy = 96u32;
        let _ = windows::Win32::UI::HiDpi::GetDpiForMonitor(
            m,
            windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI,
            &mut dx,
            &mut dy,
        );
        let r = |r: RECT| (r.left, r.top, r.right, r.bottom);
        v.push(Monitor {
            handle: m.0 as isize,
            full: r(mi.rcMonitor),
            work: r(mi.rcWork),
            primary: mi.dwFlags & 1 != 0,
            dpi_scale: dx as f64 / 96.0,
        });
    }
    BOOL(1)
}

/// Monitors, primary first.
pub fn monitors() -> Vec<Monitor> {
    let mut v: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(mon_proc), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by_key(|m| !m.primary);
    v
}

/// The monitor (index into `monitors()`) holding most of a frame.
pub fn monitor_index(mons: &[Monitor], f: (i32, i32, i32, i32)) -> usize {
    let cx = (f.0 + f.2) / 2;
    let cy = (f.1 + f.3) / 2;
    mons.iter()
        .position(|m| cx >= m.full.0 && cx < m.full.2 && cy >= m.full.1 && cy < m.full.3)
        .unwrap_or(0)
}

/// The invisible resize border around a window's visible frame (left, top,
/// right, bottom). Only right while the window stands still: the two
/// rectangles it comes from are updated at different moments.
pub fn insets(h: isize) -> (i32, i32, i32, i32) {
    let mut outer = RECT::default();
    unsafe {
        if GetWindowRect(hwnd(h), &mut outer).is_err() {
            return (0, 0, 0, 0);
        }
    }
    frame(h).map_or((0, 0, 0, 0), |f| {
        (
            f.0 - outer.left,
            f.1 - outer.top,
            outer.right - f.2,
            outer.bottom - f.3,
        )
    })
}

/// Moves a window's visible frame to a rectangle (physical px). Restores a
/// maximized window first. Asynchronous: never waits for the app.
pub fn place(h: isize, x: i32, y: i32, w: i32, hgt: i32) {
    set_frame(h, x, y, w, hgt, insets(h), SWP_ASYNCWINDOWPOS);
}

/// `place` with the border measured beforehand, returning only after the app
/// has handled the move. For moving a window several times in a row, on a
/// thread that may wait: a hung app holds it until it recovers.
pub fn place_and_wait(h: isize, x: i32, y: i32, w: i32, hgt: i32, inset: (i32, i32, i32, i32)) {
    set_frame(h, x, y, w, hgt, inset, SET_WINDOW_POS_FLAGS(0));
}

fn set_frame(
    h: isize,
    x: i32,
    y: i32,
    w: i32,
    hgt: i32,
    (dl, dt, dr, db): (i32, i32, i32, i32),
    how: SET_WINDOW_POS_FLAGS,
) {
    let hw = hwnd(h);
    unsafe {
        if IsZoomed(hw).as_bool() {
            let _ = ShowWindowAsync(hw, SW_RESTORE);
        }
        let _ = SetWindowPos(
            hw,
            None,
            x - dl,
            y - dt,
            w + dl + dr,
            hgt + dt + db,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | how,
        );
    }
}

/// Puts a window on top of the others (without activating it).
pub fn raise(h: isize) {
    unsafe {
        let _ = SetWindowPos(
            hwnd(h),
            Some(HWND_TOP),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        );
    }
}

pub fn minimize(h: isize) {
    unsafe {
        let _ = ShowWindowAsync(hwnd(h), SW_MINIMIZE);
    }
}

pub fn show(h: isize) {
    unsafe {
        let _ = ShowWindowAsync(hwnd(h), SW_SHOWNOACTIVATE);
    }
}

pub fn toggle_maximize(h: isize) {
    unsafe {
        let z = IsZoomed(hwnd(h)).as_bool();
        let _ = ShowWindowAsync(hwnd(h), if z { SW_RESTORE } else { SW_MAXIMIZE });
    }
}

/// Where a window was: its outer rectangle and whether it was maximized.
#[derive(Debug, Clone)]
pub struct Place {
    pub hwnd: isize,
    rect: (i32, i32, i32, i32),
    maximized: bool,
}

/// The places of every app window that is not minimized.
pub fn places() -> Vec<Place> {
    windows()
        .into_iter()
        .filter(|w| !w.minimized)
        .filter_map(|w| {
            let mut r = RECT::default();
            unsafe { GetWindowRect(hwnd(w.hwnd), &mut r) }.ok()?;
            Some(Place {
                hwnd: w.hwnd,
                rect: (r.left, r.top, r.right, r.bottom),
                maximized: w.maximized,
            })
        })
        .collect()
}

/// Puts windows back where they were, without activating any, and returns
/// how many were somewhere else. Closed and minimized windows are skipped.
/// A title bar that would end up under a reserved top edge goes below it.
pub fn put_back(places: &[Place]) -> usize {
    let mons = monitors();
    let mut moved = 0;
    for p in places {
        let h = hwnd(p.hwnd);
        unsafe {
            if !IsWindow(Some(h)).as_bool() || IsIconic(h).as_bool() {
                continue;
            }
            let zoomed = IsZoomed(h).as_bool();
            if p.maximized {
                // Windows refits maximized windows itself.
                if !zoomed {
                    let _ = ShowWindowAsync(h, SW_MAXIMIZE);
                    moved += 1;
                }
                continue;
            }
            if zoomed {
                let _ = ShowWindowAsync(h, SW_RESTORE);
            }
            let (l, mut t, r, b) = p.rect;
            if let Some(m) = mons.get(monitor_index(&mons, p.rect)) {
                // A maximized-like window may start a border's width higher.
                if t < m.work.1 - 8 && b > m.work.1 + 60 {
                    t = m.work.1;
                }
            }
            let mut now = RECT::default();
            if GetWindowRect(h, &mut now).is_ok()
                && (now.left, now.top, now.right, now.bottom) == (l, t, r, b)
            {
                continue;
            }
            moved += 1;
            let _ = SetWindowPos(
                h,
                None,
                l,
                t,
                r - l,
                b - t,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
            );
        }
    }
    moved
}

/// True while the left mouse button is held.
pub fn mouse_down() -> bool {
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 }
}

/// True when an app window of this desktop lies below `h` in the stacking
/// order. Windows opens a program's window at the very bottom when another
/// program keeps the focus, which is below the desktop widgets.
pub fn covers_a_window(h: isize) -> bool {
    let mut next = hwnd(h);
    unsafe {
        while let Ok(w) = GetWindow(next, GW_HWNDNEXT) {
            if w.is_invalid() {
                break;
            }
            next = w;
            if describe(w.0 as isize).is_some_and(|w| !w.other_desktop && !w.minimized) {
                return true;
            }
        }
    }
    false
}

/// The app window under a screen point, if it can be managed.
pub fn window_at(x: i32, y: i32) -> Option<Win> {
    let h = unsafe {
        let h = WindowFromPoint(windows::Win32::Foundation::POINT { x, y });
        if h.is_invalid() {
            return None;
        }
        GetAncestor(h, GA_ROOT)
    };
    describe(h.0 as isize)
}

/// Keeps a window above the others, or lets it go again.
pub fn set_topmost(h: isize, on: bool) {
    unsafe {
        let _ = SetWindowPos(
            hwnd(h),
            Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        );
    }
}

/// Waits for the next frame of the desktop, so window moves are paced by
/// the screen and not by a timer.
pub fn wait_frame() {
    if unsafe { DwmFlush() }.is_err() {
        std::thread::sleep(std::time::Duration::from_millis(8));
    }
}

pub fn is_window(h: isize) -> bool {
    unsafe { IsWindow(Some(hwnd(h))).as_bool() }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Colours the 1px Windows 11 frame of a window (COLORREF 0x00BBGGRR).
pub fn set_border(h: isize, color: u32) {
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd(h),
            DWMWA_BORDER_COLOR,
            &color as *const _ as *const _,
            4,
        );
    }
}

/// Corner style: 0 default, 1 square, 2 round, 3 small round.
pub fn set_corners(h: isize, pref: u32) {
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd(h),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const _ as *const _,
            4,
        );
    }
}

/// Gives a window its default Windows frame colour and corners back.
pub fn reset_frame(h: isize) {
    set_border(h, 0xFFFF_FFFF); // DWMWA_COLOR_DEFAULT
    set_corners(h, 0);
}

/// A downscaled picture of a window (also windows on other desktops, as
/// far as the app paints them), as PNG bytes. `max_w` in px.
pub fn thumbnail(h: isize, max_w: i32) -> Option<Vec<u8>> {
    let hw = hwnd(h);
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(hw, &mut r).ok()?;
        let (w, hh) = (r.right - r.left, r.bottom - r.top);
        if w < 8 || hh < 8 || IsIconic(hw).as_bool() {
            return None;
        }
        let screen = GetDC(None);
        let src = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, hh);
        let old = SelectObject(src, bmp.into());
        // PW_RENDERFULLCONTENT (2): also captures GPU-drawn content.
        let ok = PrintWindow(hw, src, PRINT_WINDOW_FLAGS(2)).as_bool();
        let scale = (max_w as f64 / w as f64).min(1.0);
        let (tw, th) = (
            ((w as f64 * scale) as i32).max(1),
            ((hh as f64 * scale) as i32).max(1),
        );
        let dst = CreateCompatibleDC(Some(screen));
        let small = CreateCompatibleBitmap(screen, tw, th);
        let old2 = SelectObject(dst, small.into());
        SetStretchBltMode(dst, HALFTONE);
        let _ = StretchBlt(dst, 0, 0, tw, th, Some(src), 0, 0, w, hh, SRCCOPY);
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: tw,
                biHeight: -th,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (tw * th * 4) as usize];
        let lines = GetDIBits(
            dst,
            small,
            0,
            th as u32,
            Some(px.as_mut_ptr() as *mut _),
            &mut bi,
            DIB_RGB_COLORS,
        );
        SelectObject(dst, old2);
        SelectObject(src, old);
        let _ = DeleteObject(small.into());
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dst);
        let _ = DeleteDC(src);
        ReleaseDC(None, screen);
        if !ok || lines == 0 {
            return None;
        }
        // BGRA → RGBA, opaque. An all-black capture means the app did not
        // paint for us; report nothing so the caller shows an icon.
        let mut lit = false;
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
            lit |= p[0] > 8 || p[1] > 8 || p[2] > 8;
        }
        if !lit {
            return None;
        }
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, tw as u32, th as u32);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().ok()?;
            w.write_image_data(&px).ok()?;
        }
        Some(out)
    }
}

// --------------------------------------------------------------- events

/// Window events a window manager reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Shown,
    Destroyed,
    Hidden,
    Minimized,
    Restored,
    MoveStart,
    MoveEnd,
    Foreground,
    Cloaked,
    Uncloaked,
}

type EventSink = Box<dyn Fn(Event, isize) + Send + Sync>;
static EVENT_SINK: OnceLock<EventSink> = OnceLock::new();
static EVENT_THREAD: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn win_event(
    _: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    id_object: i32,
    id_child: i32,
    _: u32,
    _: u32,
) {
    if id_object != 0 || id_child != 0 || h.is_invalid() {
        return;
    }
    let e = match event {
        EVENT_OBJECT_SHOW => Event::Shown,
        EVENT_OBJECT_DESTROY => Event::Destroyed,
        EVENT_OBJECT_HIDE => Event::Hidden,
        EVENT_SYSTEM_MINIMIZESTART => Event::Minimized,
        EVENT_SYSTEM_MINIMIZEEND => Event::Restored,
        EVENT_SYSTEM_MOVESIZESTART => Event::MoveStart,
        EVENT_SYSTEM_MOVESIZEEND => Event::MoveEnd,
        EVENT_SYSTEM_FOREGROUND => Event::Foreground,
        EVENT_OBJECT_CLOAKED => Event::Cloaked,
        EVENT_OBJECT_UNCLOAKED => Event::Uncloaked,
        _ => return,
    };
    if let Some(s) = EVENT_SINK.get() {
        s(e, h.0 as isize);
    }
}

/// Starts the window-event feed (once) on its own thread. `sink` must
/// return quickly.
pub fn watch_events(sink: impl Fn(Event, isize) + Send + Sync + 'static) {
    if EVENT_SINK.set(Box::new(sink)).is_err() {
        return;
    }
    std::thread::Builder::new()
        .name("winevents".into())
        .spawn(|| unsafe {
            EVENT_THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
            let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
            let hooks = [
                SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    None,
                    Some(win_event),
                    0,
                    0,
                    flags,
                ),
                SetWinEventHook(
                    EVENT_SYSTEM_MOVESIZESTART,
                    EVENT_SYSTEM_MINIMIZEEND,
                    None,
                    Some(win_event),
                    0,
                    0,
                    flags,
                ),
                SetWinEventHook(
                    EVENT_OBJECT_DESTROY,
                    EVENT_OBJECT_HIDE,
                    None,
                    Some(win_event),
                    0,
                    0,
                    flags,
                ),
                SetWinEventHook(
                    EVENT_OBJECT_CLOAKED,
                    EVENT_OBJECT_UNCLOAKED,
                    None,
                    Some(win_event),
                    0,
                    0,
                    flags,
                ),
            ];
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            for h in hooks {
                let _ = UnhookWinEvent(h);
            }
        })
        .ok();
}

pub fn stop_events() {
    let t = EVENT_THREAD.load(Ordering::Relaxed);
    if t != 0 {
        unsafe {
            let _ = PostThreadMessageW(t, WM_QUIT, Default::default(), LPARAM(0));
        }
    }
}
