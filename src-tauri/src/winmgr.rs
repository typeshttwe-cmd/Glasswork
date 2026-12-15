//! The window manager: one owner for the state of every overlay window
//! (island, Dock, menu bar, widgets).
//!
//! Rules, each learned from a 1.0.x bug (see docs/ARCHITECTURE.md):
//! - Overlays are shown, hidden, moved, made click-through and z-ordered
//!   only here, with immediate Win32 calls. Tao's own flag setters are never
//!   used after creation: they re-apply the whole style from Tao's record
//!   and hid windows Tao had not shown itself.
//! - The manager keeps the *desired* state; `reconcile` compares it with
//!   what Windows reports and corrects drift (visibility, always-on-top,
//!   tool-window style, click-through). Nothing can stay stuck.
//! - Click-through toggles WS_EX_LAYERED and WS_EX_TRANSPARENT together.
//! - Overlays never take focus; panels (Spotlight, Control Center,
//!   Launchpad, Notification Center) do, and hide when they lose it.

use crate::state::AppState;
use glasswork_core::Settings;
use glasswork_win as win;
use glasswork_win::glass;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

/// Every overlay, bottom of the z-order first.
pub const OVERLAYS: [&str; 5] = ["widgets", "menubar", "dock", "shellbar", "island"];

/// Where an overlay lives in the z-order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Band {
    /// Just above the wallpaper, below every app window.
    Desktop,
    /// Always on top of normal windows.
    Top,
}

pub fn band(label: &str) -> Band {
    if label == "widgets" {
        Band::Desktop
    } else {
        Band::Top
    }
}

/// Overlays that must never be activated by a click.
fn no_activate(label: &str) -> bool {
    label != "widgets"
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Geom {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
    /// The visibility the manager last set (and wants).
    pub visible: bool,
}

pub static GEOM: LazyLock<Mutex<HashMap<String, Geom>>> = LazyLock::new(Default::default);
/// Overlays the pointer is over right now (they take the mouse).
static INSIDE: LazyLock<Mutex<HashMap<&'static str, bool>>> = LazyLock::new(Default::default);

pub fn hwnd(w: &WebviewWindow) -> Option<isize> {
    w.hwnd().ok().map(|h| h.0 as isize)
}

fn hwnd_of(app: &AppHandle, label: &str) -> Option<isize> {
    app.get_webview_window(label).and_then(|w| hwnd(&w))
}

/// Gives a freshly created overlay its style: tool window, click-through,
/// and (except widgets) never activated.
pub fn adopt(w: &WebviewWindow, label: &str) {
    if let Some(h) = hwnd(w) {
        glass::ensure_overlay_style(h, no_activate(label));
        glass::set_rounded(h, false);
        glass::set_click_through(h, true);
    }
}

/// Moves and sizes an overlay (physical pixels) and records its geometry.
pub fn place(w: &WebviewWindow, label: &str, x: i32, y: i32, width: i32, height: i32, scale: f64) {
    if let Some(h) = hwnd(w) {
        glass::move_window(h, x, y, width, height);
    }
    let mut geom = GEOM.lock();
    let visible = geom.get(label).map(|g| g.visible).unwrap_or(false);
    geom.insert(
        label.into(),
        Geom {
            x,
            y,
            w: width,
            h: height,
            scale,
            visible,
        },
    );
}

/// Shows or hides an overlay, at once and without activating it.
pub fn set_visible(app: &AppHandle, label: &str, visible: bool) {
    if let Some(h) = hwnd_of(app, label) {
        if visible {
            glass::show_no_activate(h);
            match band(label) {
                Band::Desktop => glass::send_to_bottom(h),
                Band::Top => glass::raise_topmost(h),
            }
            // The island floats over the menu bar's center.
            if label == "menubar" {
                if let Some(i) = hwnd_of(app, "island") {
                    if glass::is_shown(i) {
                        glass::raise_topmost(i);
                    }
                }
            }
        } else {
            glass::hide_now(h);
            // A hidden window cannot be under the pointer.
            INSIDE.lock().insert(static_label(label), false);
            glass::set_click_through(h, true);
        }
    }
    if let Some(g) = GEOM.lock().get_mut(label) {
        g.visible = visible;
    }
    // Hidden pages pause their animations and timers.
    let _ = app.emit_to(label, "overlay-visible", visible);
    if label == "dock" {
        crate::overlay::dock_visibility_changed(app, visible);
    }
}

fn static_label(label: &str) -> &'static str {
    OVERLAYS
        .iter()
        .copied()
        .find(|l| *l == label)
        .unwrap_or("widgets")
}

