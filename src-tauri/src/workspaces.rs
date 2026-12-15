//! Workspaces: Windows virtual desktops, driven like Hyprland workspaces.
//!
//! - Going to workspace N creates the missing desktops first (when
//!   `auto_create` is on), then switches.
//! - Moving the active window uses Explorer's own move (any app's window).
//! - A watcher emits `workspaces` whenever desktops change, with Glasswork's
//!   names, so bars and the overview stay current.
//! - Per-workspace wallpapers are Windows' own per-desktop wallpapers.
//!
//! Virtual desktops span all monitors on Windows (Hyprland has one
//! workspace per monitor); this is documented in docs/ENVIRONMENTS.md.
//! In sandbox mode nothing that changes the user's desktops runs, except
//! the create/move/remove test path behind GLASSWORK_VDESK_TEST=1, which
//! never switches desktops.

use crate::state::AppState;
use base64::Engine;
use glasswork_win::{vdesk, wm, winlist};
use serde::Serialize;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Workspaces {
    pub count: usize,
    pub current: usize,
    /// Display names: Glasswork's, else Windows', else empty.
    pub names: Vec<String>,
    pub wallpapers: Vec<String>,
    /// Native service available (create, rename, move windows, pin).
    pub native: bool,
    /// Indicators to show (at least `shown`, plus every existing one).
    pub shown: usize,
    /// Number of windows on each workspace (for occupied indicators).
    pub occupied: Vec<usize>,
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn mutations_allowed() -> bool {
    !crate::sandbox() || std::env::var("GLASSWORK_VDESK_TEST").is_ok_and(|v| v == "1")
}

fn occupied(count: usize) -> Vec<usize> {
    let wins = wm::windows();
    let hs: Vec<isize> = wins.iter().map(|w| w.hwnd).collect();
    let desks = vdesk::windows_desktops(hs);
    let mut v = vec![0; count.max(1)];
    for (w, d) in wins.iter().zip(desks) {
        let i = d.unwrap_or(if w.other_desktop { usize::MAX } else { CURRENT.load(Ordering::Relaxed) });
        if i < v.len() {
            v[i] += 1;
        }
    }
    v
}

fn enrich(app: &AppHandle, d: vdesk::Desktops) -> Workspaces {
    let s = app.state::<AppState>().settings.read().clone();
    let names = (0..d.count)
        .map(|i| {
            s.mode
                .workspaces
                .names
                .get(i)
                .filter(|n| !n.trim().is_empty())
                .cloned()
                .or_else(|| d.names.get(i).cloned())
                .unwrap_or_default()
        })
        .collect();
    Workspaces {
        count: d.count,
        current: d.current,
        names,
        wallpapers: d.wallpapers.clone(),
        native: d.native,
        shown: (s.mode.workspaces.shown as usize).max(d.count),
        occupied: occupied(d.count),
    }
}

/// The current state, enriched for the UI.
pub fn get(app: &AppHandle) -> Workspaces {
    let d = vdesk::read();
    CURRENT.store(d.current, Ordering::Relaxed);
    enrich(app, d)
}

/// Starts emitting `workspaces` on every change (desktop switch, count,
/// names) and roughly every 2 s for window counts.
pub fn start_watch(app: &AppHandle) {
    let a = app.clone();
    // Its own memory: a page that asks for the state in between updates
    // CURRENT first, and the switch would go unnoticed here.
    let seen = AtomicUsize::new(vdesk::read().current);
    vdesk::watch(Some(Box::new(move |d| {
        CURRENT.store(d.current, Ordering::Relaxed);
        let switched = seen.swap(d.current, Ordering::Relaxed) != d.current;
        let a2 = a.clone();
        std::thread::spawn(move || {
            let w = enrich(&a2, d);
            let _ = a2.emit("workspaces", &w);
            if switched {
                crate::overlay::hide_panels(&a2);
                crate::tiler::desktop_changed(&a2);
                remember(&a2, w.current);
            }
        });
    })));
    let a = app.clone();
    std::thread::Builder::new()
        .name("ws-occupancy".into())
        .spawn(move || {
            let mut last = Vec::new();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(2000));
                let st = a.state::<AppState>();
                if st.quitting.load(Ordering::Relaxed) {
                    break;
                }
                if st.live().shell.environment.is_empty() {
                    continue;
                }
                let d = vdesk::read();
                let occ = occupied(d.count);
                if occ != last {
                    last = occ;
                    let _ = a.emit("workspaces", enrich(&a, d));
                }
            }
        })
        .ok();
}

