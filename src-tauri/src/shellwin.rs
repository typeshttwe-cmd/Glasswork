//! The environment shells' windows and switching between environments.
//!
//! - `shellbar`: a click-through overlay over the whole monitor that draws
//!   the environment's bar (Caelestia's side bar and screen frame,
//!   Serpantinum's top bar), its pop-outs, notifications and group tabs.
//!   The space the bar and frame cover is reserved like the taskbar's, so
//!   windows never sit under them.
//! - `shellpanel`: a focusable, transparent window over the monitor for the
//!   drawers that take typing or clicks anywhere: launcher, dashboard,
//!   side panel, clipboard, wallpapers, power menu, overview and the lock
//!   transition. It hides when it loses focus.

use crate::overlay::{ensure, monitor};
use crate::winmgr::place;
use crate::state::AppState;
use glasswork_core::environments;
use glasswork_win::appbar;
use parking_lot::Mutex;
use serde_json::json;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Counts every open and close, so a delayed close never hits a drawer
/// that was opened again in the meantime.
static TURN: AtomicU64 = AtomicU64::new(0);
/// The app window that had the keyboard before a drawer opened.
static BEFORE: AtomicIsize = AtomicIsize::new(0);
static OPEN: Mutex<String> = Mutex::new(String::new());
static RESERVED: Mutex<Option<((i32, i32, i32, i32), [i32; 4])>> = Mutex::new(None);

/// The monitor the shell lives on (the menu bar's choice, else primary).
fn shell_monitor(app: &AppHandle) -> Option<tauri::Monitor> {
    let s = app.state::<AppState>().settings.read().clone();
    monitor(app, s.menubar.monitor.max(-1))
}

/// Places (or hides) the bar overlay and reserves its edges.
pub fn layout(app: &AppHandle, covered: &dyn Fn(&tauri::Monitor) -> bool) {
    let s = app.state::<AppState>().live();
    let env = s.shell.environment.as_str();
    if env.is_empty() {
        release();
        crate::winmgr::set_visible(app, "shellbar", false);
        return;
    }
    let (Some(w), Some(m)) = (ensure(app, "shellbar"), shell_monitor(app)) else {
        return;
    };
    let sc = m.scale_factor();
    let (mx, my) = (m.position().x, m.position().y);
    let (mw, mh) = (m.size().width as i32, m.size().height as i32);
    let mon = (mx, my, mx + mw, my + mh);
    let px = |v: f64| (v * sc).round() as i32;
    let mode = &s.mode;
    let frame = if mode.frame { px(mode.frame_thickness) } else { 0 };
    let sizes = match env {
        "caelestia" => [px(mode.bar_size).max(frame), frame, frame, frame],
        _ => [0, px(mode.bar_size + if mode.bar_style == "modular" { 8.0 } else { 0.0 }), 0, 0],
    };
    if !crate::sandbox() {
        let mut r = RESERVED.lock();
        if *r != Some((mon, sizes)) {
            appbar::reserve_edges(mon, sizes);
            *r = Some((mon, sizes));
        }
    }
    place(&w, "shellbar", mx, my, mw, mh, sc);
    if covered(&m) {
        crate::winmgr::set_visible(app, "shellbar", false);
    } else {
        crate::winmgr::set_visible(app, "shellbar", true);
    }
    prewarm(app);
}

/// Builds the drawer window ahead of time, so the first Super press opens
/// the launcher as fast as every later one.
fn prewarm(app: &AppHandle) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if app.get_webview_window("shellpanel").is_some() || STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        ensure(&app, "shellpanel");
        STARTED.store(false, Ordering::SeqCst);
    });
}

/// The edges reserved right now (left, top, right, bottom, physical px).
pub fn reserved() -> Option<[i32; 4]> {
    RESERVED.lock().map(|(_, sizes)| sizes)
}

/// Explorer restarted and dropped every reservation: register again.
pub fn forget_reserved() {
    *RESERVED.lock() = None;
}

/// Gives the reserved edges back.
pub fn release() {
    let mut r = RESERVED.lock();
    if r.take().is_some() {
        appbar::release_edges();
    }
}

/// Opens a drawer ("launcher", "dashboard", "sidebar", "clipboard",
/// "wallpapers", "session", "overview", "lock"); the same one again
/// closes it.
pub fn open(app: &AppHandle, drawer: &str) {
    // Drawers without typing live in the bar overlay, so they never take
    // the focus from the app in use (Caelestia's drawers behave the same).
    if matches!(drawer, "dashboard" | "sidebar" | "session") {
        let _ = app.emit_to("shellbar", "shell-drawer", drawer);
        return;
    }
    let same = {
        let o = OPEN.lock();
        *o == drawer && crate::winmgr::panel_shown(app, "shellpanel")
    };
    if same {
        dismiss(app);
        return;
    }
    show(app, drawer);
}

