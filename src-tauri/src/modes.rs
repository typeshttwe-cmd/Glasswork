//! Desktop modes: Windows, Glasswork Classic, Caelestia and Serpantinum.
//!
//! Every way to change the mode (settings page, tray, hotkey, shortcut,
//! command line) goes through `switch_to`, one change at a time, so two
//! switches can never overlap and leave half of each desktop behind.
//!
//! Windows mode is not another shell: it is the absence of one. The
//! settings keep the environment that was in front, and everything that
//! shows, hides or handles something reads `AppState::live`, where all of
//! it is off (`glasswork_core::environments::effective`).

use crate::state::AppState;
use glasswork_core::{environments, Settings};
use glasswork_win as win;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::menu::CheckMenuItem;
use tauri::{AppHandle, Emitter, Manager, Wry};

pub const MODES: [(&str, &str); 4] = [
    ("windows", "Windows"),
    ("classic", "Glasswork Classic"),
    ("caelestia", "Caelestia"),
    ("serpantinum", "Serpantinum"),
];

static SWITCHING: Mutex<()> = Mutex::new(());
static TRAY: Mutex<Vec<CheckMenuItem<Wry>>> = Mutex::new(Vec::new());
/// When Glasswork last opened Start on purpose (the "startmenu" action).
static START_WANTED: Mutex<Option<Instant>> = Mutex::new(None);

/// Where the windows were before a shell started. Reserving screen edges
/// makes Windows push windows around, and tiling moves the rest; leaving
/// the shell puts them back. Kept until they have really arrived, so a
/// shell that starts while they are on the way does not take a place in
/// between for where they belong.
static PLACES: Mutex<Option<Vec<win::wm::Place>>> = Mutex::new(None);
static TURN: AtomicU64 = AtomicU64::new(0);

/// Remembers the windows before a shell starts. Windows already known keep
/// the place they had first.
pub fn remember_windows() {
    TURN.fetch_add(1, Ordering::SeqCst);
    if crate::sandbox() {
        return;
    }
    let mut known = PLACES.lock();
    let list = known.get_or_insert_default();
    for w in win::wm::places() {
        if !list.iter().any(|x| x.hwnd == w.hwnd) {
            list.push(w);
        }
    }
}

/// Puts the windows back after a shell has gone. Explorer answers every
/// change of the reserved edges by moving windows itself, and after a few
/// quick switches it is still busy with the earlier ones. So this waits
/// until the work area has been the same for `quiet`, and then checks that
/// the windows stay. Ends early when a shell starts (`turn`) or the user
/// takes the mouse to a window.
fn return_windows(turn: u64, quiet: Duration, watch: Duration) {
    const STEP: Duration = Duration::from_millis(50);
    let current = || TURN.load(Ordering::SeqCst) == turn;
    let work = || win::wm::monitors().iter().map(|m| m.work).collect::<Vec<_>>();
    let (t0, mut since, mut last) = (Instant::now(), Instant::now(), work());
    while since.elapsed() < quiet && t0.elapsed() < quiet + Duration::from_secs(3) {
        std::thread::sleep(STEP);
        if !current() {
            return;
        }
        let now = work();
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
    let Some(places) = PLACES.lock().clone() else {
        return;
    };
    win::wm::put_back(&places);
    let mut held = Instant::now();
    let t0 = Instant::now();
    while held.elapsed() < watch && t0.elapsed() < watch * 4 {
        std::thread::sleep(STEP * 2);
        if !current() {
            return;
        }
        if win::wm::mouse_down() {
            break;
        }
        if win::wm::put_back(&places) > 0 {
            held = Instant::now();
        }
    }
    if current() {
        *PLACES.lock() = None;
    }
}

/// The same on exit, where it has to be quick and done before the process
/// ends.
pub fn return_windows_now() {
    if PLACES.lock().is_some() {
        let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
        return_windows(turn, Duration::from_millis(300), Duration::from_millis(300));
    }
}

fn return_windows_soon() {
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        return_windows(turn, Duration::from_millis(500), Duration::from_millis(800));
    });
}

/// Switches to a desktop mode and returns the new settings. Blocks for the
/// fade-out, so never call it on the event loop.
pub fn switch_to(app: &AppHandle, mode: &str) -> Result<Settings, String> {
    let mode = if mode.is_empty() { "classic" } else { mode };
    if !MODES.iter().any(|(m, _)| *m == mode) {
        return Err("Unknown desktop mode".into());
    }
    let _one_at_a_time = SWITCHING.lock();
    let state = app.state::<AppState>();
    let from = state.settings.read().shell.mode().to_string();
    if from == mode {
        return Ok(state.settings.read().clone());
    }
    let t0 = Instant::now();
    let env = if matches!(mode, "windows" | "classic") { "" } else { mode };
    crate::shellwin::close(app);
    crate::overlay::hide_panels(app);
    // The shell in front fades out first; in Windows mode there is none.
    if from != "windows" {
        let _ = app.emit("environment-leaving", env);
        std::thread::sleep(Duration::from_millis(260));
    }
    let mut s = state.settings.read().clone();
    environments::set_mode(&mut s, mode);
    if !env.is_empty() {
        remember_windows();
    }
    let r = crate::apply::apply(app, s);
    if env.is_empty() {
        return_windows_soon();
    }
    let _ = app.emit("environment", env);
    refresh_tray(app);
    log::info!("desktop mode {from} -> {mode} in {} ms", t0.elapsed().as_millis());
    r
}

