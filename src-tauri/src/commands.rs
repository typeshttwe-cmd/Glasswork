//! Tauri commands: the whole API the web layer can call. Each is a thin
//! wrapper over Rust logic; no decisions are made in the frontend.

use crate::state::{AppState, Rect, Timer};
use crate::{apply, dock, extensions_rt, overlay, services, spotlight, weather};
use glasswork_core::settings::{default_widgets, DockItem, DockItemKind, WidgetInstance};
use glasswork_core::store::{PresetInfo, Store};
use glasswork_core::themes::{self, ThemeInfo};
use glasswork_core::Settings;
use glasswork_win as win;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

type R<T> = Result<T, String>;

// ---------------------------------------------------------------- settings

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.read().clone()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> R<Settings> {
    apply::apply(&app, settings)
}

#[tauri::command]
pub fn default_settings() -> Settings {
    Settings::default()
}

#[tauri::command]
pub fn get_runtime(app: AppHandle, state: State<AppState>) -> Value {
    let monitors: Vec<Value> = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            json!({
                "index": i,
                "name": m.name().cloned().unwrap_or_else(|| format!("Display {}", i + 1)),
                "width": m.size().width,
                "height": m.size().height,
                "scale": m.scale_factor(),
            })
        })
        .collect();
    let names = win::metrics::names();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "monitors": monitors,
        "dataDir": state.data_dir,
        "transparencyEnabled": win::theme::transparency_enabled(),
        "systemDark": win::theme::apps_dark(),
        "systemAccent": win::theme::accent(),
        "cpu": names.cpu,
        "gpu": names.gpu,
        "cores": names.cores,
        "launchAtLogin": win::session::launch_at_login(),
        "brightness": *state.brightness.lock(),
        "battery": win::power::battery(),
    })
}

#[tauri::command]
pub fn themes_list() -> Vec<ThemeInfo> {
    themes::THEMES.to_vec()
}

/// Returns `settings` with a theme applied (for live preview; not saved).
#[tauri::command]
pub fn theme_preview(mut settings: Settings, id: String) -> Settings {
    themes::apply_theme(&mut settings, &id);
    settings
}

#[tauri::command]
pub fn presets_list(state: State<AppState>) -> Vec<PresetInfo> {
    state.store.list_presets()
}

#[tauri::command]
pub fn preset_save(state: State<AppState>, name: String) -> R<()> {
    let s = state.settings.read().clone();
    state.store.save_preset(&name, &s)
}

#[tauri::command]
pub fn preset_load(state: State<AppState>, name: String) -> R<Settings> {
    state.store.load_preset(&name)
}

#[tauri::command]
pub fn preset_delete(state: State<AppState>, name: String) -> R<()> {
    state.store.delete_preset(&name)
}

