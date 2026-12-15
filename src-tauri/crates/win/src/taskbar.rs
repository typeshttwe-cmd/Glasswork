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
    KEEP_HIDDEN.store(hidden, Ordering::SeqCst);
    for h in bars() {
        unsafe {
            let _ = ShowWindow(h, if hidden { SW_HIDE } else { SW_SHOWNA });
        }
    }
}

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;

/// The taskbar window last seen by `explorer_restarted`.
static LAST_BAR: AtomicIsize = AtomicIsize::new(0);

/// True once after Explorer restarted: the new taskbar knows nothing of
/// auto-hide, hiding or reserved screen edges, so they must be set again.
pub fn explorer_restarted() -> bool {
    let now = unsafe {
        FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null())
            .map(|h| h.0 as isize)
            .unwrap_or(0)
    };
    if now == 0 {
        return false;
    }
    let before = LAST_BAR.swap(now, Ordering::SeqCst);
    before != 0 && before != now
}

type StartSink = Box<dyn Fn() + Send + Sync>;
static START_SINK: OnceLock<StartSink> = OnceLock::new();

/// Calls `f` whenever the Start menu (or Search, which shares its window)
/// comes to the front. Needs `watch`.
pub fn on_start_menu(f: impl Fn() + Send + Sync + 'static) {
    let _ = START_SINK.set(Box::new(f));
}

/// The Start menu or Search. On Windows 11 24H2 and later pressing Win
/// gives the focus to the search box inside Start, which belongs to
/// SearchHost.
fn is_start(h: windows::Win32::Foundation::HWND) -> bool {
    matches!(
        crate::wm::exe_of(h).as_str(),
        "startmenuexperiencehost.exe" | "searchhost.exe"
    )
}

/// True while Start or Search has the focus.
pub fn start_in_front() -> bool {
    is_start(unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() })
}

/// Closes Start or Search if one is open. While it is, Windows gives the
/// focus to no one else. Win closes it whatever is typed in it; Esc would
/// only clear the text first.
pub fn close_start() {
    if !start_in_front() {
        return;
    }
    crate::keyhook::tap_win();
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        if !start_in_front() {
            return;
        }
    }
}

/// Whether the taskbar should stay hidden (set by `set_bar_hidden`).
static KEEP_HIDDEN: AtomicBool = AtomicBool::new(false);
static WATCHING: AtomicBool = AtomicBool::new(false);

fn is_bar(h: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;
    let mut cls = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut cls) };
    let c = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
    c == "Shell_TrayWnd" || c == "Shell_SecondaryTrayWnd"
}

/// Hides every taskbar window that is showing, unless the Start menu,
/// search or another piece of shell UI is open (it needs the taskbar).
fn rehide() {
    use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, ShowWindow, SW_HIDE};
    if !KEEP_HIDDEN.load(Ordering::SeqCst) || crate::fullscreen::shell_ui_in_front() {
        return;
    }
    for h in bars() {
        unsafe {
            if IsWindowVisible(h).as_bool() {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }
}

unsafe extern "system" fn on_event(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    h: windows::Win32::Foundation::HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows::Win32::UI::WindowsAndMessaging::{
        EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, OBJID_WINDOW,
    };
    if event == EVENT_SYSTEM_FOREGROUND && is_start(h) {
        if let Some(f) = START_SINK.get() {
            f();
        }
    }
    if !KEEP_HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    if event == EVENT_OBJECT_SHOW {
        // Explorer shows the taskbar again when an app opens or asks for
        // attention: hide it before it is drawn.
        if id_object == OBJID_WINDOW.0 && id_child == 0 && is_bar(h) {
            rehide();
        }
    } else if event == EVENT_SYSTEM_FOREGROUND {
        // Start or search closed, or another window came forward.
        rehide();
    }
}

/// Keeps the taskbar hidden while `set_bar_hidden(true)` is in effect, by
/// reacting to Windows showing it instead of polling. Runs a small
/// message loop on its own thread for the life of the process; it never
/// changes anything while the taskbar is meant to be visible. Starting it
/// twice does nothing.
pub fn watch() {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| unsafe {
        use windows::Win32::UI::Accessibility::SetWinEventHook;
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, TranslateMessage, EVENT_OBJECT_SHOW,
            EVENT_SYSTEM_FOREGROUND, MSG, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
        };
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let a = SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_SHOW,
            None,
            Some(on_event),
            0,
            0,
            flags,
        );
        let b = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_event),
            0,
            0,
            flags,
        );
        if a.is_invalid() && b.is_invalid() {
            WATCHING.store(false, Ordering::SeqCst);
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}
