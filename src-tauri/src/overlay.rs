//! Window orchestration: creating the overlay windows (island, dock, widgets)
//! and panels (Spotlight, Control Center, dashboard), placing them on the
//! right monitor at the right DPI, the glass backdrops, and the hit-testing
//! loop that makes transparent parts of overlays click-through.

use crate::state::{AppState, Rect};
use crate::winmgr::place;
pub use crate::winmgr::{hwnd, set_visible, GEOM, OVERLAYS};
use glasswork_core::settings::{BlurLevel, DockPosition, ThemeMode};
use glasswork_core::Settings;
use glasswork_win::glass::{self, Backdrop};
use parking_lot::Mutex;
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

/// Island window size in CSS px (room for the largest expanded state).
const ISLAND_W: f64 = 600.0;
const ISLAND_H: f64 = 280.0;

/// The last rectangle and radius the Dock page reported for its plate, so
/// the plate can be put back when the Dock reappears without a round trip
/// through the page.
/// The menu bar window while it holds an AppBar reservation (0 = none).
static MENUBAR_APPBAR: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Gives back the menu bar's reserved strip, if it holds one.
pub fn release_menubar() {
    let h = MENUBAR_APPBAR.swap(0, Ordering::Relaxed);
    if h != 0 {
        glasswork_win::appbar::release(h);
    }
}

static LAST_PLATE: LazyLock<Mutex<Option<(Rect, f64)>>> = LazyLock::new(Default::default);
/// Where the Dock last was on screen while shown (left, top, right,
/// bottom, physical pixels); kept while it is hidden, for smart hide.
pub static DOCK_ZONE: LazyLock<Mutex<Option<(i32, i32, i32, i32)>>> =
    LazyLock::new(Default::default);

/// Same args for every webview: they share one WebView2 environment, which
/// requires identical arguments.
fn browser_args(gpu: bool) -> String {
    let mut a = String::from(
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion --autoplay-policy=no-user-gesture-required",
    );
    if gpu {
        a.push_str(" --enable-gpu-rasterization --enable-zero-copy");
    } else {
        a.push_str(" --disable-gpu");
    }
    if cfg!(debug_assertions) {
        a.push_str(" --remote-debugging-port=9333");
    }
    a
}

pub fn effective_dark(s: &Settings) -> bool {
    match s.appearance.theme {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => glasswork_win::theme::apps_dark(),
    }
}

fn backdrop_for(s: &Settings) -> Backdrop {
    if s.performance.low_power {
        return Backdrop::Tint;
    }
    match s.appearance.blur {
        BlurLevel::Off => Backdrop::Tint,
        BlurLevel::Light => Backdrop::Blur,
        BlurLevel::Strong => Backdrop::Acrylic,
    }
}

/// The DWM tint for panels: light or dark glass at the user's opacity.
fn panel_tint(s: &Settings) -> u32 {
    let dark = effective_dark(s);
    let base = if dark { "#1c1c20" } else { "#f4f5f8" };
    let mut alpha = 0.18 + s.appearance.glass_opacity * 0.62;
    if backdrop_for(s) == Backdrop::Tint {
        alpha = alpha.max(0.9);
    }
    glass::tint(base, alpha)
}

pub fn dock_tint(s: &Settings) -> u32 {
    use glasswork_core::settings::DockTheme::*;
    let dark = effective_dark(s);
    let o = s.dock.opacity;
    let (c, a) = match s.dock.theme {
        Glass => (if dark { "#26262b" } else { "#f2f3f7" }, 0.10 + o * 0.55),
        Dark => ("#1c1c1e", 0.30 + o * 0.6),
        Light => ("#f5f5f7", 0.30 + o * 0.6),
        Clear => (if dark { "#000000" } else { "#ffffff" }, 0.02 + o * 0.25),
        Graphite => ("#3a3a3c", 0.35 + o * 0.55),
    };
    // Without blur the tint is all there is, and it follows the opacity
    // slider as is (icons stay readable on their own; forcing it opaque
    // turned the Clear style black).
    glass::tint(c, a)
}