/// True when a panel window exists and is shown.
pub fn panel_shown(app: &AppHandle, label: &str) -> bool {
    app.get_webview_window(label)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

pub fn is_visible(label: &str) -> bool {
    GEOM.lock().get(label).map(|g| g.visible).unwrap_or(false)
}

// ------------------------------------------------------------- desired state

fn enabled(s: &Settings, label: &str) -> bool {
    match label {
        "island" => s.island.enabled,
        "dock" => s.dock.enabled,
        "menubar" => s.menubar.enabled,
        "shellbar" => !s.shell.environment.is_empty(),
        _ => s.widgets.enabled,
    }
}

static LAST_STYLE_CHECK: LazyLock<Mutex<Instant>> = LazyLock::new(|| Mutex::new(Instant::now()));
static WALL_PAUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Brings every overlay in line with what it should be right now. Called
/// several times a second from the service loop; cheap when nothing changed.
pub fn reconcile(app: &AppHandle, s: &Settings) {
    let any_fs = win::fullscreen::fullscreen_monitor();
    let fs = if s.performance.hide_on_fullscreen {
        any_fs
    } else {
        None
    };
    // A maximized window hides the desktop (widgets, wallpaper) on its monitor.
    let maxed = win::fullscreen::foreground_maximized();
    // A window Glasswork itself made fullscreen (Win+F) is not a game: its
    // shortcuts keep working, or there would be no way back.
    let game = any_fs.is_some() && !win::fullscreen::made(win::wm::foreground());
    crate::shortcuts::set_fullscreen(app, game);
    win::keyhook::check();

    // The animated wallpaper stops decoding while it cannot be seen.
    if s.wallpaper.mode == glasswork_core::settings::WallpaperMode::Animated {
        let pause = any_fs.is_some() || (s.wallpaper.pause_when_covered && maxed.is_some());
        if WALL_PAUSED.swap(pause, Ordering::Relaxed) != pause {
            let _ = app.emit_to("wallpaper", "wallpaper-pause", pause);
        }
    }

    let launchpad_open = app
        .state::<AppState>()
        .launchpad_open
        .load(Ordering::Relaxed);
    let mut changes: Vec<(&str, bool)> = Vec::new();
    for label in OVERLAYS {
        let g = GEOM.lock().get(label).copied();
        let Some(g) = g else { continue };
        let Some(h) = hwnd_of(app, label) else {
            continue;
        };
        let (cx, cy) = (g.x + g.w / 2, g.y + g.h / 2);
        let within = |r: windows::Win32::Foundation::RECT| {
            cx >= r.left && cx < r.right && cy >= r.top && cy < r.bottom
        };
        let mut cover = fs.map(within).unwrap_or(false);
        if label == "widgets" {
            cover = cover || maxed.map(within).unwrap_or(false);
        }
        // Launchpad covers the screen; the island stays (it is above it).
        if launchpad_open && label != "island" && label != "widgets" {
            cover = true;
        }
        let want = enabled(s, label) && !cover;
        if glass::is_shown(h) != want || g.visible != want {
            changes.push((label, want));
        }
    }
    // No lock is held here: showing a window waits on the main thread.
    for (label, want) in changes {
        set_visible(app, label, want);
    }

    // The widgets belong to the desktop: below every app window, unless one
    // is being used (a text field in a widget has the focus).
    if is_visible("widgets") {
        if let Some(h) = hwnd_of(app, "widgets") {
            if win::wm::foreground() != h && win::wm::covers_a_window(h) {
                glass::send_to_bottom(h);
            }
        }
    }

    // About once a second: repair style and z-order drift caused by other
    // programs (or Tao), and click-through left on/off by a missed event.
    let due = {
        let mut last = LAST_STYLE_CHECK.lock();
        if last.elapsed() >= Duration::from_millis(900) {
            *last = Instant::now();
            true
        } else {
            false
        }
    };
    if due {
        if !crate::sandbox() && win::taskbar::explorer_restarted() {
            crate::modes::explorer_restarted(app);
        }
        let inside = INSIDE.lock().clone();
        for label in OVERLAYS {
            let Some(h) = hwnd_of(app, label) else {
                continue;
            };
            if !is_visible(label) {
                continue;
            }
            if glass::ensure_overlay_style(h, no_activate(label)) {
                log::warn!("{label}: window style repaired");
            }
            if band(label) == Band::Top && !glass::is_topmost(h) {
                log::warn!("{label}: lost always-on-top, restored");
                glass::raise_topmost(h);
            }
            if !inside.get(label).copied().unwrap_or(false) {
                glass::set_click_through(h, true);
            }
        }
        crate::overlay::hide_forgotten_panels(app);
        if s.dock.enabled {
            crate::overlay::repair_plate(app);
        }
    }

    // Explorer re-shows the taskbar now and then (Start, display changes);
    // hide it again while the Dock replaces it.
    if !crate::sandbox()
        && crate::apply::taskbar_hidden_by(s)
        && win::taskbar::bar_shown()
        && !win::fullscreen::shell_ui_in_front()
    {
        win::taskbar::set_bar_hidden(true);
    }
}

// ------------------------------------------------------------- hit testing

/// Runs for the life of the app: makes each overlay take the mouse only
/// while the pointer is over one of the regions its page reported.
pub fn spawn_hit_test(app: AppHandle) {
    std::thread::Builder::new()
        .name("hit-test".into())
        .spawn(move || {
            let mut last_cursor = (i32::MIN, i32::MIN);
            let mut idle = 0u32;
            loop {
                let state = app.state::<AppState>();
                if state.quitting.load(Ordering::Relaxed) {
                    break;
                }
                let cur = glass::cursor();
                let moved = cur != last_cursor;
                last_cursor = cur;
                idle = if moved { 0 } else { idle.saturating_add(1) };
                // Re-evaluate on movement, and every ~250 ms regardless (regions change).
                if moved || idle.is_multiple_of(15) {
                    let buttons = glass::mouse_buttons_down();
                    let geoms = GEOM.lock().clone();
                    let regions = state.hit_regions.lock().clone();
                    for label in OVERLAYS {
                        let Some(g) = geoms.get(label) else { continue };
                        let was = INSIDE.lock().get(label).copied().unwrap_or(false);
                        let mut hit = false;
                        if g.visible && g.scale > 0.0 {
                            let lx = (cur.0 - g.x) as f64 / g.scale;
                            let ly = (cur.1 - g.y) as f64 / g.scale;
                            if let Some(rs) = regions.get(label) {
                                hit = rs.iter().any(|r| {
                                    lx >= r.x && lx < r.x + r.w && ly >= r.y && ly < r.y + r.h
                                });
                            }
                        }
                        // Keep capture during a drag that started inside.
                        if was && buttons && g.visible {
                            hit = true;
                        }
                        if hit != was {
                            INSIDE.lock().insert(label, hit);
                            if let Some(h) = hwnd_of(&app, label) {
                                glass::set_click_through(h, !hit);
                            }
                            let _ = app.emit_to(label, "hover", hit);
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(if idle > 120 { 50 } else { 16 }));
            }
        })
        .ok();
}

// ---------------------------------------------------------------- watchdog

/// `glasswork --watchdog <pid>`: a tiny second process that waits for the
/// main process to exit. If it exits without cleaning up (crash, killed
/// from Task Manager), the watchdog puts back the taskbar and anything
/// else the restore journal still lists. Runs before Tauri starts.
pub fn run_watchdog(pid: u32, data_dir: &std::path::Path) {
    win::process::wait_for_exit(pid);
    let path = data_dir.join("restore.json");
    let journal = AppState::load_journal(&path);
    let mut changed = false;
    if let Some(orig) = journal.taskbar_autohide {
        win::taskbar::set_autohide(orig);
        changed = true;
    }
    if !win::taskbar::bar_shown() {
        win::taskbar::set_bar_hidden(false);
        changed = true;
    }
    // Windows the special workspace kept minimized come back.
    for &h in &journal.hidden_windows {
        win::wm::show(h);
        changed = true;
    }
    if changed {
        let mut j = journal;
        j.taskbar_autohide = None;
        j.hidden_windows.clear();
        if let Ok(text) = serde_json::to_string_pretty(&j) {
            let _ = std::fs::write(&path, text);
        }
    }
}

/// Starts the watchdog for this process.
pub fn spawn_watchdog() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--watchdog").arg(std::process::id().to_string());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW | DETACHED_PROCESS
        cmd.creation_flags(0x0800_0000 | 0x0000_0008);
    }
    if let Err(e) = cmd.spawn() {
        log::warn!("watchdog: {e}");
    }
}
