//! Watches the Downloads folder for in-progress browser downloads (the
//! partial files browsers write: .crdownload, .part, .partial, .download,
//! .opdownload) and reports their size, speed and completion.
//!
//! Browsers do not publish the final size of a download anywhere outside
//! the browser, so progress is reported as bytes received and speed, not a
//! percentage.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

const PARTIAL: &[&str] = &["crdownload", "part", "partial", "download", "opdownload"];

struct Entry {
    size: u64,
    speed: f64,
    seen: Instant,
}

pub struct Watcher {
    dir: PathBuf,
    entries: HashMap<String, Entry>,
}

impl Watcher {
    pub fn new() -> Self {
        let dir = std::env::var("USERPROFILE")
            .map(|p| PathBuf::from(p).join("Downloads"))
            .unwrap_or_default();
        Self {
            dir,
            entries: HashMap::new(),
        }
    }

    fn display_name(file: &str) -> String {
        let stem = file.rsplit_once('.').map(|(a, _)| a).unwrap_or(file);
        if stem.starts_with("Unconfirmed ") {
            "Download".into()
        } else {
            stem.to_string()
        }
    }

    /// Scans the folder. Returns completion activities.
    pub fn poll(&mut self) -> Vec<Value> {
        let mut events = Vec::new();
        let mut present: HashMap<String, u64> = HashMap::new();
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
                if !PARTIAL.contains(&ext.as_str()) {
                    continue;
                }
                if let Ok(md) = e.metadata() {
                    present.insert(name, md.len());
                }
            }
        }
        let now = Instant::now();
        for (name, size) in &present {
            match self.entries.get_mut(name) {
                Some(en) => {
                    let dt = now.duration_since(en.seen).as_secs_f64().max(0.2);
                    let inst = size.saturating_sub(en.size) as f64 / dt;
                    en.speed = en.speed * 0.6 + inst * 0.4;
                    en.size = *size;
                    en.seen = now;
                }
                None => {
                    self.entries.insert(
                        name.clone(),
                        Entry {
                            size: *size,
                            speed: 0.0,
                            seen: now,
                        },
                    );
                }
            }
        }
        let gone: Vec<String> = self
            .entries
            .keys()
            .filter(|k| !present.contains_key(*k))
            .cloned()
            .collect();
        for name in gone {
            let en = self.entries.remove(&name).unwrap();
            // A partial file that disappeared after receiving data: the
            // browser renamed it to the final file (or the user cancelled).
            let finished = self.newest_file_since(en.seen);
            if let Some(final_name) = finished {
                events.push(json!({"kind": "download-done", "name": final_name}));
            } else if en.size > 0 {
                events.push(json!({"kind": "download-stopped", "name": Self::display_name(&name)}));
            }
        }
        events
    }

    fn newest_file_since(&self, since: Instant) -> Option<String> {
        let age_limit = since.elapsed().as_secs() + 5;
        let rd = std::fs::read_dir(&self.dir).ok()?;
        rd.flatten()
            .filter_map(|e| {
                let md = e.metadata().ok()?;
                if !md.is_file() {
                    return None;
                }
                let age = md.modified().ok()?.elapsed().ok()?.as_secs();
                (age <= age_limit).then(|| (age, e.file_name().to_string_lossy().to_string()))
            })
            .filter(|(_, n)| {
                let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
                !PARTIAL.contains(&ext.as_str())
            })
            .min_by_key(|(a, _)| *a)
            .map(|(_, n)| n)
    }

    pub fn active(&self) -> Vec<Value> {
        let mut v: Vec<Value> = self
            .entries
            .iter()
            .map(|(name, e)| json!({"name": Self::display_name(name), "received": e.size, "speed": e.speed}))
            .collect();
        v.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        v
    }
}
