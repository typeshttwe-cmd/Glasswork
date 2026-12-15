//! The shortcut layer: the environment's key table goes to the keyboard
//! hook, and matched actions run here (off the hook's thread).

use crate::state::AppState;
use glasswork_core::keys;
use glasswork_win::keyhook;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};

static TX: OnceLock<Mutex<mpsc::Sender<String>>> = OnceLock::new();

/// Installs the hook and the dispatcher thread (once).
pub fn start(app: &AppHandle) {
    if TX.get().is_some() {
        return;
    }
    let (tx, rx) = mpsc::channel::<String>();
    let _ = TX.set(Mutex::new(tx));
    keyhook::start(|a| {
        if let Some(tx) = TX.get() {
            if let Ok(t) = tx.lock() {
                let _ = t.send(a);
            }
        }
    });
    sync(&app_handle_settings(app));
    let app = app.clone();
    std::thread::Builder::new()
        .name("shortcuts".into())
        .spawn(move || {
            // Media keys and volume need COM on this thread.
            glasswork_win::com_init_mta();
            while let Ok(a) = rx.recv() {
                run(&app, &a);
            }
        })
        .ok();
}

fn app_handle_settings(app: &AppHandle) -> glasswork_core::settings::Settings {
    app.state::<AppState>().settings.read().clone()
}

/// Loads the key table of the environment in front.
pub fn sync(s: &glasswork_core::settings::Settings) {
    let live = glasswork_core::environments::effective(s);
    let mut t = keys::table(&live.mode.binds);
    // Glasswork's clipboard drawer is empty until its history is turned
    // on; until then Win+V stays Windows' own clipboard.
    let win_v = (keys::WIN, b'V' as u16);
    if !s.spotlight.clipboard_history && t.get(&win_v).is_some_and(|a| a == "clipboard") {
        t.remove(&win_v);
    }
    keyhook::configure(t, live.shell.shortcuts);
}

/// Called by the fullscreen guard: shortcuts rest during games.
pub fn set_fullscreen(app: &AppHandle, fs: bool) {
    let pause = fs && app.state::<AppState>().settings.read().shell.pause_in_fullscreen;
    keyhook::set_paused(pause);
}

/// Runs one action (also used by the bars, the overview and Spotlight).
pub fn run(app: &AppHandle, action: &str) {
    let mut it = action.split_whitespace();
    let verb = it.next().unwrap_or("");
    let arg = it.next().unwrap_or("");
    let env = app.state::<AppState>().live().shell.environment;
    let follow = app.state::<AppState>().settings.read().mode.workspaces.follow;
    let r: Result<(), String> = match verb {
        "workspace" => match crate::workspaces::relative(arg) {
            Some(i) => crate::workspaces::go(app, i),
            None => Ok(()),
        },
        "movetoworkspace" | "movetoworkspacesilent" => match crate::workspaces::relative(arg) {
            Some(i) => crate::workspaces::move_window(
                app,
                0,
                i,
                verb == "movetoworkspace" && follow,
            ),
            None => Ok(()),
        },
        "overview" | "dashboard" | "sidebar" | "clipboard" | "wallpapers" | "session" => {
            crate::shellwin::open(app, verb);
            Ok(())
        }
        "launcher" => {
            if env.is_empty() {
                crate::overlay::show_spotlight(app);
            } else {
                crate::shellwin::open(app, "launcher");
            }
            Ok(())
        }
        "lock" => {
            crate::shellwin::lock(app);
            Ok(())
        }
        "panels" => {
            crate::shellwin::open(app, "dashboard");
            crate::shellwin::open(app, "launcher");
            Ok(())
        }
        "media" => glasswork_win::media::Media::new()
            .and_then(|m| m.command(if arg == "prev" { "previous" } else { arg }, 0.0)),
        "volume" => glasswork_win::audio::Audio::new()
            .and_then(|mut a| a.get().and_then(|v| a.set_muted(!v.muted))),
        "app" => glasswork_win::launch::open_app(arg),
        "mode" => crate::modes::switch_to(app, arg).map(|_| ()),
        "startmenu" => {
            crate::modes::open_start();
            Ok(())
        }
        "none" => Ok(()),
        _ => {
            crate::tiler::action(action);
            Ok(())
        }
    };
    if let Err(e) = r {
        log::info!("shortcut {action}: {e}");
    }
}

/// Removes the hook (on exit).
pub fn stop() {
    keyhook::stop();
}

#[tauri::command]
pub fn shell_action(app: AppHandle, action: String) {
    std::thread::spawn(move || run(&app, &action));
}

/// The action vocabulary, for the shortcut editor.
#[tauri::command]
pub fn shortcut_actions() -> Vec<(String, String)> {
    keys::ACTIONS
        .iter()
        .map(|(a, d)| (a.to_string(), d.to_string()))
        .collect()
}

/// The built-in shortcuts of an environment (to reset the editor).
#[tauri::command]
pub fn shortcut_defaults(env: String) -> Vec<keys::Bind> {
    keys::defaults(&env)
}