#[tauri::command(async)]
pub fn export_settings(state: State<AppState>) -> R<Option<String>> {
    let s = state.settings.read().clone();
    let Some(path) = rfd::FileDialog::new()
        .set_title("Export Glasswork configuration")
        .set_file_name("glasswork-config.json")
        .add_filter("Glasswork configuration", &["json"])
        .save_file()
    else {
        return Ok(None);
    };
    let json = serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// Reads a configuration file and returns it as a draft (not applied).
#[tauri::command(async)]
pub fn import_settings() -> R<Option<Settings>> {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Import Glasswork configuration")
        .add_filter("Glasswork configuration", &["json"])
        .pick_file()
    else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    Store::import(&text).map(Some)
}

#[tauri::command(async)]
pub fn pick_path(app: AppHandle, kind: String) -> Option<String> {
    let d = rfd::FileDialog::new();
    let p = match kind.as_str() {
        "image" => d
            .add_filter("Images", &["jpg", "jpeg", "png", "bmp", "webp", "gif"])
            .pick_file(),
        "video" => d
            .add_filter(
                "Videos and animated images",
                &["mp4", "webm", "mov", "m4v", "gif", "webp"],
            )
            .pick_file(),
        "icon" => d
            .add_filter("Icons", &["png", "ico", "svg", "jpg", "jpeg", "webp"])
            .pick_file(),
        "app" => d
            .add_filter("Apps and shortcuts", &["exe", "lnk", "url", "bat", "cmd"])
            .pick_file(),
        "folder" => d.pick_folder(),
        "json" => d
            .add_filter("Glasswork extension or theme", &["json"])
            .pick_file(),
        _ => d.pick_file(),
    };
    // Let the dashboard preview a chosen video before it is applied.
    if let (Some(p), "video") = (&p, kind.as_str()) {
        let _ = app.asset_protocol_scope().allow_file(p);
    }
    p.map(|p| p.to_string_lossy().to_string())
}

// ----------------------------------------------------------------- windows

#[tauri::command]
pub fn set_hit_regions(window: WebviewWindow, state: State<AppState>, regions: Vec<Rect>) {
    state
        .hit_regions
        .lock()
        .insert(window.label().to_string(), regions);
}

/// Runs on the main thread (sync command), where the plate window lives.
#[tauri::command]
pub fn set_dock_plate(app: AppHandle, rect: Option<Rect>, radius: f64) {
    overlay::place_dock_plate(&app, rect, radius);
}

#[tauri::command]
pub fn resize_panel(window: WebviewWindow, app: AppHandle, height: f64) {
    overlay::resize_panel(&app, window.label(), height);
}

#[tauri::command]
pub fn hide_panel(window: WebviewWindow, state: State<AppState>) {
    if window.label() == "launchpad" {
        state.launchpad_open.store(false, Ordering::Relaxed);
    }
    let _ = window.hide();
    if window.label() == "control" {
        state.control_visible.store(false, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn open_panel(app: AppHandle, name: String, section: Option<String>) {
    match name.as_str() {
        "spotlight" => overlay::show_spotlight(&app),
        "control" => overlay::show_control(&app),
        "launchpad" => overlay::show_launchpad(&app),
        "notifications" => overlay::show_notifications(&app),
        "stage" => overlay::show_stage(&app),
        _ => overlay::show_dashboard(&app, section.as_deref()),
    }
}

#[tauri::command]
pub fn window_minimize(window: WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
pub fn window_toggle_maximize(window: WebviewWindow) {
    if window.is_maximized().unwrap_or(false) {
        let _ = window.unmaximize();
    } else {
        let _ = window.maximize();
    }
}

#[tauri::command]
pub fn window_close(window: WebviewWindow) {
    // The dashboard is destroyed on close to free its memory.
    let _ = window.destroy();
}

#[tauri::command]
pub fn window_start_drag(window: WebviewWindow) {
    let _ = window.start_dragging();
}

// ------------------------------------------------------------ live state

#[tauri::command(async)]
pub fn initial_state(app: AppHandle) -> Value {
    win::com_init_mta();
    let state = app.state::<AppState>();
    let s = state.settings.read().clone();
    let (media, art) = win::media::Media::new()
        .ok()
        .and_then(|mut m| m.snapshot().map(|(i, a)| (Some(i), a.flatten())))
        .unwrap_or((None, None));
    let volume = win::audio::Audio::new().ok().and_then(|mut a| a.get().ok());
    json!({
        "settings": s,
        "media": media,
        "art": art,
        "volume": volume,
        "battery": win::power::battery(),
        "brightness": *state.brightness.lock(),
        "timer": state.timer.lock().state(),
        "dock": dock::state(&app, &s),
        "dark": overlay::effective_dark(&s),
        "systemAccent": win::theme::accent(),
    })
}

#[tauri::command(async)]
pub fn media_command(action: String, value: Option<f64>) -> R<()> {
    win::com_init_mta();
    win::media::Media::new()?.command(&action, value.unwrap_or(0.0))
}

#[tauri::command(async)]
pub fn set_volume(level: f32) -> R<()> {
    win::com_init_mta();
    win::audio::Audio::new()?.set_level(level)
}

#[tauri::command(async)]
pub fn set_mute(muted: bool) -> R<()> {
    win::com_init_mta();
    win::audio::Audio::new()?.set_muted(muted)
}

#[tauri::command(async)]
pub fn set_brightness(app: AppHandle, level: f32) -> R<()> {
    win::com_init_mta();
    let state = app.state::<AppState>();
    let cur = state.brightness.lock().clone();
    let src = cur
        .as_ref()
        .map(|b| b.source)
        .ok_or("Brightness control is not available on this display")?;
    win::brightness::set(level, src)?;
    *state.brightness.lock() = Some(win::brightness::BrightnessState { level, source: src });
    let _ = app.emit(
        "brightness",
        Some(win::brightness::BrightnessState { level, source: src }),
    );
    Ok(())
}

#[tauri::command(async)]
pub fn radios_get() -> Value {
    win::com_init_mta();
    json!({"radios": win::radios::list().unwrap_or_default(), "wifi": win::radios::wifi()})
}

#[tauri::command(async)]
pub fn radio_set(app: AppHandle, kind: String, on: bool) -> R<Value> {
    win::com_init_mta();
    win::radios::set(&kind, on)?;
    let label = if kind == "wifi" { "Wi-Fi" } else { "Bluetooth" };
    services::activity(&app, json!({"kind": "toggle", "label": label, "on": on}));
    Ok(radios_get())
}

#[tauri::command]
pub fn set_dark_mode(app: AppHandle, dark: bool) -> R<()> {
    win::theme::set_dark(dark)?;
    let app2 = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        overlay::restyle(&app2);
        let s = app2.state::<AppState>().settings.read().clone();
        let _ = app2.emit("dark", overlay::effective_dark(&s));
    });
    services::activity(
        &app,
        json!({"kind": "toggle", "label": if dark { "Dark Mode" } else { "Light Mode" }, "on": dark}),
    );
    Ok(())
}

#[tauri::command]
pub fn get_dark_mode() -> bool {
    win::theme::apps_dark()
}

// -------------------------------------------------------------------- dock

fn find_item(state: &AppState, id: &str) -> Option<DockItem> {
    state
        .settings
        .read()
        .dock
        .items
        .iter()
        .find(|i| i.id == id)
        .cloned()
}

#[tauri::command(async)]
pub fn dock_click(app: AppHandle, id: String) -> R<String> {
    let state = app.state::<AppState>();
    let item = find_item(&state, &id).ok_or("Unknown dock item")?;
    dock::click(&app, &item).map(|s| s.to_string())
}

#[tauri::command(async)]
pub fn dock_focus_windows(app: AppHandle, hwnds: Vec<isize>) {
    let all = win::winlist::list();
    let ws: Vec<_> = all
        .into_iter()
        .filter(|w| hwnds.contains(&w.hwnd))
        .collect();
    dock::focus_windows(&ws);
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
}

#[tauri::command(async)]
pub fn focus_window(app: AppHandle, hwnd: isize) {
    win::winlist::activate(hwnd, false);
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
}

#[tauri::command(async)]
pub fn dock_quit(app: AppHandle, target: String) {
    dock::quit(&app, &target);
}

#[tauri::command(async)]
pub fn open_target(app: AppHandle, target: String, args: Option<String>) -> R<()> {
    win::launch::open(&target, args.as_deref().unwrap_or(""))?;
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command(async)]
pub fn reveal_path(path: String) -> R<()> {
    win::launch::reveal(&path)
}

fn mutate(app: &AppHandle, f: impl FnOnce(&mut Settings)) -> R<Settings> {
    let mut s = app.state::<AppState>().settings.read().clone();
    f(&mut s);
    apply::apply(app, s)
}

#[tauri::command]
pub fn dock_add_paths(app: AppHandle, paths: Vec<String>, index: Option<usize>) -> R<Settings> {
    mutate(&app, |s| {
        let mut at = index.unwrap_or(s.dock.items.len()).min(s.dock.items.len());
        for p in paths {
            let item = dock::item_from_path(s, &p);
            s.dock.items.insert(at, item);
            at += 1;
        }
    })
}

#[tauri::command]
pub fn dock_pin(app: AppHandle, target: String, label: String) -> R<Settings> {
    mutate(&app, |s| {
        let id = dock::new_item_id(s);
        let at = s
            .dock
            .items
            .iter()
            .position(|i| {
                matches!(
                    i.kind,
                    DockItemKind::Separator
                        | DockItemKind::Folder { .. }
                        | DockItemKind::Stack { .. }
                        | DockItemKind::Trash
                )
            })
            .unwrap_or(s.dock.items.len());
        s.dock.items.insert(
            at,
            DockItem {
                id,
                label,
                kind: DockItemKind::App {
                    target,
                    args: String::new(),
                },
                custom_icon: None,
            },
        );
    })
}

#[tauri::command]
pub fn dock_remove(app: AppHandle, id: String) -> R<Settings> {
    mutate(&app, |s| s.dock.items.retain(|i| i.id != id))
}

#[tauri::command]
pub fn dock_reorder(app: AppHandle, ids: Vec<String>) -> R<Settings> {
    mutate(&app, |s| {
        let mut items = Vec::new();
        for id in &ids {
            if let Some(i) = s.dock.items.iter().find(|i| &i.id == id) {
                items.push(i.clone());
            }
        }
        for i in &s.dock.items {
            if !ids.contains(&i.id) {
                items.push(i.clone());
            }
        }
        s.dock.items = items;
    })
}

#[tauri::command(async)]
pub fn empty_trash(app: AppHandle) -> R<()> {
    win::recycle::empty()?;
    *dock::TRASH_FULL.lock() = win::recycle::item_count() > 0;
    app.state::<AppState>()
        .poke_windows
        .store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command(async)]
pub fn apps_list(app: AppHandle) -> Vec<win::apps::AppEntry> {
    let state = app.state::<AppState>();
    let cur = state.apps.read().clone();
    if !cur.is_empty() {
        return (*cur).clone();
    }
    load_apps(&app);
    let list = state.apps.read().clone();
    (*list).clone()
}

pub fn load_apps(app: &AppHandle) {
    win::com_init_sta();
    if let Ok(list) = win::apps::list() {
        *app.state::<AppState>().apps.write() = std::sync::Arc::new(list);
        dock::clear_identity_cache();
    }
}

// ----------------------------------------------------------------- widgets

#[tauri::command]
pub fn widget_update(app: AppHandle, id: String, x: f64, y: f64, w: f64, h: f64) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(it) = find_widget(&mut s.widgets.items, &id) {
            it.x = x.round();
            it.y = y.round();
            it.w = w.round();
            it.h = h.round();
        }
    })
}