/// Windows mode, or back from it to the desktop that was in front.
pub fn toggle(app: &AppHandle) {
    let next = {
        let state = app.state::<AppState>();
        let s = state.settings.read();
        if s.shell.windows_mode {
            s.shell.environment.clone()
        } else {
            "windows".into()
        }
    };
    if let Err(e) = switch_to(app, &next) {
        log::warn!("desktop mode: {e}");
    }
}

/// The value after `--mode` on a command line, if it names a mode.
pub fn from_args(args: &[String]) -> Option<String> {
    let i = args.iter().position(|a| a == "--mode")?;
    let m = args.get(i + 1)?;
    MODES.iter().any(|(x, _)| x == m).then(|| m.clone())
}

pub fn set_tray(items: Vec<CheckMenuItem<Wry>>) {
    *TRAY.lock() = items;
}

pub fn refresh_tray(app: &AppHandle) {
    let mode = app.state::<AppState>().settings.read().shell.mode().to_string();
    let items = TRAY.lock().clone();
    for i in items {
        let _ = i.set_checked(i.id().as_ref() == format!("mode-{mode}"));
    }
}

/// Opens the Windows Start menu on purpose.
pub fn open_start() {
    *START_WANTED.lock() = Some(Instant::now());
    win::keyhook::tap_win();
}

/// Start came to the front. With a shell running, the Super key belongs to
/// its launcher; a press the hook could not see (an elevated window had the
/// keyboard) still reaches Explorer, so the launcher takes over here.
fn on_start(app: &AppHandle) {
    let wanted = START_WANTED
        .lock()
        .is_some_and(|t| t.elapsed() < Duration::from_secs(3));
    if wanted || !win::keyhook::super_active() || win::keyhook::saw_win(1500) {
        return;
    }
    let s = app.state::<AppState>().live();
    // With the taskbar visible, Start may have been clicked on purpose.
    if s.shell.environment.is_empty() || !s.mode.hide_taskbar {
        return;
    }
    log::info!("Start opened past the keyboard hook; showing the launcher");
    let app = app.clone();
    std::thread::spawn(move || crate::shellwin::show(&app, "launcher"));
}

/// Starts the Start-menu guard (needs the taskbar watcher).
pub fn guard_start(app: &AppHandle) {
    let app = app.clone();
    win::taskbar::on_start_menu(move || on_start(&app));
}

/// Explorer restarted: its new taskbar is visible and no screen edge is
/// reserved any more. Puts everything back as the mode in front needs it.
pub fn explorer_restarted(app: &AppHandle) {
    log::warn!("Explorer restarted; restoring the desktop mode");
    let app = app.clone();
    std::thread::spawn(move || {
        // Explorer is still building its taskbar when the window appears.
        std::thread::sleep(Duration::from_millis(1500));
        let _one_at_a_time = SWITCHING.lock();
        let s = app.state::<AppState>().live();
        crate::shellwin::forget_reserved();
        if let Err(e) = crate::apply::sync_windows_side(&app, &s, &s) {
            log::warn!("after Explorer restart: {e}");
        }
        if s.wallpaper.mode == glasswork_core::settings::WallpaperMode::Animated {
            let w = &s.wallpaper;
            let _ = crate::apply::start_animated(&app, &w.animated_path, w.animated_muted);
        }
        crate::overlay::layout(&app);
        crate::tiler::desktop_changed(&app);
    });
}

// ------------------------------------------------------------- commands

#[tauri::command]
pub async fn mode_set(app: AppHandle, mode: String) -> Result<Settings, String> {
    switch_to(&app, &mode)
}

/// The state of the desktop integration, for the diagnostics section.
#[tauri::command(async)]
pub fn desktop_diagnostics(app: AppHandle) -> Value {
    let state = app.state::<AppState>();
    let raw = state.settings.read().clone();
    let live = state.live();
    let journal = state.journal.lock().clone();
    let overlays: Vec<&str> = crate::overlay::OVERLAYS
        .iter()
        .copied()
        .filter(|l| crate::winmgr::is_visible(l))
        .collect();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "mode": raw.shell.mode(),
        "sandbox": crate::sandbox(),
        "hook": win::keyhook::stats(),
        "shortcuts": live.mode.binds.len(),
        "taskbar": {
            "shown": win::taskbar::bar_shown(),
            "autohide": win::taskbar::autohide(),
            "wantHidden": crate::apply::taskbar_hidden_by(&live),
            "startOpen": win::taskbar::start_in_front(),
        },
        "fullscreen": win::fullscreen::fullscreen_monitor().is_some(),
        "overlays": overlays,
        "reserved": crate::shellwin::reserved(),
        "panelReady": app.get_webview_window("shellpanel").is_some(),
        "panelOpen": crate::shellwin::current(),
        "tiling": live.mode.wm.tiling && !live.shell.environment.is_empty(),
        "hiddenWindows": journal.hidden_windows.len(),
        "log": state.cache_dir.join("glasswork.log").to_string_lossy(),
    })
}
