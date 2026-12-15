//! Applying settings: persisting them, then making Windows match (taskbar,
//! wallpaper, cursors, startup entry, hotkeys) and re-laying-out windows.
//!
//! Every Windows-side change records the previous value in the restore
//! journal *before* changing it, so `restore_all` (on quit) and crash
//! recovery (on next start) can put things back.

use crate::overlay;
use crate::state::AppState;
use glasswork_core::environments;
use glasswork_core::settings::WallpaperMode;
use glasswork_core::Settings;
use glasswork_win as win;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

fn geometry_key(s: &Settings) -> String {
    format!(
        "{}{}|{}{}{:?}{}{}{}{}|{}{}|{}{}{}{}|{}",
        s.island.enabled,
        s.island.monitor,
        s.dock.enabled,
        s.dock.monitor,
        s.dock.position,
        s.dock.icon_size,
        s.dock.magnification,
        s.dock.magnify_scale,
        s.dock.margin,
        s.widgets.enabled,
        s.widgets.monitor,
        s.menubar.enabled,
        s.menubar.monitor,
        s.menubar.height,
        s.menubar.reserve_space,
        s.appearance.style
    ) + &format!(
        "|{}|{}|{}|{}|{}",
        s.shell.environment, s.mode.bar_size, s.mode.frame, s.mode.frame_thickness, s.mode.bar_style
    )
}

/// True when Glasswork should hide the Windows taskbar: the Dock replaces
/// it, or an environment shell does.
pub fn taskbar_hidden_by(s: &Settings) -> bool {
    (s.dock.enabled && s.dock.hide_taskbar)
        || (!s.shell.environment.is_empty() && s.mode.hide_taskbar)
}

fn style_key(s: &Settings) -> String {
    format!(
        "{:?}{}{:?}{}{:?}{}{}",
        s.appearance.theme,
        s.appearance.glass_opacity,
        s.appearance.blur,
        s.performance.low_power,
        s.dock.theme,
        s.dock.opacity,
        s.appearance.accent
    )
}

/// Saves and applies `new`. Returns the sanitized settings.
pub fn apply(app: &AppHandle, mut new: Settings) -> Result<Settings, String> {
    new.sanitize();
    let state = app.state::<AppState>();
    let old = std::mem::replace(&mut *state.settings.write(), new.clone());
    state
        .store
        .save(&new)
        .map_err(|e| format!("Could not save settings: {e}"))?;

    // What Windows and the overlays must match: in Windows mode, nothing.
    let was = environments::effective(&old);
    let now = environments::effective(&new);
    let mut errors = Vec::new();
    if let Err(e) = sync_windows_side(app, &was, &now) {
        errors.push(e);
    }
    crate::tiler::settings_changed();
    crate::shortcuts::sync(&new);
    if old.spotlight.clipboard_history != new.spotlight.clipboard_history {
        crate::services::sync_clipboard_history(app);
    }
    if hotkey_table(&old) != hotkey_table(&new) {
        if let Err(e) = register_hotkeys(app) {
            errors.push(e);
        }
    }
    if geometry_key(&was) != geometry_key(&now) {
        overlay::layout(app);
    }
    if style_key(&old) != style_key(&new) {
        overlay::restyle(app);
    }
    if old.dock.items != new.dock.items {
        crate::dock::clear_identity_cache();
    }
    state.poke_windows.store(true, Ordering::Relaxed);
    if old.spotlight.file_roots != new.spotlight.file_roots {
        crate::spotlight::refresh_files(&new, true);
    }
    let _ = app.emit("settings", &new);
    if errors.is_empty() {
        Ok(new)
    } else {
        let _ = app.emit("apply-error", errors.join("\n"));
        Ok(new)
    }
}

