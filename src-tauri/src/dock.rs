//! Dock logic: which pinned items are running, which running apps are not
//! pinned, and what clicking an item does.

use crate::state::AppState;
use glasswork_core::settings::{DockItem, DockItemKind};
use glasswork_core::Settings;
use glasswork_win as win;
use glasswork_win::apps::Identity;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use tauri::{AppHandle, Manager};

pub static TRASH_FULL: LazyLock<Mutex<bool>> = LazyLock::new(|| Mutex::new(false));
static IDENTITIES: LazyLock<Mutex<HashMap<String, Identity>>> = LazyLock::new(Default::default);

fn identity(app: &AppHandle, target: &str) -> Identity {
    if let Some(i) = IDENTITIES.lock().get(target) {
        return i.clone();
    }
    let apps = app.state::<AppState>().apps.read().clone();
    let id = win::apps::identity(target, &apps);
    // Only cache once the app list is loaded (AppsFolder ids need it).
    if !apps.is_empty() || !target.to_lowercase().starts_with("shell:") {
        IDENTITIES.lock().insert(target.to_string(), id.clone());
    }
    id
}

pub fn clear_identity_cache() {
    IDENTITIES.lock().clear();
}

fn matches(id: &Identity, w: &win::winlist::AppWindow) -> bool {
    if let (Some(a), Some(b)) = (&id.aumid, &w.aumid) {
        if a.eq_ignore_ascii_case(b) {
            return true;
        }
    }
    matches!(&id.exe, Some(e) if !w.exe.is_empty() && *e == w.exe)
}

fn window_json(w: &win::winlist::AppWindow) -> Value {
    json!({"hwnd": w.hwnd, "title": w.title, "minimized": w.minimized, "foreground": w.foreground})
}

pub fn pretty_exe_name(exe: &str) -> String {
    let stem = std::path::Path::new(exe)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut c = stem.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => stem,
    }
}

/// The full dock state sent to the dock window.
pub fn state(app: &AppHandle, s: &Settings) -> Value {
    let wins = win::winlist::list();
    let apps = app.state::<AppState>().apps.read().clone();
    let mut claimed = vec![false; wins.len()];
    let mut items = Vec::new();
    for item in &s.dock.items {
        let mut running = Vec::new();
        if let DockItemKind::App { target, .. } = &item.kind {
            let id = identity(app, target);
            for (i, w) in wins.iter().enumerate() {
                if matches(&id, w) {
                    claimed[i] = true;
                    running.push(window_json(w));
                }
            }
        }
        let active = running.iter().any(|w| w["foreground"] == true);
        items.push(json!({"id": item.id, "running": !running.is_empty(), "active": active, "windows": running}));
    }
    let mut extras: Vec<Value> = Vec::new();
    if s.dock.show_running {
        let mut groups: Vec<(String, Vec<&win::winlist::AppWindow>)> = Vec::new();
        for (i, w) in wins.iter().enumerate() {
            if claimed[i] {
                continue;
            }
            let key = w.aumid.clone().unwrap_or_else(|| w.exe.clone());
            if key.is_empty() {
                continue;
            }
            match groups.iter_mut().find(|(k, _)| *k == key) {
                Some((_, v)) => v.push(w),
                None => groups.push((key, vec![w])),
            }
        }
        for (key, ws) in groups {
            let first = ws[0];
            let entry = apps
                .iter()
                .find(|a| a.exe.as_deref() == Some(first.exe.as_str()))
                .or_else(|| {
                    first
                        .aumid
                        .as_ref()
                        .and_then(|id| apps.iter().find(|a| a.id.eq_ignore_ascii_case(id)))
                });
            let (label, target) = match entry {
                Some(e) => (e.name.clone(), e.target.clone()),
                None => match &first.aumid {
                    Some(id) if id.contains('!') => {
                        (first.title.clone(), format!("shell:AppsFolder\\{id}"))
                    }
                    _ => (pretty_exe_name(&first.exe), first.exe.clone()),
                },
            };
            let active = ws.iter().any(|w| w.foreground);
            extras.push(json!({
                "key": key,
                "label": label,
                "target": target,
                "exe": first.exe,
                "active": active,
                "windows": ws.iter().map(|w| window_json(w)).collect::<Vec<_>>(),
            }));
        }
    }
    json!({"items": items, "running": extras, "trashFull": *TRASH_FULL.lock()})
}

fn windows_for(app: &AppHandle, target: &str) -> Vec<win::winlist::AppWindow> {
    let id = identity(app, target);
    win::winlist::list()
        .into_iter()
        .filter(|w| matches(&id, w))
        .collect()
}

/// Activates an app's windows: one window toggles, several cycle.
pub fn focus_windows(ws: &[win::winlist::AppWindow]) {
    if ws.is_empty() {
        return;
    }
    if ws.len() == 1 {
        win::winlist::activate(ws[0].hwnd, true);
        return;
    }
    let next = match ws.iter().position(|w| w.foreground) {
        Some(i) => (i + 1) % ws.len(),
        None => 0,
    };
    win::winlist::activate(ws[next].hwnd, false);
}

/// Returns "launched", "focused" or "opened" so the dock can animate.
pub fn click(app: &AppHandle, item: &DockItem) -> Result<&'static str, String> {
    let r = match &item.kind {
        DockItemKind::App { target, args } => {
            let ws = windows_for(app, target);
            if ws.is_empty() {
                win::launch::open(target, args)?;
                Ok("launched")
            } else {
                focus_windows(&ws);
                Ok("focused")
            }
        }
        DockItemKind::Folder { path } => win::launch::open(path, "").map(|_| "opened"),
        DockItemKind::Trash => win::launch::open("shell:RecycleBinFolder", "").map(|_| "opened"),
        DockItemKind::Launcher => {
            crate::overlay::show_spotlight(app);
            Ok("opened")
        }
        DockItemKind::Launchpad => {
            crate::overlay::show_launchpad(app);
            Ok("opened")
        }
        // The Dock page opens the stack itself (dock_stack lists the files).
        DockItemKind::Stack { .. } => Ok("stack"),
        DockItemKind::Separator => Ok("opened"),
    };
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
    r
}

pub fn quit(app: &AppHandle, target: &str) {
    for w in windows_for(app, target) {
        win::winlist::close(w.hwnd);
    }
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
}

pub fn new_item_id(s: &Settings) -> String {
    let mut n = s.dock.items.len();
    loop {
        let id = format!("item-{n}");
        if !s.dock.items.iter().any(|i| i.id == id) {
            return id;
        }
        n += 1;
    }
}

/// Builds a dock item from a dropped or picked path.
pub fn item_from_path(s: &Settings, path: &str) -> DockItem {
    let p = std::path::Path::new(path);
    let label = p
        .file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    let kind = if p.is_dir() {
        DockItemKind::Folder { path: path.into() }
    } else {
        DockItemKind::App {
            target: path.into(),
            args: String::new(),
        }
    };
    DockItem {
        id: new_item_id(s),
        label,
        kind,
        custom_icon: None,
    }
}