/// A widget by id, whether it stands alone or sits in a stack.
fn find_widget<'a>(items: &'a mut [WidgetInstance], id: &str) -> Option<&'a mut WidgetInstance> {
    for w in items.iter_mut() {
        if w.id == id {
            return Some(w);
        }
        if let Some(m) = w.stack.iter_mut().find(|m| m.id == id) {
            return Some(m);
        }
    }
    None
}

fn all_widget_ids(s: &Settings) -> Vec<String> {
    s.widgets.items.iter().flat_map(|w| w.ids()).collect()
}

fn new_widget_id(s: &Settings, kind: &str) -> String {
    let taken = all_widget_ids(s);
    let stem: String = kind
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(24)
        .collect();
    let mut n = taken.len();
    loop {
        let id = format!("{stem}-{n}");
        if !taken.contains(&id) {
            return id;
        }
        n += 1;
    }
}

#[tauri::command]
pub fn widget_config(app: AppHandle, id: String, config: Value) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(it) = find_widget(&mut s.widgets.items, &id) {
            it.config = config;
        }
    })
}

#[tauri::command]
pub fn widget_style(
    app: AppHandle,
    id: String,
    style: glasswork_core::settings::WidgetStyle,
) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(it) = find_widget(&mut s.widgets.items, &id) {
            it.style = style;
        }
    })
}

/// Shows a widget on one workspace only (1-based; 0 = every workspace).
#[tauri::command]
pub fn widget_workspace(app: AppHandle, id: String, workspace: u8) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(it) = s.widgets.items.iter_mut().find(|i| i.id == id) {
            it.workspace = workspace.min(20);
        }
    })
}

#[tauri::command]
pub fn widget_hidden(app: AppHandle, id: String, hidden: bool) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(it) = s.widgets.items.iter_mut().find(|i| i.id == id) {
            it.hidden = hidden;
        }
    })
}

/// Adds a widget. The gallery passes the size it previewed (w, h) and an
/// optional preset config (e.g. a visualizer scene).
#[tauri::command]
pub fn widget_add(
    app: AppHandle,
    kind: String,
    w: Option<f64>,
    h: Option<f64>,
    config: Option<Value>,
    x: Option<f64>,
    y: Option<f64>,
) -> R<Settings> {
    mutate(&app, |s| {
        let (dw, dh) = match kind.as_str() {
            "clock" | "calendar" | "battery" | "cpu" | "gpu" | "memory" => (170.0, 170.0),
            "weather" | "system" | "media" | "network" | "sysinfo" => (356.0, 170.0),
            "disk" => (250.0, 170.0),
            "notes" | "todo" => (220.0, 260.0),
            _ => (220.0, 170.0),
        };
        let id = new_widget_id(s, &kind);
        let offset = (s.widgets.items.len() % 6) as f64 * 24.0;
        s.widgets.items.push(WidgetInstance {
            id,
            kind: kind.clone(),
            x: x.unwrap_or(460.0 + offset),
            y: y.unwrap_or(120.0 + offset),
            w: w.unwrap_or(dw),
            h: h.unwrap_or(dh),
            config: config.unwrap_or(Value::Null),
            ..Default::default()
        });
        s.widgets.enabled = true;
        s.widgets.recent.retain(|k| *k != kind);
        s.widgets.recent.insert(0, kind.clone());
    })
}

