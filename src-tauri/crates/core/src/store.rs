//! Settings persistence with crash safety and recovery.
//!
//! * Writes go to `settings.json.tmp` and are renamed over `settings.json`,
//!   so a crash mid-write never leaves a truncated file.
//! * Before each write the previous good file is copied to
//!   `settings.json.bak`.
//! * On load, a file that does not parse is moved aside to
//!   `settings.corrupt-<n>.json` and the backup is tried, then defaults.
//! * Presets (named snapshots of the whole configuration) live in
//!   `presets/<name>.json`.

use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LoadSource {
    File,
    Backup,
    Defaults,
}

#[derive(Debug)]
pub struct Loaded {
    pub settings: Settings,
    pub source: LoadSource,
    /// Set when a damaged file was found and moved aside.
    pub recovered_from: Option<PathBuf>,
}

pub struct Store {
    dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetInfo {
    pub name: String,
    pub modified: u64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Keeps preset names safe as file names.
pub fn preset_file_name(name: &str) -> Option<String> {
    let clean: String = name
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        .collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() || clean.len() > 64 {
        None
    } else {
        Some(format!("{clean}.json"))
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> std::io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(dir.join("presets"))?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    fn backup_path(&self) -> PathBuf {
        self.dir.join("settings.json.bak")
    }

    fn parse(path: &Path) -> Result<Settings, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        // Editors such as Notepad may add a UTF-8 byte order mark.
        let mut s: Settings =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        s.sanitize();
        Ok(s)
    }

    pub fn load(&self) -> Loaded {
        let main = self.settings_path();
        let mut recovered_from = None;
        if main.exists() {
            match Self::parse(&main) {
                Ok(settings) => {
                    return Loaded {
                        settings,
                        source: LoadSource::File,
                        recovered_from,
                    }
                }
                Err(_) => {
                    let aside = self
                        .dir
                        .join(format!("settings.corrupt-{}.json", now_secs()));
                    if fs::rename(&main, &aside).is_ok() {
                        recovered_from = Some(aside);
                    }
                }
            }
        }
        if let Ok(settings) = Self::parse(&self.backup_path()) {
            let _ = self.save(&settings);
            return Loaded {
                settings,
                source: LoadSource::Backup,
                recovered_from,
            };
        }
        Loaded {
            settings: Settings::default(),
            source: LoadSource::Defaults,
            recovered_from,
        }
    }

    pub fn save(&self, settings: &Settings) -> std::io::Result<()> {
        let main = self.settings_path();
        if main.exists() && Self::parse(&main).is_ok() {
            let _ = fs::copy(&main, self.backup_path());
        }
        let json = serde_json::to_vec_pretty(settings).map_err(std::io::Error::other)?;
        write_atomic(&main, &json)
    }

    pub fn list_presets(&self) -> Vec<PresetInfo> {
        let mut out: Vec<PresetInfo> = fs::read_dir(self.dir.join("presets"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.extension()?.to_str()? != "json" {
                    return None;
                }
                let modified = e
                    .metadata()
                    .ok()?
                    .modified()
                    .ok()?
                    .duration_since(UNIX_EPOCH)
                    .ok()?
                    .as_secs();
                Some(PresetInfo {
                    name: p.file_stem()?.to_string_lossy().into_owned(),
                    modified,
                })
            })
            .collect();
        out.sort_by_key(|a| a.name.to_lowercase());
        out
    }

    pub fn save_preset(&self, name: &str, settings: &Settings) -> Result<(), String> {
        let file =
            preset_file_name(name).ok_or("Use letters, numbers, spaces, - or _ (max 64).")?;
        let json = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join("presets").join(file), &json).map_err(|e| e.to_string())
    }

    pub fn load_preset(&self, name: &str) -> Result<Settings, String> {
        let file = preset_file_name(name).ok_or("Invalid preset name.")?;
        Self::parse(&self.dir.join("presets").join(file))
    }

    pub fn delete_preset(&self, name: &str) -> Result<(), String> {
        let file = preset_file_name(name).ok_or("Invalid preset name.")?;
        fs::remove_file(self.dir.join("presets").join(file)).map_err(|e| e.to_string())
    }

    /// Parses an exported configuration. Accepts a full settings file.
    pub fn import(text: &str) -> Result<Settings, String> {
        let mut s: Settings = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("Not a Glasswork configuration: {e}"))?;
        s.sanitize();
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("glasswork-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn save_then_load() {
        let dir = temp_dir("save");
        let store = Store::new(&dir).unwrap();
        let mut s = Settings::default();
        s.dock.icon_size = 70.0;
        store.save(&s).unwrap();
        let l = store.load();
        assert_eq!(l.source, LoadSource::File);
        assert_eq!(l.settings.dock.icon_size, 70.0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn byte_order_mark_is_accepted() {
        let dir = temp_dir("bom");
        let store = Store::new(&dir).unwrap();
        let mut s = Settings::default();
        s.dock.icon_size = 66.0;
        let json = format!("\u{feff}{}", serde_json::to_string(&s).unwrap());
        fs::write(dir.join("settings.json"), json).unwrap();
        let l = store.load();
        assert_eq!(l.source, LoadSource::File);
        assert_eq!(l.settings.dock.icon_size, 66.0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_file_recovers_from_backup() {
        let dir = temp_dir("corrupt");
        let store = Store::new(&dir).unwrap();
        let mut s = Settings::default();
        s.dock.icon_size = 61.0;
        store.save(&s).unwrap();
        s.dock.icon_size = 62.0;
        store.save(&s).unwrap(); // backup now holds 61
        fs::write(store.settings_path(), b"{ not json").unwrap();
        let l = store.load();
        assert_eq!(l.source, LoadSource::Backup);
        assert_eq!(l.settings.dock.icon_size, 61.0);
        assert!(l.recovered_from.unwrap().exists());
        // The repaired file is good again.
        assert_eq!(store.load().source, LoadSource::File);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_everything_gives_defaults() {
        let dir = temp_dir("empty");
        let store = Store::new(&dir).unwrap();
        let l = store.load();
        assert_eq!(l.source, LoadSource::Defaults);
        assert_eq!(l.settings, Settings::default());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn presets_round_trip_and_names_are_safe() {
        let dir = temp_dir("presets");
        let store = Store::new(&dir).unwrap();
        let mut s = Settings::default();
        s.island.width = 222.0;
        store.save_preset("Night Mode", &s).unwrap();
        assert!(store.save_preset("../evil", &s).is_ok()); // sanitized to "evil"
        assert!(dir.join("presets").join("evil.json").exists());
        assert!(store.save_preset("///", &s).is_err());
        let names: Vec<_> = store.list_presets().into_iter().map(|p| p.name).collect();
        assert_eq!(names, vec!["evil", "Night Mode"]);
        assert_eq!(store.load_preset("Night Mode").unwrap().island.width, 222.0);
        store.delete_preset("Night Mode").unwrap();
        assert_eq!(store.list_presets().len(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