/// Opens a typing drawer, or leaves it open.
pub fn show(app: &AppHandle, drawer: &str) {
    if app.state::<AppState>().settings.read().shell.windows_mode {
        return;
    }
    TURN.fetch_add(1, Ordering::SeqCst);
    let Some(w) = ensure(app, "shellpanel") else {
        *OPEN.lock() = drawer.to_string();
        return;
    };
    let Some(m) = shell_monitor(app) else { return };
    *OPEN.lock() = drawer.to_string();
    let sc = m.scale_factor();
    let (mx, my) = (m.position().x, m.position().y);
    let _ = w.set_position(tauri::PhysicalPosition::new(mx, my));
    let _ = w.set_size(tauri::PhysicalSize::new(m.size().width, m.size().height));
    let _ = sc;
    let _ = app.emit_to("shellpanel", "shell-open", json!({ "drawer": drawer }));
    glasswork_win::taskbar::close_start();
    let front = glasswork_win::wm::foreground();
    // From one drawer to the next, the app behind them stays the same.
    if w.hwnd().is_ok_and(|h| h.0 as isize != front) {
        BEFORE.store(front, Ordering::SeqCst);
    }
    let _ = w.show();
    if let Ok(h) = w.hwnd() {
        let h = h.0 as isize;
        glasswork_win::glass::set_tool_window(h);
        if !glasswork_win::winlist::focus_own(h) {
            log::warn!("{drawer}: Windows refused the keyboard focus");
            let _ = w.set_focus();
        }
        let _ = app.emit_to("shellpanel", "shell-shown", ());
    }
}

/// Closes the drawer with its animation. The page asks for the real close
/// when that ends; if it does not answer, the window is closed anyway.
fn dismiss(app: &AppHandle) {
    OPEN.lock().clear();
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = app.emit_to("shellpanel", "shell-closing", ());
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(450));
        if TURN.load(Ordering::SeqCst) == turn && crate::winmgr::panel_shown(&app, "shellpanel") {
            close(&app);
        }
    });
}

pub fn close(app: &AppHandle) {
    TURN.fetch_add(1, Ordering::SeqCst);
    OPEN.lock().clear();
    if let Some(w) = app.get_webview_window("shellpanel") {
        let _ = app.emit_to("shellpanel", "shell-close", ());
        let had_focus = w.is_focused().unwrap_or(false);
        let _ = w.hide();
        // The keyboard goes back to the app it came from, unless something
        // else (an app just launched) has taken it by now.
        let before = BEFORE.swap(0, Ordering::SeqCst);
        let app_window = glasswork_win::wm::describe(before);
        if had_focus && app_window.is_some_and(|w| !w.other_desktop && !w.minimized) {
            glasswork_win::winlist::activate(before, false);
        }
    }
}

/// The drawer to show when the panel window first loads.
pub fn current() -> String {
    OPEN.lock().clone()
}

/// Locks the PC; the shells play their lock transition first.
pub fn lock(app: &AppHandle) {
    let env = app.state::<AppState>().live().shell.environment;
    if env.is_empty() {
        lock_now();
    } else {
        open(app, "lock");
    }
}

fn lock_now() {
    if crate::sandbox() {
        log::info!("lock: skipped in sandbox mode");
        return;
    }
    unsafe {
        let _ = windows::Win32::System::Shutdown::LockWorkStation();
    }
}

// ------------------------------------------------------------- commands

#[tauri::command]
pub fn shell_open(app: AppHandle, drawer: String) {
    open(&app, &drawer);
}

#[tauri::command]
pub fn shell_close(app: AppHandle) {
    close(&app);
}

#[tauri::command]
pub fn shell_current() -> String {
    current()
}

#[tauri::command]
pub fn shell_lock_now(app: AppHandle) {
    close(&app);
    lock_now();
}

/// Switches the desktop environment. The shells fade out first; running
/// apps are never touched (only Glasswork's own windows change).
#[tauri::command]
pub async fn environment_set(app: AppHandle, env: String) -> Result<glasswork_core::settings::Settings, String> {
    if !environments::ENVIRONMENTS.contains(&env.as_str()) {
        return Err("Unknown environment".into());
    }
    crate::modes::switch_to(&app, &env)
}

/// Forgets an environment's own settings (it starts fresh next time).
#[tauri::command]
pub fn environment_reset(app: AppHandle, env: String) -> Result<glasswork_core::settings::Settings, String> {
    let mut s = app.state::<AppState>().settings.read().clone();
    environments::reset(&mut s, &env);
    crate::apply::apply(&app, s)
}

/// Images for the wallpaper picker: Pictures\Wallpapers, Pictures and the
/// wallpapers that ship with Windows (two folder levels deep, at most 240).
#[tauri::command(async)]
pub fn wallpapers_list() -> Vec<String> {
    let mut roots = Vec::new();
    if let Ok(home) = std::env::var("USERPROFILE") {
        let p = std::path::Path::new(&home).join("Pictures");
        roots.push(p.join("Wallpapers"));
        roots.push(p);
    }
    roots.push(std::path::PathBuf::from(r"C:\Windows\Web\Wallpaper"));
    let mut out: Vec<String> = Vec::new();
    fn walk(dir: &std::path::Path, depth: u32, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            if out.len() >= 240 {
                return;
            }
            let p = e.path();
            if p.is_dir() {
                if depth > 0 {
                    walk(&p, depth - 1, out);
                }
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp"))
            {
                let s = p.to_string_lossy().to_string();
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
    }
    for r in roots {
        walk(&r, 1, &mut out);
    }
    out
}
