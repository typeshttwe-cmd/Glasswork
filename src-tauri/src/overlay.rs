//! Window orchestration: creating the overlay windows (island, dock, widgets)
//! and panels (Spotlight, Control Center, dashboard), placing them on the
//! right monitor at the right DPI, the glass backdrops, and the hit-testing
//! loop that makes transparent parts of overlays click-through.

use crate::state::{AppState, Rect};
use glasswork_core::settings::{BlurLevel, DockPosition, ThemeMode};
use glasswork_core::Settings;
use glasswork_win::glass::{self, Backdrop};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const OVERLAYS: [&str; 3] = ["island", "dock", "widgets"];

/// Island window size in CSS px (room for the largest expanded state).
const ISLAND_W: f64 = 600.0;
const ISLAND_H: f64 = 280.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Geom {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
    pub visible: bool,
}

pub static GEOM: LazyLock<Mutex<HashMap<String, Geom>>> = LazyLock::new(Default::default);
/// The last rectangle and radius the Dock page reported for its plate, so
/// the plate can be put back when the Dock reappears without a round trip
/// through the page.
static LAST_PLATE: LazyLock<Mutex<Option<(Rect, f64)>>> = LazyLock::new(Default::default);

pub fn hwnd(w: &WebviewWindow) -> Option<isize> {
    w.hwnd().ok().map(|h| h.0 as isize)
}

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

pub fn apply_panel_glass(w: &WebviewWindow, s: &Settings) {
    if let Some(h) = hwnd(w) {
        // The page paints the tint itself; Windows adds only the blur behind.
        let b = match backdrop_for(s) {
            Backdrop::Tint => Backdrop::None,
            other => other,
        };
        let _ = glass::set_backdrop(h, b, panel_tint(s) & 0x00FF_FFFF);
        glass::set_rounded(h, true);
    }
}

/// Picks a monitor: index into the list, or primary for -1 / missing.
pub fn monitor(app: &AppHandle, index: i32) -> Option<Monitor> {
    let all = app.available_monitors().ok()?;
    if index >= 0 {
        if let Some(m) = all.get(index as usize) {
            return Some(m.clone());
        }
    }
    app.primary_monitor().ok().flatten().or_else(|| all.into_iter().next())
}

/// The monitor under the cursor (for panels that open "where you are").
pub fn cursor_monitor(app: &AppHandle) -> Option<Monitor> {
    let (x, y) = glass::cursor();
    app.monitor_from_point(x as f64, y as f64).ok().flatten().or_else(|| monitor(app, -1))
}

fn url_for(label: &str) -> WebviewUrl {
    WebviewUrl::App(format!("{label}.html").into())
}

/// Creates a window if it does not exist yet. Overlays are transparent,
/// undecorated and hidden until placed.
pub fn ensure(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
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
        "island" => b.always_on_top(true).skip_taskbar(true).focusable(false).disable_drag_drop_handler(),
        "dock" => b.always_on_top(true).skip_taskbar(true).focusable(false),
        "widgets" => b.always_on_bottom(true).skip_taskbar(true),
        "spotlight" => b.always_on_top(true).skip_taskbar(true).disable_drag_drop_handler(),
        "control" => b.always_on_top(true).skip_taskbar(true).disable_drag_drop_handler(),
        "wallpaper" => b.skip_taskbar(true).focusable(false).disable_drag_drop_handler(),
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
            "island" | "dock" | "widgets" | "wallpaper" => {
                glass::set_tool_window(h);
                glass::set_rounded(h, false);
                if label != "widgets" {
                    glass::set_no_activate(h, true);
                }
                // Everything starts click-through; the hit-test thread enables input
                // only while the cursor is over a reported region. (Not Tauri's
                // set_ignore_cursor_events: it rewrites the whole window style from
                // its own record, undoing the tool-window style and hiding windows
                // it did not show itself.)
                glass::set_click_through(h, true);
            }
            "spotlight" | "control" => {
                glass::set_tool_window(h);
                apply_panel_glass(&w, &s);
            }
            "dashboard" => {
                apply_panel_glass(&w, &s);
            }
            _ => {}
        }
    }
    if label == "dashboard" {
        let _ = w.set_shadow(true);
    }
    Some(w)
}