fn remember(app: &AppHandle, index: usize) {
    let st = app.state::<AppState>();
    let mut s = st.settings.write();
    if s.shell.last_workspace != index {
        s.shell.last_workspace = index;
        let copy = s.clone();
        drop(s);
        let _ = st.store.save(&copy);
    }
}

/// Brings the newest window of the desktop in front to the foreground
/// (Windows can leave the focus on the desktop after a switch).
fn focus_front() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(180));
        let fg = wm::foreground();
        if wm::describe(fg).is_some_and(|w| !w.other_desktop) {
            return;
        }
        if let Some(w) = wm::windows()
            .into_iter()
            .find(|w| !w.other_desktop && !w.minimized)
        {
            winlist::activate(w.hwnd, false);
        }
    });
}

/// Goes to workspace `index` (0-based), creating it when allowed.
pub fn go(app: &AppHandle, index: usize) -> Result<(), String> {
    if crate::sandbox() {
        return Err("Switching desktops is off in sandbox mode".into());
    }
    let s = app.state::<AppState>().settings.read().clone();
    let mut d = vdesk::read();
    if index >= d.count {
        if !s.mode.workspaces.auto_create || !d.native {
            return Err("There is no such workspace".into());
        }
        vdesk::ensure_count(index + 1)?;
        d = vdesk::read();
    }
    if index == d.current {
        return Ok(());
    }
    vdesk::switch_to(index, s.mode.workspaces.animate)?;
    focus_front();
    Ok(())
}

/// "prev"/"next" relative to the current workspace (wrapping off).
pub fn relative(target: &str) -> Option<usize> {
    let d = vdesk::read();
    match target {
        "prev" => d.current.checked_sub(1),
        "next" => Some(d.current + 1),
        n => n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)),
    }
}

/// Moves a window (the foreground one when `hwnd` is 0) to workspace
/// `index`, creating it when needed; follows it when `follow`.
pub fn move_window(app: &AppHandle, hwnd: isize, index: usize, follow: bool) -> Result<(), String> {
    if !mutations_allowed() {
        return Err("Moving windows between desktops is off in sandbox mode".into());
    }
    let h = if hwnd == 0 { wm::foreground() } else { hwnd };
    if wm::describe(h).is_none() {
        return Err("No app window is in front".into());
    }
    let s = app.state::<AppState>().settings.read().clone();
    let d = vdesk::read();
    if index >= d.count {
        if !s.mode.workspaces.auto_create {
            return Err("There is no such workspace".into());
        }
        vdesk::ensure_count(index + 1)?;
    }
    vdesk::move_window(h, index)?;
    crate::tiler::forget_placement(h);
    if follow && !crate::sandbox() {
        vdesk::switch_to(index, s.mode.workspaces.animate)?;
        let hh = h;
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            winlist::activate(hh, false);
        });
    } else {
        focus_front();
    }
    Ok(())
}

/// Returns to the remembered workspace when Glasswork starts.
pub fn restore_last(app: &AppHandle) {
    let s = app.state::<AppState>().live();
    if crate::sandbox() || s.shell.environment.is_empty() || !s.mode.workspaces.restore_last {
        return;
    }
    let d = vdesk::read();
    let want = s.shell.last_workspace;
    if want != d.current && want < d.count {
        let _ = vdesk::switch_to(want, false);
    }
}

// ------------------------------------------------------------- commands

#[tauri::command]
pub fn workspaces_get(app: AppHandle) -> Workspaces {
    get(&app)
}

#[tauri::command]
pub fn workspace_go(app: AppHandle, index: usize) -> Result<(), String> {
    go(&app, index)
}

#[tauri::command]
pub fn workspace_create(app: AppHandle) -> Result<usize, String> {
    if !mutations_allowed() {
        return Err("Creating desktops is off in sandbox mode".into());
    }
    let i = vdesk::create()?;
    let _ = app.emit("workspaces", get(&app));
    Ok(i)
}

#[tauri::command]
pub fn workspace_remove(app: AppHandle, index: usize) -> Result<(), String> {
    if !mutations_allowed() {
        return Err("Removing desktops is off in sandbox mode".into());
    }
    vdesk::remove(index)?;
    let _ = app.emit("workspaces", get(&app));
    Ok(())
}

