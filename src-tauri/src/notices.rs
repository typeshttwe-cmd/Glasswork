//! Notification Center history.
//!
//! Windows only lets packaged apps (with package identity) read other apps'
//! notifications, so the history holds what Glasswork itself observes:
//! music, timers, downloads, power, radios, and extension messages. It is
//! kept in memory only.

use crate::state::AppState;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Turns an island activity into a notification, or None for kinds that
/// are not worth keeping (sliders, starts of things).
pub fn describe(v: &Value) -> Option<(String, String, String, String)> {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let kind = s("kind");
    if kind == "extension" {
        let title = s("title");
        return (!title.is_empty()).then(|| (s("source"), "puzzle".to_string(), title, s("body")));
    }
    // (source, icon, title, body)
    let out = match kind.as_str() {
        "track" => ("Music", "music", s("title"), s("artist")),
        "timer-done" => ("Clock", "timer", "Timer finished".into(), s("label")),
        "download-done" => (
            "Downloads",
            "download",
            "Download finished".into(),
            s("name"),
        ),
        "download-stopped" => (
            "Downloads",
            "download",
            "Download stopped".into(),
            s("name"),
        ),
        "power" => (
            "Battery",
            "battery",
            if v.get("plugged").and_then(|x| x.as_bool()).unwrap_or(false) {
                "Charging".into()
            } else {
                "On battery".into()
            },
            format!("{:.0}%", n("percent")),
        ),
        "battery-low" => (
            "Battery",
            "battery",
            "Battery low".into(),
            format!("{:.0}% remaining", n("percent")),
        ),
        "toggle" => (
            "Control Center",
            "sliders",
            format!(
                "{} {}",
                s("label"),
                if v.get("on").and_then(|x| x.as_bool()).unwrap_or(false) {
                    "on"
                } else {
                    "off"
                }
            ),
            String::new(),
        ),
        "focus" => (
            "Focus",
            "moon",
            if v.get("on").and_then(|x| x.as_bool()).unwrap_or(false) {
                "Focus on".into()
            } else {
                "Focus off".into()
            },
            String::new(),
        ),
        "notice" => ("Glasswork", "info", s("title"), s("body")),
        "reminder" => ("Reminders", "bell", s("title"), String::new()),
        _ => return None,
    };
    let (source, icon, title, body) = out;
    if title.is_empty() {
        return None;
    }
    Some((source.to_string(), icon.to_string(), title, body))
}

/// Records an activity in the history (unless its kind is muted).
pub fn record(app: &AppHandle, v: &Value) {
    let state = app.state::<AppState>();
    let s = state.settings.read().clone();
    if !s.notifications.enabled {
        return;
    }
    let kind = v.get("kind").and_then(|x| x.as_str()).unwrap_or("");
    if s.notifications.muted.iter().any(|m| m == kind) {
        return;
    }
    let Some((source, icon, title, body)) = describe(v) else {
        return;
    };
    let id = state.notice_seq.fetch_add(1, Ordering::Relaxed);
    let n = json!({"id": id, "at": now_ms(), "kind": kind, "source": source, "icon": icon, "title": title, "body": body});
    {
        let mut list = state.notices.lock();
        list.push_front(n.clone());
        list.truncate(s.notifications.history_limit as usize);
    }
    let _ = app.emit("notice-added", n);
}

pub fn list(app: &AppHandle) -> Vec<Value> {
    app.state::<AppState>()
        .notices
        .lock()
        .iter()
        .cloned()
        .collect()
}

pub fn dismiss(app: &AppHandle, id: Option<u64>, source: Option<String>) {
    let state = app.state::<AppState>();
    {
        let mut list = state.notices.lock();
        match (id, source) {
            (Some(id), _) => list.retain(|n| n["id"].as_u64() != Some(id)),
            (None, Some(src)) => list.retain(|n| n["source"].as_str() != Some(src.as_str())),
            (None, None) => list.clear(),
        }
    }
    let _ = app.emit("notices", list(app));
}

/// Focus: the island stays quiet (only timers still alert); everything is
/// still recorded in the Notification Center. Windows' own Focus has no
/// public API, so this is Glasswork's own focus mode.
pub fn set_focus(app: &AppHandle, on: bool) {
    app.state::<AppState>().focus.store(on, Ordering::Relaxed);
    let _ = app.emit("focus", on);
    record(app, &json!({"kind": "focus", "on": on}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliders_are_not_notifications() {
        assert!(describe(&json!({"kind": "volume", "level": 0.5})).is_none());
        assert!(describe(&json!({"kind": "timer-start", "label": "x"})).is_none());
    }

    #[test]
    fn downloads_and_power_are_described() {
        let d = describe(&json!({"kind": "download-done", "name": "a.zip"})).unwrap();
        assert_eq!(d.2, "Download finished");
        assert_eq!(d.3, "a.zip");
        let p = describe(&json!({"kind": "power", "plugged": true, "percent": 81.0})).unwrap();
        assert_eq!(p.2, "Charging");
        assert_eq!(p.3, "81%");
    }
}