/// Removes a widget; removing a stack's top widget promotes the next one.
#[tauri::command]
pub fn widget_remove(app: AppHandle, id: String) -> R<Settings> {
    mutate(&app, |s| {
        let mut out = Vec::new();
        for mut w in std::mem::take(&mut s.widgets.items) {
            if w.id == id {
                if !w.stack.is_empty() {
                    let mut next = w.stack.remove(0);
                    next.x = w.x;
                    next.y = w.y;
                    next.w = w.w;
                    next.h = w.h;
                    next.stack = std::mem::take(&mut w.stack);
                    next.active = 0;
                    out.push(next);
                }
                continue;
            }
            let before = w.stack.len();
            w.stack.retain(|m| m.id != id);
            if w.stack.len() != before {
                w.active = 0;
            }
            out.push(w);
        }
        s.widgets.items = out;
    })
}

/// Drops widget `src` (with anything stacked under it) onto widget `onto`,
/// making one stack that shows the dropped widget.
#[tauri::command]
pub fn widget_stack(app: AppHandle, src: String, onto: String) -> R<Settings> {
    mutate(&app, |s| {
        if src == onto {
            return;
        }
        let Some(pos) = s.widgets.items.iter().position(|w| w.id == src) else {
            return;
        };
        if !s.widgets.items.iter().any(|w| w.id == onto) {
            return;
        }
        let mut moved = s.widgets.items.remove(pos);
        let mut members = std::mem::take(&mut moved.stack);
        moved.active = 0;
        members.insert(0, moved);
        if let Some(t) = s.widgets.items.iter_mut().find(|w| w.id == onto) {
            let first = t.stack.len() + 1;
            t.stack.extend(members);
            t.active = first;
        }
    })
}

/// Takes one widget out of a stack and places it beside the stack.
#[tauri::command]
pub fn widget_unstack(app: AppHandle, id: String, member: String) -> R<Settings> {
    mutate(&app, |s| {
        let Some(top) = s.widgets.items.iter_mut().find(|w| w.id == id) else {
            return;
        };
        let (bx, by, bw, bh) = (top.x, top.y, top.w, top.h);
        let taken = if top.id == member {
            // Taking the top widget out: the first stacked one replaces it.
            if top.stack.is_empty() {
                return;
            }
            let mut next = top.stack.remove(0);
            next.stack = std::mem::take(&mut top.stack);
            next.x = bx;
            next.y = by;
            next.w = bw;
            next.h = bh;
            next.active = 0;
            let old = std::mem::replace(top, next);
            WidgetInstance {
                stack: Vec::new(),
                active: 0,
                ..old
            }
        } else {
            let Some(i) = top.stack.iter().position(|m| m.id == member) else {
                return;
            };
            top.active = 0;
            top.stack.remove(i)
        };
        let mut w = taken;
        w.x = bx + bw + 16.0;
        w.y = by;
        w.w = bw;
        w.h = bh;
        s.widgets.items.push(w);
    })
}

/// Shows face `index` of a stack (0 = the top widget).
#[tauri::command]
pub fn widget_stack_active(app: AppHandle, id: String, index: usize) -> R<Settings> {
    mutate(&app, |s| {
        if let Some(w) = s.widgets.items.iter_mut().find(|w| w.id == id) {
            if index <= w.stack.len() {
                w.active = index;
            }
        }
    })
}

/// Reorders a stack's faces; `order` lists every member id, top first.
#[tauri::command]
pub fn widget_stack_order(app: AppHandle, id: String, order: Vec<String>) -> R<Settings> {
    mutate(&app, |s| {
        let Some(pos) = s.widgets.items.iter().position(|w| w.id == id) else {
            return;
        };
        let mut top = s.widgets.items.remove(pos);
        let mut all = vec![];
        let rest = std::mem::take(&mut top.stack);
        let (bx, by, bw, bh) = (top.x, top.y, top.w, top.h);
        let showing = top.face().id.clone();
        all.push(WidgetInstance { active: 0, ..top });
        all.extend(rest);
        if order.len() != all.len() || !order.iter().all(|o| all.iter().any(|w| &w.id == o)) {
            // Not a permutation: leave the stack as it was.
            let mut first = all.remove(0);
            first.stack = all;
            s.widgets.items.insert(pos, first);
            return;
        }
        all.sort_by_key(|w| order.iter().position(|o| *o == w.id));
        let mut first = all.remove(0);
        first.x = bx;
        first.y = by;
        first.w = bw;
        first.h = bh;
        first.stack = all;
        first.active = std::iter::once(&first.id)
            .chain(first.stack.iter().map(|m| &m.id))
            .position(|i| *i == showing)
            .unwrap_or(0);
        s.widgets.items.insert(pos, first);
    })
}

#[tauri::command]
pub fn widget_favorite(app: AppHandle, kind: String, on: bool) -> R<Settings> {
    mutate(&app, |s| {
        s.widgets.favorites.retain(|k| *k != kind);
        if on {
            s.widgets.favorites.push(kind);
        }
    })
}

// ------------------------------------------------------------------- audio

/// A page starts or stops showing a visualizer. `source`: system or mic.
#[tauri::command]
pub fn audio_listen(app: AppHandle, window: WebviewWindow, on: bool, source: Option<String>) {
    crate::audio::listen(
        &app,
        window.label(),
        on,
        source.as_deref().unwrap_or("system"),
    );
}

#[tauri::command]
pub fn audio_error() -> Option<String> {
    crate::audio::last_error()
}

// ------------------------------------------------------------ widget data

#[tauri::command(async)]
pub fn air_quality(app: AppHandle) -> R<Value> {
    let s = app.state::<AppState>().settings.read().clone();
    weather::air(&s)
}

#[tauri::command(async)]
pub fn games_list() -> Vec<crate::widgetdata::Game> {
    crate::widgetdata::games()
}

/// Starts a game through its store (only ids from the scanned library).
#[tauri::command(async)]
pub fn games_launch(id: String) -> R<()> {
    let g = crate::widgetdata::games()
        .into_iter()
        .find(|g| g.id == id)
        .ok_or("That game is no longer installed")?;
    win::launch::open(&g.launch, "")
}

#[tauri::command(async)]
pub fn photos_list(folder: String, limit: Option<usize>) -> Vec<String> {
    crate::widgetdata::photos(&folder, limit.unwrap_or(500))
}

