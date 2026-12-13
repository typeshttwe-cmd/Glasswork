//! The native half of the Liquid Glass system.
//!
//! WebView2 cannot blur what is *behind* its window (CSS `backdrop-filter`
//! only sees the page itself), so real background blur comes from DWM:
//!
//! * Rectangular panels (Spotlight, Control Center, the dashboard) get a DWM
//!   blur/acrylic accent on the whole window plus Windows 11 rounded corners.
//! * Shaped surfaces (the dock) use a *plate*: a tiny native window with the
//!   accent, clipped to a rounded rectangle and kept directly beneath the
//!   transparent web layer that draws the icons, highlights and borders.
//!
//! Plates are click-through (layered + transparent) so they never steal
//! input, and they carry no content of their own.

use crate::{pcwstr, wide, Res};
use std::sync::Once;
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    CreateRoundRectRgn, GetStockObject, SetWindowRgn, BLACK_BRUSH, HBRUSH,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::*;

#[repr(C)]
struct AccentPolicy {
    state: u32,
    flags: u32,
    gradient: u32,
    animation: u32,
}

#[repr(C)]
struct CompositionData {
    attrib: u32,
    data: *mut core::ffi::c_void,
    size: usize,
}

type Swca = unsafe extern "system" fn(HWND, *mut CompositionData) -> BOOL;

fn swca() -> Option<Swca> {
    unsafe {
        let user32 = GetModuleHandleW(windows::core::w!("user32.dll")).ok()?;
        let f = GetProcAddress(user32, windows::core::s!("SetWindowCompositionAttribute"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Swca,
        >(f))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    None,
    /// Tint color only, no blur.
    Tint,
    Blur,
    Acrylic,
}

/// Packs `#rrggbb` + alpha into the ABGR value DWM expects.
pub fn tint(hex: &str, alpha: f64) -> u32 {
    let h = hex.trim_start_matches('#');
    let p = |i: usize| u32::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    (a << 24) | (p(4) << 16) | (p(2) << 8) | p(0)
}

/// Applies (or removes) the DWM blur behind a window. `tint_abgr` colors
/// the blurred backdrop.
pub fn set_backdrop(hwnd: isize, backdrop: Backdrop, tint_abgr: u32) -> Res<()> {
    let f = swca().ok_or("SetWindowCompositionAttribute is unavailable")?;
    let (state, gradient) = match backdrop {
        Backdrop::None => (0, 0),
        Backdrop::Tint => (
            2,
            (tint_abgr & 0x00FF_FFFF) | (tint_abgr & 0xFF00_0000).max(0x0100_0000),
        ),
        Backdrop::Blur => (3, tint_abgr),
        // Acrylic with zero alpha misrenders; keep at least 1.
        Backdrop::Acrylic => (
            4,
            (tint_abgr & 0x00FF_FFFF) | (tint_abgr & 0xFF00_0000).max(0x0100_0000),
        ),
    };
    let mut policy = AccentPolicy {
        state,
        flags: 2,
        gradient,
        animation: 0,
    };
    let mut data = CompositionData {
        attrib: 19, // WCA_ACCENT_POLICY
        data: &mut policy as *mut _ as _,
        size: std::mem::size_of::<AccentPolicy>(),
    };
    unsafe {
        let _ = f(HWND(hwnd as *mut _), &mut data);
    }
    Ok(())
}

/// Windows 11 rounded window corners (anti-aliased, drawn by DWM).
pub fn set_rounded(hwnd: isize, round: bool) {
    let pref: DWM_WINDOW_CORNER_PREFERENCE = if round {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            HWND(hwnd as *mut _),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const _ as _,
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
    }
}

fn ex_style(hwnd: isize) -> u32 {
    unsafe { GetWindowLongPtrW(HWND(hwnd as *mut _), GWL_EXSTYLE) as u32 }
}

fn set_ex_style(hwnd: isize, v: u32) {
    unsafe {
        SetWindowLongPtrW(HWND(hwnd as *mut _), GWL_EXSTYLE, v as isize);
    }
}

/// Lets a window take clicks without becoming the active window, so the
/// dock and island never steal focus from the app being used.
pub fn set_no_activate(hwnd: isize, on: bool) {
    let s = ex_style(hwnd);
    let n = if on {
        s | WS_EX_NOACTIVATE.0
    } else {
        s & !WS_EX_NOACTIVATE.0
    };
    if n != s {
        set_ex_style(hwnd, n);
    }
}

/// Shows a window without activating it (no focus change).
pub fn show_no_activate(hwnd: isize) {
    unsafe {
        let _ = ShowWindow(HWND(hwnd as *mut _), SW_SHOWNOACTIVATE);
    }
}

/// Hides a window at once (not queued behind other window messages).
pub fn hide_now(hwnd: isize) {
    unsafe {
        let _ = ShowWindow(HWND(hwnd as *mut _), SW_HIDE);
    }
}

pub fn is_shown(hwnd: isize) -> bool {
    unsafe { IsWindowVisible(HWND(hwnd as *mut _)).as_bool() }
}

/// Hides a window from Alt+Tab and the taskbar.
pub fn set_tool_window(hwnd: isize) {
    let s = ex_style(hwnd);
    set_ex_style(hwnd, (s | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0);
}

pub fn send_to_bottom(hwnd: isize) {
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd as *mut _),
            Some(HWND_BOTTOM),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

pub fn bring_topmost(hwnd: isize) {
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd as *mut _),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Cursor position in physical pixels.
pub fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

pub fn mouse_buttons_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    unsafe {
        (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0
    }
}

// ------------------------------------------------------------------ plates

unsafe extern "system" fn plate_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(h, msg, w, l),
    }
}

static REGISTER: Once = Once::new();
const PLATE_CLASS: &str = "GlassworkPlate";

/// Creates a plate window. Must run on a thread that pumps messages (the
/// app's main thread).
pub fn create_plate(backdrop: Backdrop, tint_abgr: u32) -> Res<isize> {
    let class = wide(PLATE_CLASS);
    unsafe {
        let inst = GetModuleHandleW(PCWSTR::null()).map_err(|e| e.to_string())?;
        REGISTER.call_once(|| {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(plate_proc),
                hInstance: inst.into(),
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            };
            RegisterClassExW(&wc);
        });
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            pcwstr(&class),
            windows::core::w!(""),
            WS_POPUP,
            0,
            0,
            8,
            8,
            None,
            None,
            Some(inst.into()),
            None,
        )
        .map_err(|e| format!("plate: {e}"))?;
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        let id = h.0 as isize;
        set_backdrop(id, backdrop, tint_abgr)?;
        Ok(id)
    }
}