/// Renames a workspace: kept in Glasswork (per environment) and, when the
/// native service is there, in Windows too.
#[tauri::command]
pub fn workspace_rename(app: AppHandle, index: usize, name: String) -> Result<(), String> {
    let name: String = name.trim().chars().take(24).collect();
    {
        let st = app.state::<AppState>();
        let mut s = st.settings.read().clone();
        let names = &mut s.mode.workspaces.names;
        if names.len() <= index {
            names.resize(index + 1, String::new());
        }
        names[index] = name.clone();
        crate::apply::apply(&app, s)?;
    }
    if mutations_allowed() {
        let _ = vdesk::rename(index, name);
    }
    let _ = app.emit("workspaces", get(&app));
    Ok(())
}

/// Gives a workspace its own wallpaper (Windows keeps it per desktop).
#[tauri::command]
pub fn workspace_wallpaper(app: AppHandle, index: usize, path: String) -> Result<(), String> {
    if !mutations_allowed() {
        return Err("Changing desktop wallpapers is off in sandbox mode".into());
    }
    if !std::path::Path::new(&path).is_file() {
        return Err("That image does not exist".into());
    }
    vdesk::set_wallpaper(index, path)?;
    let _ = app.emit("workspaces", get(&app));
    Ok(())
}

#[tauri::command]
pub fn window_to_workspace(
    app: AppHandle,
    hwnd: isize,
    index: usize,
    follow: bool,
) -> Result<(), String> {
    move_window(&app, hwnd, index, follow)
}

/// Everything the overview draws: workspaces, monitors and every window
/// with its workspace (thumbnails load separately).
#[tauri::command]
pub fn overview_data(app: AppHandle) -> serde_json::Value {
    let ws = get(&app);
    let wins = wm::windows();
    let desks = vdesk::windows_desktops(wins.iter().map(|w| w.hwnd).collect());
    let apps = app.state::<AppState>().apps.read().clone();
    let list: Vec<_> = wins
        .iter()
        .zip(desks)
        .map(|(w, d)| {
            let desk = d.unwrap_or(if w.other_desktop { usize::MAX } else { ws.current });
            let name = apps
                .iter()
                .find(|a| {
                    a.exe
                        .as_deref()
                        .is_some_and(|e| e.rsplit('\\').next() == Some(w.exe.as_str()))
                })
                .map(|a| a.name.clone())
                .unwrap_or_else(|| crate::dock::pretty_exe_name(&w.exe));
            json!({
                "hwnd": w.hwnd,
                "title": w.title,
                "exe": w.exe,
                "app": name,
                // x, y, width, height (the frontend's convention).
                "frame": [w.frame.0, w.frame.1, w.frame.2 - w.frame.0, w.frame.3 - w.frame.1],
                "minimized": w.minimized,
                "desktop": if desk == usize::MAX { -1 } else { desk as i64 },
                "pinned": d.is_none() && !w.other_desktop && ws.native,
            })
        })
        .collect();
    let xywh = |r: (i32, i32, i32, i32)| [r.0, r.1, r.2 - r.0, r.3 - r.1];
    let monitors: Vec<_> = wm::monitors()
        .iter()
        .map(|m| {
            json!({
                "handle": m.handle,
                "full": xywh(m.full),
                "work": xywh(m.work),
                "primary": m.primary,
                "dpiScale": m.dpi_scale,
            })
        })
        .collect();
    json!({ "workspaces": ws, "monitors": monitors, "windows": list })
}

/// A PNG thumbnail of a window as a data URL (None when the app does not
/// paint off-screen; the overview then shows its icon).
#[tauri::command]
pub async fn window_thumb(hwnd: isize, width: Option<i32>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        wm::thumbnail(hwnd, width.unwrap_or(360).clamp(64, 800)).map(|png| {
            format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png)
            )
        })
    })
    .await
    .ok()
    .flatten()
}

/// Brings a window forward (switching to its workspace).
#[tauri::command]
pub fn window_focus(app: AppHandle, hwnd: isize) -> Result<(), String> {
    if let Some(i) = vdesk::window_desktop(hwnd) {
        if i != vdesk::read().current && !crate::sandbox() {
            let animate = app.state::<AppState>().settings.read().mode.workspaces.animate;
            vdesk::switch_to(i, animate)?;
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
    }
    winlist::activate(hwnd, false);
    Ok(())
}
