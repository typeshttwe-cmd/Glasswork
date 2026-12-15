//! Shared application state.

use glasswork_core::store::Store;
use glasswork_core::Settings;
use glasswork_win::apps::AppEntry;
use glasswork_win::brightness::BrightnessState;
use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

/// A rectangle in CSS pixels relative to a window's client area.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Values Glasswork changed in Windows that must be put back: written to
/// `restore.json` before the change, so even a crash can be undone at the
/// next start.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Journal {
    /// The taskbar auto-hide state before Glasswork turned it on.
    pub taskbar_autohide: Option<bool>,
    pub wallpaper: Option<String>,
    pub cursors: Option<BTreeMap<String, String>>,
    /// Windows the special workspace keeps minimized (shown again after a
    /// crash by the watchdog).
    pub hidden_windows: Vec<isize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerState {
    pub running: bool,
    pub paused: bool,
    pub label: String,
    pub total: u64,
    pub remaining: u64,
}

pub struct Timer {
    pub label: String,
    pub total: u64,
    pub ends: Option<Instant>,
    /// Remaining seconds while paused.
    pub paused_left: Option<u64>,
}

impl Timer {
    pub fn state(&self) -> TimerState {
        let remaining = match (self.ends, self.paused_left) {
            (_, Some(left)) => left,
            (Some(end), None) => end
                .saturating_duration_since(Instant::now())
                .as_secs_f64()
                .ceil() as u64,
            _ => 0,
        };
        TimerState {
            running: self.ends.is_some() || self.paused_left.is_some(),
            paused: self.paused_left.is_some(),
            label: self.label.clone(),
            total: self.total,
            remaining,
        }
    }
}

pub struct AppState {
    pub store: Store,
    pub settings: RwLock<Settings>,
    pub journal: Mutex<Journal>,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub hit_regions: Mutex<HashMap<String, Vec<Rect>>>,
    pub apps: RwLock<Arc<Vec<AppEntry>>>,
    pub timer: Mutex<Timer>,
    pub brightness: Mutex<Option<BrightnessState>>,
    /// Windows the fullscreen guard hid (so it only re-shows those).
    pub control_visible: AtomicBool,
    pub dock_plate: Mutex<Option<isize>>,
    pub quitting: AtomicBool,
    /// Launchpad is on screen (the Dock and menu bar step aside).
    pub launchpad_open: AtomicBool,
    /// Set by commands that want the services loop to refresh now.
    pub poke_windows: AtomicBool,
    pub last_activity: Mutex<Option<serde_json::Value>>,
    /// Notification Center history, newest first.
    pub notices: Mutex<std::collections::VecDeque<serde_json::Value>>,
    pub notice_seq: std::sync::atomic::AtomicU64,
    /// Glasswork Focus: the island stays quiet.
    pub focus: AtomicBool,
    /// Recent clipboard text (only when the user turned history on).
    pub clipboard: Mutex<std::collections::VecDeque<String>>,
}

impl AppState {
    /// The settings as they apply right now (everything of Glasswork's is
    /// off in Windows mode). Use this to decide what to show or do; change
    /// and save `settings`, never this copy.
    pub fn live(&self) -> Settings {
        glasswork_core::environments::effective(&self.settings.read()).into_owned()
    }

    pub fn journal_path(&self) -> PathBuf {
        self.data_dir.join("restore.json")
    }

    pub fn save_journal(&self) {
        let j = self.journal.lock().clone();
        if let Ok(bytes) = serde_json::to_vec_pretty(&j) {
            let _ = glasswork_core::store::write_atomic(&self.journal_path(), &bytes);
        }
    }

    pub fn load_journal(path: &std::path::Path) -> Journal {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }
}