/// Moves a plate to a physical-pixel rectangle with rounded corners and
/// slots it directly beneath `above` in the z-order.
pub fn place_plate(
    plate: isize,
    above: isize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    visible: bool,
) {
    let hp = HWND(plate as *mut _);
    unsafe {
        if !visible || w <= 0 || h <= 0 {
            let _ = ShowWindow(hp, SW_HIDE);
            return;
        }
        let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius * 2, radius * 2);
        // The system owns the region after this call.
        SetWindowRgn(hp, Some(rgn), true);
        let _ = SetWindowPos(
            hp,
            Some(HWND(above as *mut _)),
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

pub fn destroy(hwnd: isize) {
    unsafe {
        let _ = DestroyWindow(HWND(hwnd as *mut _));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tint_packs_abgr() {
        assert_eq!(super::tint("#112233", 1.0), 0xFF33_2211);
        assert_eq!(super::tint("#ffffff", 0.0), 0x00FF_FFFF);
    }
}

/// Makes a window let the mouse through to whatever is below it, or take
/// the mouse again. Only the two click-through bits change, so the rest of
/// its style (tool window, no activate) and its visibility are untouched.
/// WS_EX_LAYERED goes with WS_EX_TRANSPARENT: a layered WebView2 window
/// has an empty redirection surface, so Windows would pass every click
/// through it even without WS_EX_TRANSPARENT.
pub fn set_click_through(hwnd: isize, on: bool) {
    let bits = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;
    let s = ex_style(hwnd);
    let s = if on { s | bits } else { s & !bits };
    if s != ex_style(hwnd) {
        set_ex_style(hwnd, s);
    }
}

/// Puts a window at the top of the always-on-top band without activating it.
pub fn raise_topmost(hwnd: isize) {
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd as *mut _),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

/// True if the window is in the always-on-top band.
pub fn is_topmost(hwnd: isize) -> bool {
    ex_style(hwnd) & WS_EX_TOPMOST.0 != 0
}

/// Overlay style the manager expects: a tool window (not in Alt+Tab or the
/// taskbar) and, when `no_activate`, never activated by clicks. Returns true
/// if anything had to be repaired.
pub fn ensure_overlay_style(hwnd: isize, no_activate: bool) -> bool {
    let s = ex_style(hwnd);
    let mut n = (s | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
    if no_activate {
        n |= WS_EX_NOACTIVATE.0;
    }
    if n != s {
        set_ex_style(hwnd, n);
        true
    } else {
        false
    }
}

/// Moves and sizes a window in physical pixels, without activating it or
/// changing its z-order.
pub fn move_window(hwnd: isize, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd as *mut _),
            None,
            x,
            y,
            w.max(1),
            h.max(1),
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

/// The DPI scale (1.0 = 96 DPI) of the monitor a window is on.
pub fn dpi_scale_of(hwnd: isize) -> f64 {
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(HWND(hwnd as *mut _)) };
    if dpi == 0 {
        1.0
    } else {
        dpi as f64 / 96.0
    }
}