/// Glass for panels (Spotlight, Control Center, Launchpad, Notification
/// Center, dashboard). The page paints the tint itself (a DWM tint does not
/// render under a WebView2 page); Windows only adds the blur behind it, using
/// the system acrylic backdrop, which does render under WebView2.
pub fn apply_panel_glass(w: &WebviewWindow, s: &Settings) {
    use tauri::window::{Effect, EffectsBuilder};
    let blur = backdrop_for(s) != Backdrop::Tint;
    if blur {
        let _ = w.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).build());
    } else {
        let _ = w.set_effects(None);
    }
    if let Some(h) = hwnd(w) {
        glass::set_rounded(h, true);
    }
    let _ = panel_tint;
}

/// Picks a monitor: index into the list, or primary for -1 / missing.
pub fn monitor(app: &AppHandle, index: i32) -> Option<Monitor> {
    let all = app.available_monitors().ok()?;
    if index >= 0 {
        if let Some(m) = all.get(index as usize) {
            return Some(m.clone());
        }
    }
    app.primary_monitor()
        .ok()
        .flatten()
        .or_else(|| all.into_iter().next())
}

/// The monitor under the cursor (for panels that open "where you are").
pub fn cursor_monitor(app: &AppHandle) -> Option<Monitor> {
    let (x, y) = glass::cursor();
    app.monitor_from_point(x as f64, y as f64)
        .ok()
        .flatten()
        .or_else(|| monitor(app, -1))
}

fn url_for(label: &str) -> WebviewUrl {
    WebviewUrl::App(format!("{label}.html").into())
}

/// Creates a window if it does not exist yet. Overlays are transparent,
/// undecorated and hidden until placed.
/// The event-loop thread, once the loop is running (set after setup).
static LOOP_THREAD: std::sync::OnceLock<std::thread::ThreadId> = std::sync::OnceLock::new();

/// Called at the end of setup: from now on, windows are never built on
/// this thread.
pub fn mark_event_loop_thread() {
    let _ = LOOP_THREAD.set(std::thread::current().id());
}

fn on_event_loop() -> bool {
    LOOP_THREAD.get() == Some(&std::thread::current().id())
}

/// Returns the window, creating it if needed.
///
/// Building a webview window waits for the event loop, so doing it on the
/// event-loop thread (synchronous commands, shortcut and tray handlers)
/// deadlocks the whole app. There, the window is built on a worker thread
/// and the request is finished once it exists: overlays are laid out,
/// panels are shown. The caller gets None and does nothing more.
pub fn ensure(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(label) {
        return Some(w);
    }
    if on_event_loop() {
        let a = app.clone();
        let l = label.to_string();
        std::thread::spawn(move || {
            if build(&a, &l).is_none() {
                return;
            }
            match l.as_str() {
                "launchpad" => show_launchpad(&a),
                "notifications" => show_notifications(&a),
                "stage" => show_stage(&a),
                "spotlight" => show_spotlight(&a),
                "control" => show_control(&a),
                "dashboard" => show_dashboard(&a, None),
                "shellpanel" => {
                    let d = crate::shellwin::current();
                    if !d.is_empty() {
                        crate::shellwin::open(&a, &d);
                    }
                }
                _ => {
                    let a2 = a.clone();
                    let _ = a.run_on_main_thread(move || layout(&a2));
                }
            }
        });
        return None;
    }
    build(app, label)
}

