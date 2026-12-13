// Release builds are GUI apps (no console window).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apply;
mod commands;
mod dock;
mod downloads;
mod extensions_rt;
mod logger;
mod overlay;
mod protocol;
mod services;
mod spotlight;
mod state;
mod weather;

use glasswork_core::store::{LoadSource, Store};
use parking_lot::{Mutex, RwLock};
use state::{AppState, Timer};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutState};

fn data_dirs() -> (PathBuf, PathBuf) {
    // GLASSWORK_DATA_DIR lets tests and side-by-side installs use a
    // separate profile.
    if let Ok(d) = std::env::var("GLASSWORK_DATA_DIR") {
        let d = PathBuf::from(d);
        return (d.clone(), d.join("cache"));
    }
    let roaming = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    let local = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| roaming.clone());
    (roaming.join("Glasswork"), local.join("Glasswork"))
}

pub fn quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.quitting.swap(true, Ordering::SeqCst) {
        return;
    }
    apply::restore_on_exit(app);
    app.exit(0);
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "dashboard", "Glasswork Settings…", true, None::<&str>)?;
    let spot = MenuItem::with_id(app, "spotlight", "Spotlight", true, None::<&str>)?;
    let cc = MenuItem::with_id(app, "control", "Control Center", true, None::<&str>)?;
    let dock = MenuItem::with_id(app, "toggle-dock", "Show/Hide Dock", true, None::<&str>)?;
    let island = MenuItem::with_id(app, "toggle-island", "Show/Hide Dynamic Island", true, None::<&str>)?;
    let widgets = MenuItem::with_id(app, "toggle-widgets", "Show/Hide Widgets", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit Glasswork", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &spot, &cc, &sep, &dock, &island, &widgets, &sep2, &quit_i])?;
    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().expect("icon"))
        .tooltip("Glasswork")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| {
            let id = ev.id().as_ref().to_string();
            match id.as_str() {
                "dashboard" => overlay::show_dashboard(app, None),
                "spotlight" => overlay::show_spotlight(app),
                "control" => overlay::show_control(app),
                "quit" => quit(app),
                other => {
                    let _ = commands::run_builtin(app, other);
                }
            }
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                overlay::show_dashboard(tray.app_handle(), None);
            }
        })
        .build(app)?;
    Ok(())
}

fn on_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let s = app.state::<AppState>().settings.read().clone();
    let parse = |t: &str| t.parse::<Shortcut>().ok();
    if parse(&s.spotlight.hotkey).as_ref() == Some(shortcut) {
        overlay::show_spotlight(app);
    } else if parse(&s.control_center.hotkey).as_ref() == Some(shortcut) {
        overlay::show_control(app);
    }
}