/// Brings Windows in line with `new`, comparing with `old`.
pub fn sync_windows_side(app: &AppHandle, old: &Settings, new: &Settings) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut errors: Vec<String> = Vec::new();
    if crate::sandbox() {
        return Ok(());
    }

    // Taskbar auto-hide.
    let want_hidden = taskbar_hidden_by(new);
    {
        let mut j = state.journal.lock();
        if want_hidden {
            if j.taskbar_autohide.is_none() {
                j.taskbar_autohide = Some(win::taskbar::autohide());
                drop(j);
                state.save_journal();
            }
            if !win::taskbar::autohide() {
                win::taskbar::set_autohide(true);
            }
            // Auto-hide alone still slides the taskbar up over the Dock.
            win::taskbar::set_bar_hidden(true);
        } else {
            if let Some(orig) = j.taskbar_autohide.take() {
                drop(j);
                win::taskbar::set_autohide(orig);
                state.save_journal();
            }
            if !win::taskbar::bar_shown() {
                win::taskbar::set_bar_hidden(false);
            }
        }
    }

    // Launch at login.
    if !crate::side_by_side()
        && (old.startup.launch_at_login != new.startup.launch_at_login
            || new.startup.launch_at_login != win::session::launch_at_login())
    {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if let Err(e) = win::session::set_launch_at_login(new.startup.launch_at_login, &exe) {
            errors.push(format!("Launch at login: {e}"));
        }
    }

    // Wallpaper.
    let w_old = &old.wallpaper;
    let w_new = &new.wallpaper;
    let changed = w_old.mode != w_new.mode
        || w_old.static_path != w_new.static_path
        || w_old.animated_path != w_new.animated_path;
    if changed {
        match w_new.mode {
            WallpaperMode::Static if !w_new.static_path.is_empty() => {
                remember_wallpaper(app);
                stop_animated(app);
                if let Err(e) = win::desktop::set_wallpaper(&w_new.static_path) {
                    errors.push(format!("Wallpaper: {e}"));
                }
            }
            WallpaperMode::Animated if !w_new.animated_path.is_empty() => {
                if let Err(e) = start_animated(app, &w_new.animated_path, w_new.animated_muted) {
                    errors.push(format!("Animated wallpaper: {e}"));
                }
            }
            _ => {
                stop_animated(app);
                restore_wallpaper(app);
            }
        }
    } else if w_new.mode == WallpaperMode::Animated && w_old.animated_muted != w_new.animated_muted
    {
        let _ = app.emit_to("wallpaper", "wallpaper-muted", w_new.animated_muted);
    }

    // Cursor scheme.
    if old.cursors.scheme_folder != new.cursors.scheme_folder {
        let folder = new.cursors.scheme_folder.trim();
        if folder.is_empty() {
            let prev = state.journal.lock().cursors.take();
            if let Some(prev) = prev {
                if let Err(e) = win::cursors::restore(&prev) {
                    errors.push(format!("Cursors: {e}"));
                }
                state.save_journal();
            }
        } else {
            match win::cursors::apply_folder(std::path::Path::new(folder)) {
                Ok(prev) => {
                    let mut j = state.journal.lock();
                    if j.cursors.is_none() {
                        j.cursors = Some(prev);
                    }
                    drop(j);
                    state.save_journal();
                }
                Err(e) => errors.push(format!("Cursors: {e}")),
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn remember_wallpaper(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut j = state.journal.lock();
    if j.wallpaper.is_none() {
        if let Some(w) = win::desktop::wallpapers()
            .ok()
            .and_then(|v| v.into_iter().next())
        {
            j.wallpaper = Some(w.path);
            drop(j);
            state.save_journal();
        }
    }
}

fn restore_wallpaper(app: &AppHandle) {
    let state = app.state::<AppState>();
    let prev = state.journal.lock().wallpaper.take();
    if let Some(p) = prev {
        if !p.is_empty() {
            let _ = win::desktop::set_wallpaper(&p);
        }
        state.save_journal();
    }
}

pub fn start_animated(app: &AppHandle, path: &str, muted: bool) -> Result<(), String> {
    if !std::path::Path::new(path).exists() {
        return Err("The file does not exist".into());
    }
    let _ = app.asset_protocol_scope().allow_file(path);
    let w = overlay::ensure(app, "wallpaper").ok_or("Could not create the wallpaper window")?;
    let s = app.state::<AppState>().settings.read().clone();
    let m = overlay::monitor(app, s.widgets.monitor).ok_or("No monitor")?;
    let rect = windows::Win32::Foundation::RECT {
        left: m.position().x,
        top: m.position().y,
        right: m.position().x + m.size().width as i32,
        bottom: m.position().y + m.size().height as i32,
    };
    let h = overlay::hwnd(&w).ok_or("No window handle")?;
    win::desktop::attach_behind_icons(h, rect)?;
    let _ = w.show();
    let _ = app.emit_to(
        "wallpaper",
        "wallpaper-src",
        serde_json::json!({"path": path, "muted": muted}),
    );
    Ok(())
}

pub fn stop_animated(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("wallpaper") {
        if let Some(h) = overlay::hwnd(&w) {
            win::desktop::detach(h);
        }
        let _ = w.destroy();
    }
}

/// (Re)registers the global shortcuts from settings.
/// What a global shortcut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hotkey {
    Spotlight,
    Control,
    Launchpad,
    Notifications,
    Stage,
    /// Windows mode and back.
    Mode,
    Snap(crate::stage::Snap),
}

/// Every global shortcut the settings ask for, with what it does. Both
/// registration and dispatch read this one table.
pub fn hotkey_table(s: &Settings) -> Vec<(String, Hotkey, &'static str)> {
    use crate::stage::Snap;
    let mut v = vec![(
        s.shell.mode_hotkey.clone(),
        Hotkey::Mode,
        "Windows mode",
    )];
    if s.shell.windows_mode {
        return v;
    }
    if s.spotlight.enabled {
        v.push((s.spotlight.hotkey.clone(), Hotkey::Spotlight, "Spotlight"));
    }
    if s.control_center.enabled {
        v.push((
            s.control_center.hotkey.clone(),
            Hotkey::Control,
            "Control Center",
        ));
    }
    if s.launchpad.enabled {
        v.push((s.launchpad.hotkey.clone(), Hotkey::Launchpad, "Launchpad"));
    }
    if s.notifications.enabled {
        v.push((
            s.notifications.hotkey.clone(),
            Hotkey::Notifications,
            "Notification Center",
        ));
    }
    if s.stage.enabled {
        v.push((s.stage.hotkey.clone(), Hotkey::Stage, "Stage Manager"));
        if s.stage.snap_hotkeys {
            for (k, snap) in [
                ("Ctrl+Alt+Left", Snap::Left),
                ("Ctrl+Alt+Right", Snap::Right),
                ("Ctrl+Alt+Up", Snap::Top),
                ("Ctrl+Alt+Down", Snap::Bottom),
                ("Ctrl+Alt+Enter", Snap::Fill),
                ("Ctrl+Alt+C", Snap::Center),
                ("Ctrl+Alt+U", Snap::TopLeft),
                ("Ctrl+Alt+I", Snap::TopRight),
                ("Ctrl+Alt+J", Snap::BottomLeft),
                ("Ctrl+Alt+K", Snap::BottomRight),
                ("Ctrl+Alt+D", Snap::LeftThird),
                ("Ctrl+Alt+F", Snap::CenterThird),
                ("Ctrl+Alt+G", Snap::RightThird),
            ] {
                v.push((k.to_string(), Hotkey::Snap(snap), "Window snapping"));
            }
        }
    }
    v
}

pub fn register_hotkeys(app: &AppHandle) -> Result<(), String> {
    let s = app.state::<AppState>().settings.read().clone();
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    if crate::sandbox() {
        return Ok(());
    }
    let mut errors = Vec::new();
    for (keys, _, name) in hotkey_table(&s) {
        if let Err(e) = gs.register(keys.as_str()) {
            errors.push(format!("{name} shortcut {keys}: {e}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        let msg = errors.join(
            "
",
        );
        log::warn!("{msg}");
        Err(msg)
    }
}

/// Puts back everything Glasswork changed that should not outlive it.
/// The wallpaper and cursor scheme are user choices that persist; the
/// taskbar auto-hide and the animated wallpaper window do not.
pub fn restore_on_exit(app: &AppHandle) {
    let state = app.state::<AppState>();
    crate::overlay::release_menubar();
    crate::shellwin::release();
    crate::tiler::stop();
    crate::shortcuts::stop();
    crate::modes::return_windows_now();
    if !crate::sandbox() {
        if let Some(orig) = state.journal.lock().taskbar_autohide.take() {
            win::taskbar::set_autohide(orig);
        }
        win::taskbar::set_bar_hidden(false);
        state.save_journal();
    }
    stop_animated(app);
    let plate = state.dock_plate.lock().take();
    if let Some(p) = plate {
        win::glass::destroy(p);
    }
}
