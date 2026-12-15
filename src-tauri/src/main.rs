// Release builds are GUI apps (no console window).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apply;
mod audio;
mod commands;
mod dock;
mod downloads;
mod extensions_rt;
mod glide;
mod logger;
mod modes;
mod notices;
mod overlay;
mod protocol;
mod services;
mod shellwin;
mod shortcuts;
mod tiler;
mod workspaces;
mod spotlight;
mod stage;
mod state;
mod weather;
mod widgetdata;
mod winmgr;

use glasswork_core::store::{LoadSource, Store};
use parking_lot::{Mutex, RwLock};
use state::{AppState, Timer};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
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
    let roaming = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let local = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| roaming.clone());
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
    let island = MenuItem::with_id(
        app,
        "toggle-island",
        "Show/Hide Dynamic Island",
        true,
        None::<&str>,
    )?;
    let widgets = MenuItem::with_id(
        app,
        "toggle-widgets",
        "Show/Hide Widgets",
        true,
        None::<&str>,
    )?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit Glasswork", true, None::<&str>)?;
    let mode = app.state::<AppState>().settings.read().shell.mode().to_string();
    let mut items = Vec::new();
    for (id, name) in modes::MODES {
        items.push(CheckMenuItem::with_id(
            app,
            format!("mode-{id}"),
            name,
            true,
            id == mode,
            None::<&str>,
        )?);
    }
    let desktop = Submenu::new(app, "Desktop mode", true)?;
    for i in &items {
        desktop.append(i)?;
    }
    modes::set_tray(items);
    let sep = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &open, &desktop, &spot, &cc, &sep, &dock, &island, &widgets, &sep2, &quit_i,
        ],
    )?;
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
                m if m.starts_with("mode-") => {
                    let (a, m) = (app.clone(), m[5..].to_string());
                    std::thread::spawn(move || {
                        if let Err(e) = modes::switch_to(&a, &m) {
                            log::warn!("desktop mode: {e}");
                        }
                        // A click unticks the mode already in front.
                        modes::refresh_tray(&a);
                    });
                }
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
    let hit = apply::hotkey_table(&s)
        .into_iter()
        .find(|(keys, _, _)| keys.parse::<Shortcut>().ok().as_ref() == Some(shortcut));
    match hit.map(|(_, action, _)| action) {
        Some(apply::Hotkey::Spotlight) => overlay::show_spotlight(app),
        Some(apply::Hotkey::Control) => overlay::show_control(app),
        Some(apply::Hotkey::Launchpad) => overlay::show_launchpad(app),
        Some(apply::Hotkey::Notifications) => overlay::show_notifications(app),
        Some(apply::Hotkey::Stage) => overlay::show_stage(app),
        Some(apply::Hotkey::Mode) => {
            // Switching waits for the fade-out: never on the event loop.
            let a = app.clone();
            std::thread::spawn(move || modes::toggle(&a));
        }
        Some(apply::Hotkey::Snap(snap)) => {
            let gap = s.stage.gap;
            std::thread::spawn(move || stage::snap_foreground(snap, gap));
        }
        None => {}
    }
}

/// Sandbox mode (GLASSWORK_SANDBOX=1, for testing in an isolated profile):
/// Glasswork changes nothing outside its own windows and data folder. No
/// taskbar changes, autostart entry, wallpaper, cursors, reserved screen
/// space or global shortcuts, and no crash watchdog.
pub fn sandbox() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("GLASSWORK_SANDBOX").is_ok_and(|v| v == "1"));
    *ON
}

/// A live test copy (GLASSWORK_SIDE_BY_SIDE=1) runs next to the installed
/// one: it does not hand over to it and leaves its autostart entry alone.
pub fn side_by_side() -> bool {
    std::env::var("GLASSWORK_SIDE_BY_SIDE").is_ok_and(|v| v == "1")
}