fn build(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(label) {
        return Some(w);
    }
    let s = app.state::<AppState>().settings.read().clone();
    let state = app.state::<AppState>();
    let mut b = WebviewWindowBuilder::new(app, label, url_for(label))
        .title(match label {
            "dashboard" => "Glasswork",
            "spotlight" => "Spotlight",
            "control" => "Control Center",
            "notifications" => "Notification Center",
            "launchpad" => "Launchpad",
            "stage" => "Stage Manager",
            "menubar" => "Menu Bar",
            "shellbar" => "Glasswork Shell",
            "shellpanel" => "Glasswork Panels",
            other => other,
        })
        .visible(false)
        // Creating a hidden window must not take focus from the app in use.
        .focused(label == "dashboard")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .data_directory(state.cache_dir.join("webview"))
        .additional_browser_args(&browser_args(s.performance.gpu_acceleration))
        .inner_size(400.0, 300.0);
    b = match label {
        "island" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .focusable(false)
            .disable_drag_drop_handler(),
        "dock" => b.always_on_top(true).skip_taskbar(true).focusable(false),
        "widgets" => b.always_on_bottom(true).skip_taskbar(true),
        "spotlight" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .disable_drag_drop_handler(),
        "control" | "notifications" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .disable_drag_drop_handler(),
        "launchpad" | "stage" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .disable_drag_drop_handler(),
        "menubar" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .focusable(false)
            .disable_drag_drop_handler(),
        "shellbar" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .focusable(false)
            .disable_drag_drop_handler(),
        "shellpanel" => b
            .always_on_top(true)
            .skip_taskbar(true)
            .disable_drag_drop_handler(),
        "wallpaper" => b
            .skip_taskbar(true)
            .focusable(false)
            .disable_drag_drop_handler(),
        "dashboard" => b
            .resizable(true)
            .inner_size(1140.0, 760.0)
            .min_inner_size(900.0, 600.0)
            .center()
            .disable_drag_drop_handler(),
        _ => b,
    };
    let w = match b.build() {
        Ok(w) => w,
        Err(e) => {
            log::error!("window {label}: {e}");
            return None;
        }
    };
    if let Some(h) = hwnd(&w) {
        match label {
            // Overlays: click-through until the pointer is over a region
            // their page reported; owned by the window manager from here on.
            "island" | "dock" | "widgets" | "menubar" | "wallpaper" | "shellbar" => {
                crate::winmgr::adopt(&w, label)
            }
            "spotlight" | "control" | "notifications" | "launchpad" | "stage" => {
                glass::set_tool_window(h);
                apply_panel_glass(&w, &s);
            }
            "dashboard" => {
                apply_panel_glass(&w, &s);
            }
            "shellpanel" => glass::set_tool_window(h),
            _ => {}
        }
    }
    if label == "dashboard" {
        let _ = w.set_shadow(true);
    }
    Some(w)
}

/// Thickness of the dock window across its edge, in CSS px.
fn dock_thickness(s: &Settings) -> f64 {
    let mag = if s.dock.magnification {
        s.dock.magnify_scale
    } else {
        1.0
    };
    // Headroom for magnified icons, labels and the context menu above.
    (s.dock.icon_size * mag + s.dock.margin + 64.0 + 300.0).ceil()
}