fn main() {
    let (data_dir, cache_dir) = data_dirs();
    let store = Store::new(&data_dir).expect("cannot create the Glasswork data folder");
    let _ = std::fs::create_dir_all(&cache_dir);
    logger::init(&cache_dir);
    log::info!("Glasswork {} starting", env!("CARGO_PKG_VERSION"));
    let loaded = store.load();
    let journal = AppState::load_journal(&data_dir.join("restore.json"));
    let autostart = std::env::args().any(|a| a == "--autostart");

    let state = AppState {
        store,
        settings: RwLock::new(loaded.settings.clone()),
        journal: Mutex::new(journal),
        data_dir: data_dir.clone(),
        cache_dir: cache_dir.clone(),
        hit_regions: Mutex::new(Default::default()),
        apps: RwLock::new(Arc::new(Vec::new())),
        timer: Mutex::new(Timer {
            label: String::new(),
            total: 0,
            ends: None,
            paused_left: None,
        }),
        brightness: Mutex::new(None),
        control_visible: AtomicBool::new(false),
        dock_plate: Mutex::new(None),
        quitting: AtomicBool::new(false),
        poke_windows: AtomicBool::new(false),
        last_activity: Mutex::new(None),
    };
    let recovered = loaded.recovered_from.is_some() || loaded.source == LoadSource::Backup;

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // `glasswork --quit` (used by the uninstaller) closes the running copy
            // cleanly, putting the taskbar and the rest back.
            if args.iter().any(|a| a == "--quit") {
                quit(app);
            } else if args.iter().any(|a| a == "--spotlight") {
                overlay::show_spotlight(app);
            } else {
                overlay::show_dashboard(app, None);
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        on_shortcut(app, shortcut);
                    }
                })
                .build(),
        )
        .manage(state)
        .register_asynchronous_uri_scheme_protocol("gw", |ctx, req, responder| {
            protocol::handle(ctx.app_handle(), req, responder);
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::default_settings,
            commands::get_runtime,
            commands::themes_list,
            commands::theme_preview,
            commands::presets_list,
            commands::preset_save,
            commands::preset_load,
            commands::preset_delete,
            commands::export_settings,
            commands::import_settings,
            commands::pick_path,
            commands::set_hit_regions,
            commands::set_dock_plate,
            commands::resize_panel,
            commands::hide_panel,
            commands::open_panel,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_close,
            commands::window_start_drag,
            commands::initial_state,
            commands::media_command,
            commands::set_volume,
            commands::set_mute,
            commands::set_brightness,
            commands::radios_get,
            commands::radio_set,
            commands::set_dark_mode,
            commands::get_dark_mode,
            commands::dock_click,
            commands::dock_focus_windows,
            commands::focus_window,
            commands::dock_quit,
            commands::open_target,
            commands::reveal_path,
            commands::dock_add_paths,
            commands::dock_pin,
            commands::dock_remove,
            commands::dock_reorder,
            commands::empty_trash,
            commands::apps_list,
            commands::widget_update,
            commands::widget_config,
            commands::widget_add,
            commands::widget_remove,
            commands::widgets_reset_layout,
            commands::timer_start,
            commands::timer_parse,
            commands::timer_control,
            commands::spotlight_search,
            commands::spotlight_run,
            commands::quit_app,
            commands::builtin,
            commands::overlay_visible,
            commands::weather_get,
            commands::weather_geocode,
            commands::extensions_list,
            commands::extensions_open_folder,
            commands::extension_toggle,
            commands::open_data_folder,
            commands::last_activity,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let state = handle.state::<AppState>();
            if std::env::args().any(|a| a == "--quit") {
                // Nothing else is running: just undo what a crashed or
                // force-closed copy may have left changed.
                quit(&handle);
                return Ok(());
            }

            // Crash recovery: re-apply what the settings ask for, and put back
            // anything the journal says is still changed but no longer wanted.
            let s = state.settings.read().clone();
            let mut before = glasswork_core::Settings::default();
            // Force a full sync by pretending everything changed.
            before.startup.launch_at_login = !s.startup.launch_at_login;
            before.cursors.scheme_folder = if s.cursors.scheme_folder.is_empty() { "-".into() } else { String::new() };
            before.wallpaper.mode = glasswork_core::settings::WallpaperMode::Unmanaged;
            if s.wallpaper.mode == glasswork_core::settings::WallpaperMode::Unmanaged {
                before.wallpaper.mode = glasswork_core::settings::WallpaperMode::Static;
            }
            let _ = state.store.save(&s);
            if let Err(e) = apply::sync_windows_side(&handle, &before, &s) {
                log::warn!("startup sync: {e}");
            }
            if let Err(e) = apply::register_hotkeys(&handle) {
                log::warn!("hotkeys: {e}");
            }

            extensions_rt::write_example(&extensions_rt::dir(&handle));
            build_tray(&handle)?;
            overlay::layout(&handle);
            overlay::spawn_hit_test(handle.clone());
            services::spawn(handle.clone());

            // Index apps and files in the background.
            let h2 = handle.clone();
            std::thread::spawn(move || {
                commands::load_apps(&h2);
                h2.state::<AppState>().poke_windows.store(true, Ordering::Relaxed);
                let s = h2.state::<AppState>().settings.read().clone();
                spotlight::refresh_files(&s, false);
            });
            // Pre-create Spotlight so the first Alt+Space is instant.
            let h3 = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let _ = h3.run_on_main_thread({
                    let h = h3.clone();
                    move || {
                        overlay::ensure(&h, "spotlight");
                    }
                });
            });

            let first_run = !s.startup.first_run_done;
            if (s.startup.open_dashboard && !autostart) || first_run || recovered {
                // Never open over a fullscreen app or game: wait until it ends.
                let h = handle.clone();
                std::thread::spawn(move || {
                    while glasswork_win::fullscreen::fullscreen_monitor().is_some() {
                        if h.state::<AppState>().quitting.load(Ordering::Relaxed) {
                            return;
                        }
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                    let h2 = h.clone();
                    let _ = h.run_on_main_thread(move || overlay::show_dashboard(&h2, None));
                    if recovered {
                        std::thread::sleep(std::time::Duration::from_millis(2500));
                        let _ = h.emit_to(
                            "dashboard",
                            "notice",
                            "Your settings file could not be read. Glasswork restored the last good copy and kept the damaged file next to it.",
                        );
                    }
                });
            }
            if first_run {
                let mut s2 = s.clone();
                s2.startup.first_run_done = true;
                *state.settings.write() = s2.clone();
                let _ = state.store.save(&s2);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let label = window.label().to_string();
            match event {
                WindowEvent::Focused(false) if label == "spotlight" || label == "control" => {
                    let _ = window.hide();
                    if label == "control" {
                        window.app_handle().state::<AppState>().control_visible.store(false, Ordering::Relaxed);
                    }
                }
                WindowEvent::ScaleFactorChanged { .. } if overlay::OVERLAYS.contains(&label.as_str()) => {
                    let app = window.app_handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(300));
                        overlay::layout(&app);
                    });
                }
                WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) if label == "dock" => {
                    let paths: Vec<String> = paths.iter().map(|p| p.to_string_lossy().to_string()).collect();
                    let _ = commands::dock_add_paths(window.app_handle().clone(), paths, None);
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Glasswork")
        .run(|app, event| match event {
            RunEvent::ExitRequested { api, code, .. } => {
                // Closing the dashboard must not quit: the overlays keep running.
                if code.is_none() && !app.state::<AppState>().quitting.load(Ordering::Relaxed) {
                    api.prevent_exit();
                }
            }
            RunEvent::Exit => {
                let state = app.state::<AppState>();
                if !state.quitting.swap(true, Ordering::SeqCst) {
                    apply::restore_on_exit(app);
                }
            }
            _ => {}
        });
}