fn main() {
    let (data_dir, cache_dir) = data_dirs();
    // The crash watchdog is this same program started with --watchdog <pid>;
    // it never starts Tauri (and so never meets the single-instance check).
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--watchdog") {
        if let Some(pid) = args.get(i + 1).and_then(|p| p.parse::<u32>().ok()) {
            winmgr::run_watchdog(pid, &data_dir);
        }
        return;
    }
    let store = Store::new(&data_dir).expect("cannot create the Glasswork data folder");
    let _ = std::fs::create_dir_all(&cache_dir);
    logger::init(&cache_dir);
    log::info!("Glasswork {} starting", env!("CARGO_PKG_VERSION"));
    let mut loaded = store.load();
    // `--mode windows` also starts straight into a mode, so a desktop that
    // misbehaves can always be left from a command line.
    if let Some(m) = modes::from_args(&args) {
        glasswork_core::environments::set_mode(&mut loaded.settings, &m);
    }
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
        launchpad_open: AtomicBool::new(false),
        poke_windows: AtomicBool::new(false),
        last_activity: Mutex::new(None),
        notices: Mutex::new(Default::default()),
        notice_seq: std::sync::atomic::AtomicU64::new(1),
        focus: AtomicBool::new(false),
        clipboard: Mutex::new(Default::default()),
    };
    let recovered = loaded.recovered_from.is_some() || loaded.source == LoadSource::Backup;

    let mut builder = tauri::Builder::default();
    // A sandboxed test copy runs beside the real one instead of handing over to it.
    if !sandbox() && !side_by_side() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // `glasswork --quit` (used by the uninstaller) closes the running copy
            // cleanly, putting the taskbar and the rest back.
            if args.iter().any(|a| a == "--quit") {
                quit(app);
            } else if let Some(m) = modes::from_args(&args) {
                let a = app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = modes::switch_to(&a, &m) {
                        log::warn!("desktop mode: {e}");
                    }
                });
            } else if args.iter().any(|a| a == "--spotlight") {
                overlay::show_spotlight(app);
            } else {
                overlay::show_dashboard(app, None);
            }
        }));
    }
    let mut app = builder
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
            commands::widget_style,
            commands::widget_hidden,
            commands::widget_workspace,
            commands::widget_stack,
            commands::widget_unstack,
            commands::widget_stack_active,
            commands::widget_stack_order,
            commands::widget_favorite,
            commands::profile_templates,
            commands::profile_save,
            commands::profile_apply,
            commands::profile_delete,
            commands::desktops_get,
            commands::desktop_switch,
            workspaces::workspaces_get,
            workspaces::workspace_go,
            workspaces::workspace_create,
            workspaces::workspace_remove,
            workspaces::workspace_rename,
            workspaces::workspace_wallpaper,
            workspaces::window_to_workspace,
            workspaces::overview_data,
            workspaces::window_thumb,
            workspaces::window_focus,
            tiler::wm_action,
            shortcuts::shell_action,
            shortcuts::shortcut_actions,
            shortcuts::shortcut_defaults,
            shellwin::shell_open,
            shellwin::shell_close,
            shellwin::shell_current,
            shellwin::shell_lock_now,
            shellwin::environment_set,
            shellwin::environment_reset,
            shellwin::wallpapers_list,
            modes::mode_set,
            modes::desktop_diagnostics,
            commands::audio_listen,
            commands::audio_error,
            commands::games_list,
            commands::studio_list,
            commands::studio_save,
            commands::studio_delete,
            commands::studio_open_file,
            commands::studio_export,
            commands::clipboard_set,
            commands::air_quality,
            commands::games_launch,
            commands::photos_list,
            commands::lyrics_get,
            commands::ping_host,
            commands::gpu_sensors,
            commands::disks_info,
            commands::gaming_session,
            commands::wallpaper_info,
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
            commands::dock_covered,
            commands::weather_get,
            commands::weather_geocode,
            commands::extensions_list,
            commands::extensions_open_folder,
            commands::extension_toggle,
            commands::open_data_folder,
            commands::last_activity,
            commands::stage_overview,
            commands::stage_save_group,
            commands::stage_apply_group,
            commands::stage_delete_group,
            commands::stage_snap,
            commands::stage_focus,
            commands::dock_stack,
            commands::notices_list,
            commands::notices_dismiss,
            commands::focus_set,
            commands::focus_get,
            commands::launchpad_hide,
            commands::launchpad_save,
            commands::launch_app,
            commands::clipboard_list,
            commands::clipboard_clear,
            commands::icon_pack_list,
            commands::drives_list,
            commands::system_info,
            commands::extension_approve,
            commands::extension_revoke,
            commands::extension_install,
            commands::theme_files,
            commands::theme_file_preview,
            commands::theme_file_install,
            commands::theme_file_delete,
            commands::theme_export,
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
            let live = state.live();
            if let Err(e) = apply::sync_windows_side(&handle, &before, &live) {
                log::warn!("startup sync: {e}");
            }
            if let Err(e) = apply::register_hotkeys(&handle) {
                log::warn!("hotkeys: {e}");
            }

            extensions_rt::write_example(&extensions_rt::dir(&handle));
            build_tray(&handle)?;
            if !live.shell.environment.is_empty() {
                modes::remember_windows();
            }
            overlay::layout(&handle);
            winmgr::spawn_hit_test(handle.clone());
            // Puts the taskbar back if this process dies without cleaning up.
            if !sandbox() {
                winmgr::spawn_watchdog();
                // Hides the taskbar again the moment Windows shows it (an app
                // opening or flashing) while the Dock replaces it.
                modes::guard_start(&handle);
                glasswork_win::taskbar::watch();
            }
            tiler::start(&handle);
            shortcuts::start(&handle);
            workspaces::start_watch(&handle);
            {
                let h = handle.clone();
                std::thread::spawn(move || workspaces::restore_last(&h));
            }
            services::spawn(handle.clone());
            services::sync_clipboard_history(&handle);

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
            // Setup runs on the event-loop thread before the loop starts.
            overlay::mark_event_loop_thread();
            Ok(())
        })
        .on_window_event(|window, event| {
            let label = window.label().to_string();
            match event {
                WindowEvent::Focused(false)
                    if matches!(label.as_str(), "spotlight" | "control" | "notifications" | "launchpad" | "stage" | "shellpanel") =>
                {
                    if label == "launchpad" {
                        overlay::hide_launchpad(window.app_handle());
                    }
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
        .expect("error while building Glasswork");
    // By default the window library registers raw keyboard input for its
    // focused windows, and Windows then stops calling this process's
    // low-level keyboard hook: with the launcher open, Win went straight to
    // Explorer and opened Start. Glasswork has no use for raw input.
    app.set_device_event_filter(tauri::DeviceEventFilter::Always);
    app.run(|app, event| match event {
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