#[tauri::command(async)]
pub fn lyrics_get(
    artist: String,
    title: String,
    album: Option<String>,
    duration: Option<f64>,
) -> R<Value> {
    crate::widgetdata::lyrics(
        &artist,
        &title,
        album.as_deref().unwrap_or(""),
        duration.unwrap_or(0.0),
    )
}

/// Round-trip time to `host` in ms (null on timeout).
#[tauri::command(async)]
pub fn ping_host(host: String) -> R<Option<u32>> {
    let ip = win::ping::resolve(&host).ok_or_else(|| format!("Could not find {host}"))?;
    Ok(win::ping::ping(ip, 1500))
}

#[tauri::command(async)]
pub fn gpu_sensors() -> win::gpu::GpuSensors {
    win::gpu::read()
}

#[tauri::command(async)]
pub fn disks_info() -> Vec<win::storage::DiskInfo> {
    win::storage::disks()
}

#[tauri::command]
pub fn gaming_session() -> crate::widgetdata::Session {
    crate::widgetdata::session()
}

#[tauri::command(async)]
pub fn wallpaper_info() -> Value {
    win::com_init_mta();
    let w = win::desktop::wallpapers().unwrap_or_default();
    json!(w
        .iter()
        .map(|w| json!({"path": w.path, "width": w.right - w.left, "height": w.bottom - w.top}))
        .collect::<Vec<_>>())
}

// ------------------------------------------------------------ widget studio

use glasswork_core::studio::{self, StudioWidget};

fn studio_dir(app: &AppHandle) -> std::path::PathBuf {
    app.state::<AppState>().data_dir.join("widgets")
}

