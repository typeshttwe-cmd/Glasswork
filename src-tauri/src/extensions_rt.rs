//! Loading extension manifests and running their island modules.

use crate::state::AppState;
use glasswork_core::extensions::{IslandModuleDef, Manifest};
use glasswork_core::Settings;
use parking_lot::Mutex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedExtension {
    pub file: String,
    /// On, and (if it starts programs) approved in its current form.
    pub enabled: bool,
    /// Turned on by the user (may still wait for approval).
    pub switched_on: bool,
    /// Starts programs and has not been approved in its current form.
    pub needs_approval: bool,
    pub fingerprint: String,
    /// What it would start: shown when asking for approval.
    pub programs: Vec<String>,
    pub error: Option<String>,
    pub manifest: Option<Manifest>,
}

pub fn dir(app: &AppHandle) -> std::path::PathBuf {
    app.state::<AppState>().data_dir.join("extensions")
}

pub fn load_all(dir: &Path, s: &Settings) -> Vec<LoadedExtension> {
    let _ = std::fs::create_dir_all(dir);
    let mut out: Vec<LoadedExtension> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
        .map(|e| {
            let file = e.file_name().to_string_lossy().to_string();
            let parsed = std::fs::read_to_string(e.path())
                .map_err(|e| e.to_string())
                .and_then(|t| Manifest::parse(&t));
            let switched_on = !s.extensions.disabled.contains(&file);
            let (fingerprint, programs) = match &parsed {
                Ok(m) => (m.fingerprint(&file), m.programs()),
                Err(_) => (String::new(), Vec::new()),
            };
            let needs_approval =
                !programs.is_empty() && !s.extensions.approved.contains(&fingerprint);
            LoadedExtension {
                enabled: switched_on && parsed.is_ok() && !needs_approval,
                switched_on,
                needs_approval,
                fingerprint,
                programs,
                file,
                error: parsed.as_ref().err().cloned(),
                manifest: parsed.ok(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.file.cmp(&b.file));
    out
}

/// Writes the example extension on first run so users have a template.
pub fn write_example(dir: &Path) {
    let p = dir.join("example.json.disabled");
    if p.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(dir);
    let example = json!({
        "name": "Example extension",
        "version": "1.0",
        "description": "Rename this file to example.json to enable it.",
        "commands": [
            {"keyword": "wiki", "title": "Search Wikipedia", "target": "https://en.wikipedia.org/w/index.php?search={query}"},
            {"keyword": "yt", "title": "Search YouTube", "target": "https://www.youtube.com/results?search_query={query}"}
        ],
        "islandModules": [
            {"id": "ip", "title": "Hostname", "program": "hostname", "args": [], "intervalSecs": 300, "glyph": "◎"}
        ]
    });
    let _ = std::fs::write(p, serde_json::to_vec_pretty(&example).unwrap_or_default());
}

#[derive(Default)]
pub struct Modules {
    last_run: HashMap<String, Instant>,
    results: Arc<Mutex<HashMap<String, (String, bool)>>>,
    loaded_at: Option<Instant>,
    defs: Vec<IslandModuleDef>,
}

impl Modules {
    /// Runs due modules in the background; returns updates that finished
    /// since the last call.
    pub fn poll(&mut self, app: &AppHandle, s: &Settings) -> Vec<Value> {
        if self
            .loaded_at
            .map(|t| t.elapsed() > Duration::from_secs(30))
            .unwrap_or(true)
        {
            self.loaded_at = Some(Instant::now());
            self.defs = load_all(&dir(app), s)
                .into_iter()
                .filter(|e| e.enabled)
                .filter_map(|e| e.manifest)
                .flat_map(|m| m.island_modules)
                .collect();
        }
        for d in &self.defs {
            let due = self
                .last_run
                .get(&d.id)
                .map(|t| t.elapsed() >= Duration::from_secs(d.interval_secs))
                .unwrap_or(true);
            if !due {
                continue;
            }
            self.last_run.insert(d.id.clone(), Instant::now());
            let d = d.clone();
            let results = self.results.clone();
            std::thread::spawn(move || {
                let out = std::process::Command::new(&d.program)
                    .args(&d.args)
                    .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
                    .output();
                let text = match out {
                    Ok(o) => String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .take(80)
                        .collect(),
                    Err(e) => format!("error: {e}"),
                };
                results.lock().insert(d.id.clone(), (text, true));
            });
        }
        let mut updates = Vec::new();
        let mut r = self.results.lock();
        for (id, (text, fresh)) in r.iter_mut() {
            if *fresh {
                *fresh = false;
                if let Some(d) = self.defs.iter().find(|d| &d.id == id) {
                    updates
                        .push(json!({"id": id, "title": d.title, "glyph": d.glyph, "text": text}));
                }
            }
        }
        updates
    }
}