/// Places every enabled overlay on its monitor and shows it.
pub fn layout(app: &AppHandle) {
    let s = app.state::<AppState>().live();
    // Never pop up over a fullscreen app or game: overlays on that monitor
    // start hidden, and the fullscreen guard shows them when it ends.
    let fs = if s.performance.hide_on_fullscreen {
        glasswork_win::fullscreen::fullscreen_monitor()
    } else {
        None
    };
    let covered = |m: &Monitor| {
        fs.map(|r| {
            let x = m.position().x + m.size().width as i32 / 2;
            let y = m.position().y + m.size().height as i32 / 2;
            x >= r.left && x < r.right && y >= r.top && y < r.bottom
        })
        .unwrap_or(false)
    };
    // The fullscreen guard shows it again once the fullscreen app ends.
    let defer = |label: &str| set_visible(app, label, false);

    // Menu bar: across the top of the island's monitor (or its own).
    if s.menubar.enabled {
        let mon = if s.menubar.monitor >= 0 {
            s.menubar.monitor
        } else {
            s.island.monitor
        };
        if let (Some(w), Some(m)) = (ensure(app, "menubar"), monitor(app, mon)) {
            let sc = m.scale_factor();
            let (mx, my) = (m.position().x, m.position().y);
            let mw = m.size().width as i32;
            // The styled bars float inside a taller strip (Caelestia's pill
            // keeps a margin all round; Serpantinum's segments are taller).
            let logical = match s.appearance.style.as_str() {
                "caelestia" => s.menubar.height.max(30.0) + 14.0,
                "serpantinum" => s.menubar.height.max(30.0) + 6.0,
                _ => s.menubar.height,
            };
            let h = (logical * sc).round() as i32;
            let mut rect = (mx, my, mx + mw, my + h);
            if let Some(hw) = hwnd(&w) {
                if s.menubar.reserve_space && !crate::sandbox() {
                    rect = glasswork_win::appbar::reserve_top(
                        hw,
                        (mx, my, mx + mw, my + m.size().height as i32),
                        h,
                    );
                    MENUBAR_APPBAR.store(hw, Ordering::Relaxed);
                } else {
                    release_menubar();
                }
            }
            place(
                &w,
                "menubar",
                rect.0,
                rect.1,
                rect.2 - rect.0,
                (rect.3 - rect.1).max(h),
                sc,
            );
            if covered(&m) {
                defer("menubar");
            } else {
                set_visible(app, "menubar", true);
            }
        }
    } else {
        release_menubar();
        set_visible(app, "menubar", false);
    }

    // Island: top center.
    if s.island.enabled {
        if let (Some(w), Some(m)) = (ensure(app, "island"), monitor(app, s.island.monitor)) {
            let sc = m.scale_factor();
            let (mw, mx, my) = (m.size().width as i32, m.position().x, m.position().y);
            let width = (ISLAND_W * sc) as i32;
            let height = (ISLAND_H * sc) as i32;
            place(&w, "island", mx + (mw - width) / 2, my, width, height, sc);
            if covered(&m) {
                defer("island");
            } else {
                set_visible(app, "island", true);
            }
        }
    } else {
        set_visible(app, "island", false);
    }

    // Dock: along the chosen edge, full length (magnification can widen it).
    if s.dock.enabled {
        if let (Some(w), Some(m)) = (ensure(app, "dock"), monitor(app, s.dock.monitor)) {
            let sc = m.scale_factor();
            // The work area: above a visible taskbar, the full edge when it auto-hides.
            let wa = m.work_area();
            let (mx, my) = (wa.position.x, wa.position.y);
            let (mw, mh) = (wa.size.width as i32, wa.size.height as i32);
            let t = (dock_thickness(&s) * sc) as i32;
            match s.dock.position {
                DockPosition::Bottom => place(&w, "dock", mx, my + mh - t, mw, t, sc),
                DockPosition::Left => place(&w, "dock", mx, my, t, mh, sc),
                DockPosition::Right => place(&w, "dock", mx + mw - t, my, t, mh, sc),
            }
            ensure_plate(app);
            if covered(&m) {
                defer("dock");
            } else {
                set_visible(app, "dock", true);
            }
        }
    } else {
        set_visible(app, "dock", false);
    }

    // Widgets: the whole monitor, pinned to the bottom of the z-order.
    if s.widgets.enabled {
        if let (Some(w), Some(m)) = (ensure(app, "widgets"), monitor(app, s.widgets.monitor)) {
            let sc = m.scale_factor();
            place(
                &w,
                "widgets",
                m.position().x,
                m.position().y,
                m.size().width as i32,
                m.size().height as i32,
                sc,
            );
            if covered(&m) {
                defer("widgets");
            } else {
                set_visible(app, "widgets", true);
            }
        }
    } else {
        set_visible(app, "widgets", false);
    }

    // The environment shell (Caelestia / Serpantinum bars and frame).
    crate::shellwin::layout(app, &covered);
}