fn place(w: &WebviewWindow, label: &str, x: i32, y: i32, width: i32, height: i32, scale: f64) {
    let _ = w.set_position(PhysicalPosition::new(x, y));
    let _ = w.set_size(PhysicalSize::new(width.max(1) as u32, height.max(1) as u32));
    let mut geom = GEOM.lock();
    // Visibility is tracked by set_visible only.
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

pub fn set_visible(app: &AppHandle, label: &str, visible: bool) {
    if let Some(w) = app.get_webview_window(label) {
        if visible {
            // Overlays never take focus from the app in use.
            match hwnd(&w) {
                Some(h) => {
                    glass::show_no_activate(h);
                    if label == "widgets" {
                        glass::send_to_bottom(h);
                    }
                }
                None => {
                    let _ = w.show();
                }
            }
        } else {
            // Hide the same direct way as showing: a queued hide could land
            // after a later show and leave the overlay stuck hidden.
            match hwnd(&w) {
                Some(h) => glass::hide_now(h),
                None => {
                    let _ = w.hide();
                }
            }
        }
    }
    if let Some(g) = GEOM.lock().get_mut(label) {
        g.visible = visible;
    }
    // Hidden pages pause their animations and timers.
    let _ = app.emit_to(label, "overlay-visible", visible);
    if label == "dock" {
        if !visible {
            hide_plate(app);
        } else {
            let last = *LAST_PLATE.lock();
            if let Some((r, radius)) = last {
                place_dock_plate(app, Some(r), radius);
            }
            let _ = app.emit_to("dock", "relayout", ());
        }
    }
}

/// Thickness of the dock window across its edge, in CSS px.
fn dock_thickness(s: &Settings) -> f64 {
    let mag = if s.dock.magnification { s.dock.magnify_scale } else { 1.0 };
    // Headroom for magnified icons, labels and the context menu above.
    (s.dock.icon_size * mag + s.dock.margin + 64.0 + 240.0).ceil()
}

/// Places every enabled overlay on its monitor and shows it.
pub fn layout(app: &AppHandle) {
    let s = app.state::<AppState>().settings.read().clone();
    // Never pop up over a fullscreen app or game: overlays on that monitor
    // start hidden, and the fullscreen guard shows them when it ends.
    let fs = if s.performance.hide_on_fullscreen { glasswork_win::fullscreen::fullscreen_monitor() } else { None };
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
    let Some(plate) = *state.dock_plate.lock() else { return };
    let g = GEOM.lock().get("dock").copied();
    let (Some(g), Some(r)) = (g, r) else {
        glass::place_plate(plate, 0, 0, 0, 0, 0, 0, false);
        return;
    };
    let Some(dock) = app.get_webview_window("dock").and_then(|w| hwnd(&w)) else { return };
    if !g.visible || r.w < 2.0 || r.h < 2.0 {
        glass::place_plate(plate, 0, 0, 0, 0, 0, 0, false);
        return;
    }
    let sc = g.scale;
    let x = g.x + ((r.x + 1.0) * sc).round() as i32;
    let y = g.y + ((r.y + 1.0) * sc).round() as i32;
    let w = ((r.w - 2.0) * sc).round() as i32;
    let h = ((r.h - 2.0) * sc).round() as i32;
    glass::place_plate(plate, dock, x, y, w, h, ((radius - 1.0) * sc).round() as i32, true);
}

// ------------------------------------------------------------- hit testing

/// Runs for the life of the app: makes each overlay window accept the mouse
/// only while the cursor is over one of its interactive regions.
pub fn spawn_hit_test(app: AppHandle) {
    std::thread::Builder::new()
        .name("hit-test".into())
        .spawn(move || {
            let mut last_cursor = (i32::MIN, i32::MIN);
            let mut inside: HashMap<&'static str, bool> = HashMap::new();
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
                if moved || idle % 15 == 0 {
                    let buttons = glass::mouse_buttons_down();
                    let geoms = GEOM.lock().clone();
                    let regions = state.hit_regions.lock().clone();
                    for label in OVERLAYS {
                        let Some(g) = geoms.get(label) else { continue };
                        let was = *inside.get(label).unwrap_or(&false);
                        let mut hit = false;
                        if g.visible && g.scale > 0.0 {
                            let lx = (cur.0 - g.x) as f64 / g.scale;
                            let ly = (cur.1 - g.y) as f64 / g.scale;
                            if let Some(rs) = regions.get(label) {
                                hit = rs.iter().any(|r| lx >= r.x && lx < r.x + r.w && ly >= r.y && ly < r.y + r.h);
                            }
                        }
                        // Keep capture during a drag that started inside.
                        if was && buttons && g.visible {
                            hit = true;
                        }
                        if hit != was {
                            inside.insert(label, hit);
                            if let Some(w) = app.get_webview_window(label) {
                                if let Some(h) = hwnd(&w) {
                                    glass::set_click_through(h, !hit);
                                }
                                let _ = app.emit_to(label, "hover", hit);
                            }
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(if idle > 120 { 50 } else { 16 }));
            }
        })
        .ok();
}

// ------------------------------------------------------------------ panels

/// Shows Spotlight centered near the top of the monitor under the cursor.
pub fn show_spotlight(app: &AppHandle) {
    let Some(w) = ensure(app, "spotlight") else { return };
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
    let _ = w.show();
    let _ = w.set_focus();
}

/// Shows the Control Center in the top-right corner of the monitor under
/// the cursor.
pub fn show_control(app: &AppHandle) {
    let Some(w) = ensure(app, "control") else { return };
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
    let _ = w.show();
    let _ = w.set_focus();
}

pub fn show_dashboard(app: &AppHandle, section: Option<&str>) {
    let Some(w) = ensure(app, "dashboard") else { return };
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
    let Some(plate) = *app.state::<AppState>().dock_plate.lock() else { return };
    let Some(dock) = app.get_webview_window("dock").and_then(|w| hwnd(&w)) else { return };
    if glass::is_shown(dock) && !glass::is_shown(plate) {
        let last = *LAST_PLATE.lock();
        if let Some((r, radius)) = last {
            place_dock_plate(app, Some(r), radius);
        }
    }
}