/// Custom and installed widgets (validated again on every read), plus the
/// built-in examples. Each entry carries the permissions it needs.
#[tauri::command(async)]
pub fn studio_list(app: AppHandle) -> Vec<Value> {
    let mut out: Vec<StudioWidget> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(studio_dir(&app)) {
        for e in rd.flatten() {
            if e.path().extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            if let Ok(w) = std::fs::read_to_string(e.path())
                .map_err(|e| e.to_string())
                .and_then(|t| studio::parse(&t))
            {
                out.push(w);
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let mut v: Vec<Value> = out
        .iter()
        .map(|w| json!({"widget": w, "permissions": studio::permissions(w), "builtin": false}))
        .collect();
    for w in studio::samples() {
        if !out.iter().any(|o| o.id == w.id) {
            v.push(json!({"permissions": studio::permissions(&w), "widget": w, "builtin": true}));
        }
    }
    v
}

#[tauri::command(async)]
pub fn studio_save(app: AppHandle, widget: StudioWidget) -> R<StudioWidget> {
    let w = studio::validate(widget)?;
    let dir = studio_dir(&app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&w).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{}.json", w.id)), text).map_err(|e| e.to_string())?;
    let _ = app.emit("studio-changed", &w.id);
    Ok(w)
}

#[tauri::command(async)]
pub fn studio_delete(app: AppHandle, id: String) -> R<()> {
    let id = studio::slug(&id);
    let _ = std::fs::remove_file(studio_dir(&app).join(format!("{id}.json")));
    let _ = app.emit("studio-changed", &id);
    Ok(())
}

/// Reads a shared widget file and returns it with its permissions, without
/// installing it, so the user can review what it shows first.
#[tauri::command(async)]
pub fn studio_open_file() -> R<Option<Value>> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("Glasswork widget", &["json", "gwidget"])
        .pick_file()
    else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut w = studio::parse(&text)?;
    w.community = true;
    Ok(Some(
        json!({"widget": w, "permissions": studio::permissions(&w)}),
    ))
}

#[tauri::command(async)]
pub fn studio_export(widget: StudioWidget) -> R<bool> {
    let w = studio::validate(widget)?;
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{}.gwidget", w.id))
        .add_filter("Glasswork widget", &["gwidget", "json"])
        .save_file()
    else {
        return Ok(false);
    };
    let text = serde_json::to_string_pretty(&StudioWidget {
        community: false,
        ..w
    })
    .map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

// ---------------------------------------------------------------- profiles

#[tauri::command]
pub fn profile_templates(app: AppHandle) -> Vec<glasswork_core::profiles::DesktopProfile> {
    let s = app.state::<AppState>().settings.read().clone();
    glasswork_core::profiles::templates(&s)
}

/// Saves the current desktop as a profile (replacing one with that name).
#[tauri::command]
pub fn profile_save(app: AppHandle, name: String, icon: String) -> R<Settings> {
    mutate(&app, |s| {
        let p = glasswork_core::profiles::capture(s, &name, &icon);
        if p.name.trim().is_empty() {
            return;
        }
        s.profiles.retain(|x| x.name != p.name);
        s.active_profile = p.name.clone();
        s.profiles.push(p);
    })
}

/// Switches to a saved profile, or to a template when `template` is true.
/// Unsaved changes to the active profile are kept in it first.
#[tauri::command]
pub fn profile_apply(app: AppHandle, name: String, template: Option<bool>) -> R<Settings> {
    let cur = app.state::<AppState>().settings.read().clone();
    let p = if template.unwrap_or(false) {
        glasswork_core::profiles::templates(&cur)
            .into_iter()
            .find(|p| p.name == name)
    } else {
        cur.profiles.iter().find(|p| p.name == name).cloned()
    };
    let Some(p) = p else {
        return Err(format!("No profile named {name}"));
    };
    mutate(&app, |s| {
        let active = s.active_profile.clone();
        if let Some(i) = s.profiles.iter().position(|x| x.name == active) {
            let snap = glasswork_core::profiles::capture(s, &active, &s.profiles[i].icon);
            s.profiles[i] = snap;
        } else if p.name != "Original" && !s.profiles.iter().any(|x| x.name == "Original") {
            // The first switch away from a desktop that was never saved keeps
            // it as "Original", so there is always a way back.
            s.profiles
                .push(glasswork_core::profiles::capture(s, "Original", "star"));
        }
        glasswork_core::profiles::apply(s, &p);
        if template.unwrap_or(false) && !s.profiles.iter().any(|x| x.name == p.name) {
            s.profiles.push(p.clone());
        }
    })
}

/// Virtual desktops for the workspace indicator.
#[tauri::command]
pub fn desktops_get() -> glasswork_win::vdesk::Desktops {
    glasswork_win::vdesk::read()
}

/// Switches to the desktop at `index` (0-based) with the system shortcut.
#[tauri::command]
pub fn desktop_switch(index: usize) -> R<()> {
    if crate::sandbox() {
        return Err("Switching desktops is off in sandbox mode".into());
    }
    let d = glasswork_win::vdesk::read();
    if index >= d.count {
        return Err("No such desktop".into());
    }
    if index != d.current {
        std::thread::spawn(move || glasswork_win::vdesk::switch_to(index, true));
    }
    Ok(())
}

#[tauri::command]
pub fn profile_delete(app: AppHandle, name: String) -> R<Settings> {
    mutate(&app, |s| {
        s.profiles.retain(|p| p.name != name);
        if s.active_profile == name {
            s.active_profile.clear();
        }
    })
}

#[tauri::command]
pub fn widgets_reset_layout(app: AppHandle) -> R<Settings> {
    mutate(&app, |s| s.widgets.items = default_widgets())
}

// ------------------------------------------------------------------ timer

pub fn start_timer(app: &AppHandle, secs: u64, label: &str) {
    let state = app.state::<AppState>();
    *state.timer.lock() = Timer {
        label: if label.is_empty() {
            "Timer".into()
        } else {
            label.into()
        },
        total: secs,
        ends: Some(Instant::now() + Duration::from_secs(secs)),
        paused_left: None,
    };
    let st = state.timer.lock().state();
    let _ = app.emit("timer", &st);
    services::activity(
        app,
        json!({"kind": "timer-start", "label": st.label, "total": secs}),
    );
}

#[tauri::command]
pub fn timer_start(app: AppHandle, secs: u64, label: Option<String>) {
    start_timer(
        &app,
        secs.clamp(1, 172_800),
        label.as_deref().unwrap_or("Timer"),
    );
}

#[tauri::command]
pub fn timer_parse(text: String) -> Option<u64> {
    glasswork_core::duration::parse_duration_secs(&text)
}

#[tauri::command]
pub fn timer_control(app: AppHandle, action: String, secs: Option<u64>) {
    let state = app.state::<AppState>();
    {
        let mut t = state.timer.lock();
        let st = t.state();
        match action.as_str() {
            "pause" if st.running && !st.paused => {
                t.paused_left = Some(st.remaining);
                t.ends = None;
            }
            "resume" if st.paused => {
                let left = t.paused_left.take().unwrap_or(0);
                t.ends = Some(Instant::now() + Duration::from_secs(left));
            }
            "cancel" => {
                t.ends = None;
                t.paused_left = None;
            }
            "add" if st.running => {
                let add = secs.unwrap_or(60);
                t.total += add;
                if let Some(left) = t.paused_left.as_mut() {
                    *left += add;
                } else if let Some(end) = t.ends.as_mut() {
                    *end += Duration::from_secs(add);
                }
            }
            _ => {}
        }
    }
    let _ = app.emit("timer", state.timer.lock().state());
}

// --------------------------------------------------------------- spotlight

#[tauri::command(async)]
pub fn spotlight_search(app: AppHandle, query: String) -> Vec<spotlight::Item> {
    spotlight::search(&app, &query)
}

#[tauri::command(async)]
pub fn spotlight_run(app: AppHandle, index: usize, alt: bool) -> R<String> {
    let r = spotlight::run(&app, index, alt);
    if r.is_ok() {
        if let Some(w) = app.get_webview_window("spotlight") {
            let _ = w.hide();
        }
    }
    r
}

/// Copies text (Snippets widget).
#[tauri::command(async)]
pub fn clipboard_set(text: String) -> R<()> {
    win::com_init_mta();
    set_clipboard(&text)
}

pub fn set_clipboard(text: &str) -> R<()> {
    win::clipboard::set_text(text)
}

fn toggle_overlay(app: &AppHandle, which: &str) -> R<String> {
    mutate(app, |s| match which {
        "dock" => s.dock.enabled = !s.dock.enabled,
        "island" => s.island.enabled = !s.island.enabled,
        _ => s.widgets.enabled = !s.widgets.enabled,
    })
    .map(|_| "toggled".into())
}

/// Runs a named built-in action (the same set Spotlight offers).
#[tauri::command(async)]
pub fn builtin(app: AppHandle, name: String) -> R<String> {
    run_builtin(&app, &name)
}

pub fn run_builtin(app: &AppHandle, name: &str) -> R<String> {
    match name {
        "lock" => win::session::lock().map(|_| "done".into()),
        "sleep" => win::session::sleep().map(|_| "done".into()),
        "restart" => win::session::restart().map(|_| "done".into()),
        "shutdown" => win::session::shut_down().map(|_| "done".into()),
        "signout" => win::session::sign_out().map(|_| "done".into()),
        "dark" => set_dark_mode(app.clone(), !win::theme::apps_dark()).map(|_| "done".into()),
        "empty-trash" => empty_trash(app.clone()).map(|_| "done".into()),
        "screenshot" => win::launch::open("ms-screenclip:", "").map(|_| "done".into()),
        "control" => {
            let a = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(120));
                overlay::show_control(&a);
            });
            Ok("done".into())
        }
        "dashboard" => {
            overlay::show_dashboard(app, None);
            Ok("done".into())
        }
        "toggle-dock" => toggle_overlay(app, "dock"),
        "toggle-island" => toggle_overlay(app, "island"),
        "toggle-widgets" => toggle_overlay(app, "widgets"),
        "reindex" => {
            let s = app.state::<AppState>().settings.read().clone();
            spotlight::refresh_files(&s, true);
            let a = app.clone();
            std::thread::spawn(move || load_apps(&a));
            Ok("done".into())
        }
        "quit" => {
            crate::quit(app);
            Ok("done".into())
        }
        other => Err(format!("Unknown action {other}")),
    }
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::quit(&app);
}

// ----------------------------------------------------------------- weather