// ------------------------------------------------------------------ plates

pub fn ensure_plate(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dock_plate.lock().is_some() {
        refresh_plate_style(app);
        return;
    }
    let s = state.settings.read().clone();
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = app2.state::<AppState>();
        let mut slot = state.dock_plate.lock();
        if slot.is_none() {
            match glass::create_plate(backdrop_for(&s), dock_tint(&s)) {
                Ok(h) => *slot = Some(h),
                Err(e) => log::error!("plate: {e}"),
            }
        }
    });
}

pub fn refresh_plate_style(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings.read().clone();
    let plate = *state.dock_plate.lock();
    if let Some(p) = plate {
        let _ = glass::set_backdrop(p, backdrop_for(&s), dock_tint(&s));
    }
}

pub fn hide_plate(app: &AppHandle) {
    let state = app.state::<AppState>();
    let plate = *state.dock_plate.lock();
    if let Some(p) = plate {
        glass::place_plate(p, 0, 0, 0, 0, 0, 0, false);
    }
}

/// Positions the dock's glass plate under the CSS rectangle `r` of the dock
/// window. The plate is inset by one pixel so the web layer's anti-aliased
/// border covers its (aliased) region edge.
pub fn place_dock_plate(app: &AppHandle, r: Option<Rect>, radius: f64) {
    *LAST_PLATE.lock() = r.map(|r| (r, radius));
    let state = app.state::<AppState>();
    let Some(plate) = *state.dock_plate.lock() else {
        return;
    };
    let g = GEOM.lock().get("dock").copied();
    let (Some(g), Some(r)) = (g, r) else {
        glass::place_plate(plate, 0, 0, 0, 0, 0, 0, false);
        return;
    };
    let Some(dock) = app.get_webview_window("dock").and_then(|w| hwnd(&w)) else {
        return;
    };
    if !g.visible || r.w < 2.0 || r.h < 2.0 {
        glass::place_plate(plate, 0, 0, 0, 0, 0, 0, false);
        return;
    }
    let sc = g.scale;
    let x = g.x + ((r.x + 1.0) * sc).round() as i32;
    let y = g.y + ((r.y + 1.0) * sc).round() as i32;
    let w = ((r.w - 2.0) * sc).round() as i32;
    let h = ((r.h - 2.0) * sc).round() as i32;
    *DOCK_ZONE.lock() = Some((x, y, x + w, y + h));
    glass::place_plate(
        plate,
        dock,
        x,
        y,
        w,
        h,
        ((radius - 1.0) * sc).round() as i32,
        true,
    );
}

// ------------------------------------------------------------------ panels

/// Shows Spotlight centered near the top of the monitor under the cursor.
pub fn show_spotlight(app: &AppHandle) {
    let Some(w) = ensure(app, "spotlight") else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    if let Some(m) = cursor_monitor(app) {
        let sc = m.scale_factor();
        let width = (720.0 * sc) as i32;
        let x = m.position().x + (m.size().width as i32 - width) / 2;
        let y = m.position().y + (m.size().height as f64 * 0.2) as i32;
        let _ = w.set_position(PhysicalPosition::new(x, y));
        let _ = w.set_size(PhysicalSize::new(width as u32, (68.0 * sc) as u32));
    }
    let _ = app.emit_to("spotlight", "spotlight-open", ());
    present_panel(&w);
}

/// Shows the Control Center in the top-right corner of the monitor under
/// the cursor.
pub fn show_control(app: &AppHandle) {
    let Some(w) = ensure(app, "control") else {
        return;
    };
    let state = app.state::<AppState>();
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        state.control_visible.store(false, Ordering::Relaxed);
        return;
    }
    if let Some(m) = cursor_monitor(app) {
        let sc = m.scale_factor();
        let wa = m.work_area();
        let width = (356.0 * sc) as i32;
        let x = wa.position.x + wa.size.width as i32 - width - (12.0 * sc) as i32;
        let y = wa.position.y + (12.0 * sc) as i32;
        let _ = w.set_position(PhysicalPosition::new(x, y));
        let cur = w.inner_size().map(|s| s.height).unwrap_or(0);
        if cur < (200.0 * sc) as u32 {
            let _ = w.set_size(PhysicalSize::new(width as u32, (560.0 * sc) as u32));
        } else {
            let _ = w.set_size(PhysicalSize::new(width as u32, cur));
        }
    }
    state.control_visible.store(true, Ordering::Relaxed);
    let _ = app.emit_to("control", "control-open", ());
    present_panel(&w);
}

/// Shows a focused panel and brings it above every overlay.
fn present_panel(w: &WebviewWindow) {
    let _ = w.show();
    let _ = w.set_focus();
    if let Some(h) = hwnd(w) {
        glass::raise_topmost(h);
        glass::set_tool_window(h);
        // tao re-derives the extended style when it shows a window, which
        // drops WS_EX_TOOLWINDOW (the panel would appear in Alt+Tab and the
        // taskbar). Re-apply it after the show has run on the event loop.
        let _ = w.run_on_main_thread(move || glass::set_tool_window(h));
    }
}

/// Panels that close when they lose the focus.
const PANELS: [&str; 5] = ["spotlight", "control", "notifications", "launchpad", "stage"];

fn hide_panel(app: &AppHandle, label: &str) {
    match label {
        "launchpad" => hide_launchpad(app),
        "control" => app
            .state::<AppState>()
            .control_visible
            .store(false, Ordering::Relaxed),
        _ => {}
    }
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.hide();
        // The window library skips the hide when it believes the window is
        // hidden already; look at the real window once it has had its turn.
        if let Some(h) = hwnd(&w) {
            let _ = w.run_on_main_thread(move || {
                if glass::is_shown(h) {
                    glass::hide_now(h);
                }
            });
        }
    }
}

fn panel_shown(app: &AppHandle, label: &str) -> Option<isize> {
    let h = app.get_webview_window(label).and_then(|w| hwnd(&w))?;
    glass::is_shown(h).then_some(h)
}

/// Closes every open panel: when the desktop mode or the workspace changes,
/// which does not always take the focus away from them.
pub fn hide_panels(app: &AppHandle) {
    for label in PANELS {
        if panel_shown(app, label).is_some() {
            hide_panel(app, label);
        }
    }
}

/// Closes panels that are on screen without the focus. One that never got
/// it cannot lose it, and would stay open. Called about once a second; a
/// panel has to be seen that way twice, so one just opening is left alone.
pub fn hide_forgotten_panels(app: &AppHandle) {
    static SEEN: Mutex<Vec<&str>> = Mutex::new(Vec::new());
    let front = glasswork_win::wm::foreground();
    let mut seen = SEEN.lock();
    let before = std::mem::take(&mut *seen);
    for label in PANELS {
        match panel_shown(app, label) {
            Some(h) if h != front => {
                if before.contains(&label) {
                    log::info!("{label}: closed, it was open without the focus");
                    hide_panel(app, label);
                } else {
                    seen.push(label);
                }
            }
            _ => {}
        }
    }
}

/// Launchpad: covers the monitor under the pointer. Toggles.
pub fn show_launchpad(app: &AppHandle) {
    let Some(w) = ensure(app, "launchpad") else {
        return;
    };
    let state = app.state::<AppState>();
    if w.is_visible().unwrap_or(false) {
        hide_launchpad(app);
        return;
    }
    if let Some(m) = cursor_monitor(app) {
        if let Some(h) = hwnd(&w) {
            glass::move_window(
                h,
                m.position().x,
                m.position().y,
                m.size().width as i32,
                m.size().height as i32,
            );
        }
    }
    state.launchpad_open.store(true, Ordering::Relaxed);
    let _ = app.emit_to("launchpad", "launchpad-open", ());
    present_panel(&w);
}