#[tauri::command(async)]
pub fn weather_get(app: AppHandle, force: Option<bool>) -> R<Value> {
    let s = app.state::<AppState>().settings.read().clone();
    weather::current(&s, force.unwrap_or(false))
}

#[tauri::command(async)]
pub fn weather_geocode(name: String) -> R<Value> {
    weather::geocode(&name)
}

// -------------------------------------------------------------- extensions

#[tauri::command]
pub fn extensions_list(
    app: AppHandle,
    state: State<AppState>,
) -> Vec<extensions_rt::LoadedExtension> {
    let s = state.settings.read().clone();
    extensions_rt::load_all(&extensions_rt::dir(&app), &s)
}

#[tauri::command]
pub fn extensions_open_folder(app: AppHandle) -> R<()> {
    let d = extensions_rt::dir(&app);
    let _ = std::fs::create_dir_all(&d);
    win::launch::open(&d.to_string_lossy(), "")
}

#[tauri::command]
pub fn extension_toggle(app: AppHandle, file: String, enabled: bool) -> R<Settings> {
    mutate(&app, |s| {
        s.extensions.disabled.retain(|f| f != &file);
        if !enabled {
            s.extensions.disabled.push(file);
        }
    })
}

#[tauri::command]
pub fn open_data_folder(state: State<AppState>) -> R<()> {
    win::launch::open(&state.data_dir.to_string_lossy(), "")
}

#[tauri::command]
pub fn last_activity(state: State<AppState>) -> Option<Value> {
    state.last_activity.lock().clone()
}