pub fn hide_launchpad(app: &AppHandle) {
    app.state::<AppState>()
        .launchpad_open
        .store(false, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("launchpad") {
        let _ = w.hide();
    }
}

/// Notification Center: a tall panel on the right edge of the work area
/// (below the menu bar). Toggles.
pub fn show_notifications(app: &AppHandle) {
    let Some(w) = ensure(app, "notifications") else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    if let Some(m) = cursor_monitor(app) {
        let sc = m.scale_factor();
        let wa = m.work_area();
        let width = (380.0 * sc) as i32;
        let gap = (10.0 * sc) as i32;
        if let Some(h) = hwnd(&w) {
            glass::move_window(
                h,
                wa.position.x + wa.size.width as i32 - width - gap,
                wa.position.y + gap,
                width,
                wa.size.height as i32 - gap * 2,
            );
        }
    }
    let _ = app.emit_to("notifications", "notifications-open", ());
    present_panel(&w);
}

/// Stage Manager overview: covers the monitor under the pointer. Toggles.
pub fn show_stage(app: &AppHandle) {
    let Some(w) = ensure(app, "stage") else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    if let Some(m) = cursor_monitor(app) {
        if let Some(h) = hwnd(&w) {
            glass::move_window(
                h,
                m.position().x,
                m.position().y,
                m.size().width as i32,
                m.size().height as i32,
            );
        }
    }
    let _ = app.emit_to("stage", "stage-open", ());
    present_panel(&w);
}

pub fn show_dashboard(app: &AppHandle, section: Option<&str>) {
    let Some(w) = ensure(app, "dashboard") else {
        return;
    };
    if let Some(sec) = section {
        let _ = app.emit_to("dashboard", "navigate", sec);
    }
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
}

/// Resizes a panel to its content height (CSS px), keeping its top edge.
pub fn resize_panel(app: &AppHandle, label: &str, height: f64) {
    if let Some(w) = app.get_webview_window(label) {
        let sc = w.scale_factor().unwrap_or(1.0);
        let width = w.inner_size().map(|s| s.width).unwrap_or(0);
        let h = (height.clamp(40.0, 1400.0) * sc).round() as u32;
        if width > 0 && w.inner_size().map(|s| s.height).unwrap_or(0) != h {
            let _ = w.set_size(PhysicalSize::new(width, h));
        }
    }
}

/// Re-applies glass to the panels after an appearance change.
pub fn restyle(app: &AppHandle) {
    let s = app.state::<AppState>().settings.read().clone();
    for label in ["spotlight", "control", "dashboard"] {
        if let Some(w) = app.get_webview_window(label) {
            apply_panel_glass(&w, &s);
        }
    }
    refresh_plate_style(app);
}

/// Puts the Dock's plate back if the Dock is on screen and its plate is not
/// (an update from the page can be lost while the Dock was hidden).
pub fn repair_plate(app: &AppHandle) {
    let Some(plate) = *app.state::<AppState>().dock_plate.lock() else {
        return;
    };
    let Some(dock) = app.get_webview_window("dock").and_then(|w| hwnd(&w)) else {
        return;
    };
    if glass::is_shown(dock) && !glass::is_shown(plate) {
        let last = *LAST_PLATE.lock();
        if let Some((r, radius)) = last {
            place_dock_plate(app, Some(r), radius);
        }
    }
}

/// Called by the window manager when the Dock is shown or hidden: the
/// plate follows, from its last known rectangle (no round trip through the
/// page), and the page is asked to re-report it.
pub fn dock_visibility_changed(app: &AppHandle, visible: bool) {
    if !visible {
        hide_plate(app);
        return;
    }
    let last = *LAST_PLATE.lock();
    if let Some((r, radius)) = last {
        place_dock_plate(app, Some(r), radius);
    }
    let _ = app.emit_to("dock", "relayout", ());
}