/// Smart hide: whether the front window overlaps the Dock right now.
#[tauri::command]
pub fn dock_covered() -> bool {
    crate::services::DOCK_COVERED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether this overlay is currently shown (panels and the dashboard: true).
#[tauri::command]
pub fn overlay_visible(window: WebviewWindow) -> bool {
    overlay::GEOM
        .lock()
        .get(window.label())
        .map(|g| g.visible)
        .unwrap_or(true)
}

// ------------------------------------------------------------ stage manager

#[tauri::command(async)]
pub fn stage_overview(app: AppHandle) -> Value {
    crate::stage::overview(&app)
}

#[tauri::command(async)]
pub fn stage_save_group(app: AppHandle, name: String) -> R<Settings> {
    let name = if name.trim().is_empty() {
        "Group".to_string()
    } else {
        name.trim().to_string()
    };
    mutate(&app, |s| {
        let mut n = s.stage.groups.len() + 1;
        while s.stage.groups.iter().any(|g| g.id == format!("group-{n}")) {
            n += 1;
        }
        s.stage
            .groups
            .push(crate::stage::capture(&name, format!("group-{n}")));
    })
}

#[tauri::command(async)]
pub fn stage_apply_group(app: AppHandle, id: String) -> R<()> {
    let s = app.state::<AppState>().settings.read().clone();
    let g = s
        .stage
        .groups
        .iter()
        .find(|g| g.id == id)
        .ok_or("Unknown group")?;
    crate::stage::apply(g, s.stage.minimize_others);
    if let Some(w) = app.get_webview_window("stage") {
        let _ = w.hide();
    }
    Ok(())
}

#[tauri::command]
pub fn stage_delete_group(app: AppHandle, id: String) -> R<Settings> {
    mutate(&app, |s| s.stage.groups.retain(|g| g.id != id))
}

#[tauri::command(async)]
pub fn stage_snap(app: AppHandle, hwnd: Option<isize>, snap: crate::stage::Snap) -> R<()> {
    let gap = app.state::<AppState>().settings.read().stage.gap;
    let h = hwnd
        .or_else(win::winlist::foreground_app)
        .ok_or("No window to arrange")?;
    crate::stage::snap_window(h, snap, gap);
    Ok(())
}

#[tauri::command(async)]
pub fn stage_focus(app: AppHandle, hwnd: isize) {
    if let Some(w) = app.get_webview_window("stage") {
        let _ = w.hide();
    }
    win::winlist::activate(hwnd, false);
}

// --------------------------------------------------------------- dock stack

/// The newest files of a folder, for a Dock stack.
#[tauri::command(async)]
pub fn dock_stack(path: String) -> R<Vec<Value>> {
    let dir = win::expand_env(&path);
    let mut files: Vec<(std::time::SystemTime, Value)> = std::fs::read_dir(&dir)
        .map_err(|e| format!("{dir}: {e}"))?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            // Partial downloads and hidden files do not belong in a stack.
            if name.starts_with('.')
                || name.ends_with(".crdownload")
                || name.ends_with(".part")
                || name.ends_with(".tmp")
            {
                return None;
            }
            let md = e.metadata().ok()?;
            let t = md.modified().ok()?;
            let p = e.path().to_string_lossy().to_string();
            Some((
                t,
                json!({"name": name, "path": p, "dir": md.is_dir(), "size": md.len()}),
            ))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(files.into_iter().take(24).map(|(_, v)| v).collect())
}

// ------------------------------------------------------ notification center

#[tauri::command]
pub fn notices_list(app: AppHandle) -> Vec<Value> {
    crate::notices::list(&app)
}

#[tauri::command]
pub fn notices_dismiss(app: AppHandle, id: Option<u64>, source: Option<String>) {
    crate::notices::dismiss(&app, id, source);
}

#[tauri::command]
pub fn focus_set(app: AppHandle, on: bool) {
    crate::notices::set_focus(&app, on);
}

#[tauri::command]
pub fn focus_get(state: State<AppState>) -> bool {
    state.focus.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------- launchpad

#[tauri::command]
pub fn launchpad_hide(app: AppHandle) {
    overlay::hide_launchpad(&app);
}

#[tauri::command]
pub fn launchpad_save(
    app: AppHandle,
    order: Vec<String>,
    folders: Vec<glasswork_core::settings::LaunchFolder>,
    hidden: Vec<String>,
) -> R<Settings> {
    mutate(&app, |s| {
        s.launchpad.order = order;
        s.launchpad.folders = folders;
        s.launchpad.hidden = hidden;
    })
}

#[tauri::command(async)]
pub fn launch_app(app: AppHandle, target: String) -> R<()> {
    win::launch::open(&target, "")?;
    overlay::hide_launchpad(&app);
    Ok(())
}

// --------------------------------------------------------- clipboard history

#[tauri::command]
pub fn clipboard_list(state: State<AppState>) -> Vec<String> {
    state.clipboard.lock().iter().cloned().collect()
}

#[tauri::command]
pub fn clipboard_clear(state: State<AppState>) {
    state.clipboard.lock().clear();
}

/// The icon names (lower-case file stems of .png/.ico files) in an icon
/// pack folder.
#[tauri::command(async)]
pub fn icon_pack_list(path: String) -> Vec<String> {
    let dir = win::expand_env(&path);
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let ext = p.extension()?.to_string_lossy().to_lowercase();
                    if ext == "png" || ext == "ico" {
                        Some(p.file_name()?.to_string_lossy().to_lowercase())
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

#[tauri::command(async)]
pub fn drives_list() -> Vec<win::metrics::Drive> {
    win::metrics::drives()
}

#[tauri::command(async)]
pub fn system_info() -> Value {
    let names = win::metrics::names();
    let (os, version, build) = win::metrics::os_version();
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    json!({
        "computer": computer,
        "os": os,
        "version": version,
        "build": build,
        "cpu": names.cpu,
        "gpu": names.gpu,
        "cores": names.cores,
    })
}

/// Allows an extension to start programs, pinned to its current contents.
#[tauri::command]
pub fn extension_approve(app: AppHandle, file: String, fingerprint: String) -> R<Settings> {
    let s = app.state::<AppState>().settings.read().clone();
    let ext = extensions_rt::load_all(&extensions_rt::dir(&app), &s)
        .into_iter()
        .find(|e| e.file == file)
        .ok_or("That extension is no longer in the folder.")?;
    if ext.fingerprint != fingerprint {
        return Err("The extension changed since you reviewed it. Review it again.".into());
    }
    mutate(&app, |s| {
        if !s.extensions.approved.contains(&fingerprint) {
            s.extensions.approved.push(fingerprint);
        }
        s.extensions.disabled.retain(|f| f != &file);
    })
}

#[tauri::command]
pub fn extension_revoke(app: AppHandle, fingerprint: String) -> R<Settings> {
    mutate(&app, |s| {
        s.extensions.approved.retain(|f| f != &fingerprint)
    })
}

/// Copies a manifest into the extensions folder after checking it parses.
/// Nothing it describes runs until the user approves it.
#[tauri::command]
pub fn extension_install(app: AppHandle, path: String) -> R<String> {
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    glasswork_core::extensions::Manifest::parse(&text)?;
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| n.to_lowercase().ends_with(".json"))
        .ok_or("Choose a .json extension file.")?;
    let dir = extensions_rt::dir(&app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(&name);
    if dest.exists() {
        return Err(format!("An extension named {name} is already installed."));
    }
    std::fs::write(&dest, text).map_err(|e| e.to_string())?;
    Ok(name)
}

// ---------------------------------------------------------- community themes

fn themes_dir(app: &AppHandle) -> std::path::PathBuf {
    app.state::<AppState>().data_dir.join("themes")
}

/// Theme files in the themes folder: (file name, theme).
#[tauri::command(async)]
pub fn theme_files(app: AppHandle) -> Vec<Value> {
    let dir = themes_dir(&app);
    let mut out: Vec<Value> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
        .filter_map(|e| {
            let t = std::fs::read_to_string(e.path()).ok()?;
            let f: themes::ThemeFile =
                serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()?;
            Some(json!({"file": e.file_name().to_string_lossy(), "theme": f}))
        })
        .collect();
    out.sort_by(|a, b| {
        a["theme"]["name"]
            .as_str()
            .cmp(&b["theme"]["name"].as_str())
    });
    out
}

/// Returns `settings` with a theme file applied (preview; not saved).
#[tauri::command(async)]
pub fn theme_file_preview(app: AppHandle, mut settings: Settings, file: String) -> R<Settings> {
    let name = std::path::Path::new(&file)
        .file_name()
        .ok_or("Bad file name")?
        .to_owned();
    let t = std::fs::read_to_string(themes_dir(&app).join(name)).map_err(|e| e.to_string())?;
    let f: themes::ThemeFile = serde_json::from_str(t.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Not a theme file: {e}"))?;
    if themes::apply_theme_file(&mut settings, &f) == 0 {
        return Err("This theme file has no values Glasswork can use.".into());
    }
    Ok(settings)
}

/// Copies a theme file into the themes folder after checking it.
#[tauri::command(async)]
pub fn theme_file_install(app: AppHandle) -> R<Option<String>> {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Install a Glasswork theme")
        .add_filter("Glasswork theme", &["json"])
        .pick_file()
    else {
        return Ok(None);
    };
    let t = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let f: themes::ThemeFile = serde_json::from_str(t.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Not a theme file: {e}"))?;
    let dir = themes_dir(&app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map(|n| n.to_owned())
        .ok_or("Bad file name")?;
    std::fs::write(dir.join(&name), t).map_err(|e| e.to_string())?;
    Ok(Some(f.name))
}

#[tauri::command(async)]
pub fn theme_file_delete(app: AppHandle, file: String) -> R<()> {
    let name = std::path::Path::new(&file)
        .file_name()
        .ok_or("Bad file name")?
        .to_owned();
    std::fs::remove_file(themes_dir(&app).join(name)).map_err(|e| e.to_string())
}

/// Saves the look of `settings` as a shareable theme file.
#[tauri::command(async)]
pub fn theme_export(settings: Settings, name: String) -> R<Option<String>> {
    let name = if name.trim().is_empty() {
        "My Theme".to_string()
    } else {
        name.trim().to_string()
    };
    let Some(path) = rfd::FileDialog::new()
        .set_title("Export theme")
        .set_file_name(format!("{name}.json"))
        .add_filter("Glasswork theme", &["json"])
        .save_file()
    else {
        return Ok(None);
    };
    let f = themes::export_theme(&settings, &name);
    std::fs::write(
        &path,
        serde_json::to_vec_pretty(&f).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(Some(path.to_string_lossy().to_string()))
}
