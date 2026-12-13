//! Data behind the widget library that is not a continuous system feed:
//! installed games, photo folders, lyrics, sensors read on demand, the
//! reminder scheduler and gaming session tracking. Everything here is read
//! only, except reminders marking themselves as delivered.

use crate::state::AppState;
use glasswork_win as win;
use parking_lot::Mutex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

// ------------------------------------------------------------------ games

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub name: String,
    /// steam, epic
    pub store: String,
    /// What opens the game (a store URL).
    pub launch: String,
    /// Cover art on disk, if the store keeps one.
    pub cover: Option<String>,
    /// File whose icon represents the game.
    pub icon: Option<String>,
    pub install_dir: String,
    /// Last played (Unix seconds), when the store records it.
    pub last_played: Option<u64>,
}

/// Values of `"key"  "value"` pairs in a Valve KeyValues text file,
/// in order (nesting is flattened; good enough for manifests).
fn vdf_pairs(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        // `"key"  "value"` splits into ["", key, ws, value, ""].
        if parts.len() >= 5 {
            out.push((parts[1].to_lowercase(), parts[3].replace("\\\\", "\\")));
        }
    }
    out
}

fn steam_root() -> Option<PathBuf> {
    win::reg::get_string(win::reg::HKCU, r"Software\Valve\Steam", "SteamPath")
        .map(|p| PathBuf::from(p.replace('/', "\\")))
        .filter(|p| p.exists())
}

fn steam_cover(root: &Path, appid: &str) -> Option<String> {
    let cache = root.join("appcache").join("librarycache");
    // Older layout: <appid>_library_600x900.jpg; newer: <appid>\library_600x900.jpg
    // (possibly inside a hashed subfolder).
    for name in [
        format!("{appid}_library_600x900.jpg"),
        format!("{appid}_header.jpg"),
    ] {
        let p = cache.join(&name);
        if p.exists() {
            return Some(p.to_string_lossy().into());
        }
    }
    let dir = cache.join(appid);
    let want = ["library_600x900.jpg", "header.jpg", "library_header.jpg"];
    for w in want {
        let p = dir.join(w);
        if p.exists() {
            return Some(p.to_string_lossy().into());
        }
    }
    let rd = std::fs::read_dir(&dir).ok()?;
    for e in rd.flatten() {
        if e.path().is_dir() {
            for w in want {
                let p = e.path().join(w);
                if p.exists() {
                    return Some(p.to_string_lossy().into());
                }
            }
        }
    }
    None
}

fn steam_games() -> Vec<Game> {
    let Some(root) = steam_root() else {
        return Vec::new();
    };
    let mut libs = vec![root.clone()];
    if let Ok(t) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        for (k, v) in vdf_pairs(&t) {
            if k == "path" {
                let p = PathBuf::from(v);
                if !libs.contains(&p) {
                    libs.push(p);
                }
            }
        }
    }
    // Redistributables and tools that are not games.
    const SKIP: [&str; 6] = [
        "228980", "1070560", "1391110", "1628350", "1493710", "250820",
    ];
    let mut out = Vec::new();
    for lib in libs {
        let apps = lib.join("steamapps");
        let Ok(rd) = std::fs::read_dir(&apps) else {
            continue;
        };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let kv: HashMap<String, String> = vdf_pairs(&t).into_iter().collect();
            let (Some(id), Some(name)) = (kv.get("appid"), kv.get("name")) else {
                continue;
            };
            if SKIP.contains(&id.as_str()) || name.to_lowercase().contains("redistributable") {
                continue;
            }
            let dir = apps
                .join("common")
                .join(kv.get("installdir").cloned().unwrap_or_default());
            out.push(Game {
                id: format!("steam:{id}"),
                name: name.clone(),
                store: "steam".into(),
                launch: format!("steam://rungameid/{id}"),
                cover: steam_cover(&root, id),
                icon: None,
                install_dir: dir.to_string_lossy().into(),
                last_played: kv
                    .get("lastplayed")
                    .and_then(|v| v.parse().ok())
                    .filter(|v| *v > 0),
            });
        }
    }
    out
}

fn epic_games() -> Vec<Game> {
    let dir = PathBuf::from(win::expand_env(
        r"%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests",
    ));
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in rd.flatten() {
        if e.path().extension().and_then(|x| x.to_str()) != Some("item") {
            continue;
        }
        let Ok(v) = std::fs::read_to_string(e.path())
            .map_err(|_| ())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|_| ()))
        else {
            continue;
        };
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let (name, app, ns, item) = (
            s("DisplayName"),
            s("AppName"),
            s("CatalogNamespace"),
            s("CatalogItemId"),
        );
        if name.is_empty() || app.is_empty() {
            continue;
        }
        let loc = s("InstallLocation");
        let exe = s("LaunchExecutable");
        out.push(Game {
            id: format!("epic:{app}"),
            name,
            store: "epic".into(),
            launch: format!(
                "com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action=launch&silent=true"
            ),
            cover: None,
            icon: (!exe.is_empty()).then(|| Path::new(&loc).join(&exe).to_string_lossy().into()),
            install_dir: loc,
            last_played: None,
        });
    }
    out
}

static GAMES: LazyLock<Mutex<Option<(Instant, Vec<Game>)>>> = LazyLock::new(Default::default);

/// Installed Steam and Epic games, most recently played first (cached for
/// a minute).
pub fn games() -> Vec<Game> {
    if let Some((t, g)) = GAMES.lock().as_ref() {
        if t.elapsed() < Duration::from_secs(60) {
            return g.clone();
        }
    }
    let mut g = steam_games();
    g.extend(epic_games());
    g.sort_by(|a, b| {
        b.last_played
            .cmp(&a.last_played)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    *GAMES.lock() = Some((Instant::now(), g.clone()));
    g
}

// ----------------------------------------------------------------- photos

const IMAGE_EXT: [&str; 7] = ["jpg", "jpeg", "png", "webp", "gif", "bmp", "avif"];

/// Images in a folder (not recursive), newest first, at most `limit`.
pub fn photos(folder: &str, limit: usize) -> Vec<String> {
    let dir = PathBuf::from(win::expand_env(folder));
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut v: Vec<(SystemTime, String)> = rd
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| IMAGE_EXT.contains(&x.to_lowercase().as_str()))
        })
        .map(|e| {
            let t = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            (t, e.path().to_string_lossy().to_string())
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter()
        .take(limit.clamp(1, 2000))
        .map(|(_, p)| p)
        .collect()
}

// ----------------------------------------------------------------- lyrics

static LYRICS: LazyLock<Mutex<HashMap<String, Value>>> = LazyLock::new(Default::default);

fn enc(s: &str) -> String {
    glasswork_core::extensions::url_encode(s)
}

/// Synced lyrics from LRCLIB (free, no account). Only called when the user
/// turned on online lyrics in the widget; sends artist, title, album and
/// length. Returns {synced: [[ms, line]...], plain, found}.
pub fn lyrics(artist: &str, title: &str, album: &str, duration: f64) -> Result<Value, String> {
    let key = format!("{artist}\u{1}{title}").to_lowercase();
    if let Some(v) = LYRICS.lock().get(&key) {
        return Ok(v.clone());
    }
    win::com_init_mta();
    let mut url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}",
        enc(artist),
        enc(title)
    );
    if !album.is_empty() {
        url.push_str(&format!("&album_name={}", enc(album)));
    }
    if duration > 0.0 {
        url.push_str(&format!("&duration={}", duration.round()));
    }
    let raw = match win::http::get_string(&url) {
        Ok(t) => serde_json::from_str::<Value>(&t).unwrap_or(Value::Null),
        Err(e) if e.contains("404") => {
            // Retry without album and length, which often differ.
            let url = format!(
                "https://lrclib.net/api/search?artist_name={}&track_name={}",
                enc(artist),
                enc(title)
            );
            let t = win::http::get_string(&url)?;
            serde_json::from_str::<Value>(&t)
                .ok()
                .and_then(|v| v.as_array().and_then(|a| a.first().cloned()))
                .unwrap_or(Value::Null)
        }
        Err(e) => return Err(e),
    };
    let synced: Vec<Value> = raw
        .get("syncedLyrics")
        .and_then(|x| x.as_str())
        .map(parse_lrc)
        .unwrap_or_default()
        .into_iter()
        .map(|(ms, line)| json!([ms, line]))
        .collect();
    let plain = raw
        .get("plainLyrics")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let v = json!({
        "found": !synced.is_empty() || !plain.is_empty(),
        "synced": synced,
        "plain": plain,
        "instrumental": raw.get("instrumental").and_then(|x| x.as_bool()).unwrap_or(false),
    });
    let mut c = LYRICS.lock();
    if c.len() > 200 {
        c.clear();
    }
    c.insert(key, v.clone());
    Ok(v)
}

/// Parses `[mm:ss.xx] line` LRC text into (milliseconds, line).
pub fn parse_lrc(text: &str) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim();
        let mut stamps = Vec::new();
        while let Some(s) = rest.strip_prefix('[') {
            let Some(end) = s.find(']') else { break };
            let tag = &s[..end];
            let mut p = tag.split(':');
            if let (Some(m), Some(sec)) = (p.next(), p.next()) {
                if let (Ok(m), Ok(sec)) = (m.parse::<u64>(), sec.parse::<f64>()) {
                    stamps.push(m * 60_000 + (sec * 1000.0).round() as u64);
                }
            }
            rest = s[end + 1..].trim_start();
        }
        for t in stamps {
            out.push((t, rest.to_string()));
        }
    }
    out.sort_by_key(|(t, _)| *t);
    out
}

// -------------------------------------------------------------- reminders

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Delivers due reminders from every Reminders widget: an island alert and
/// a Notification Center entry, once. Reminder items are
/// `{ text, at: <unix ms>, done, notified }` in the widget's config.
pub fn deliver_reminders(app: &AppHandle) {
    let s = app.state::<AppState>().settings.read().clone();
    let now = now_ms();
    let mut due: Vec<(String, usize, String)> = Vec::new();
    let all = s
        .widgets
        .items
        .iter()
        .flat_map(|w| std::iter::once(w).chain(w.stack.iter()));
    for w in all.filter(|w| w.kind == "reminders") {
        if let Some(items) = w.config.get("items").and_then(|x| x.as_array()) {
            for (i, it) in items.iter().enumerate() {
                let at = it.get("at").and_then(|x| x.as_u64()).unwrap_or(0);
                let done = it.get("done").and_then(|x| x.as_bool()).unwrap_or(false);
                let sent = it
                    .get("notified")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false);
                // Not more than a day late (e.g. the PC was off).
                if at > 0 && at <= now && now - at < 86_400_000 && !done && !sent {
                    due.push((
                        w.id.clone(),
                        i,
                        it.get("text")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                    ));
                }
            }
        }
    }
    if due.is_empty() {
        return;
    }
    for (_, _, text) in &due {
        crate::services::activity(app, json!({"kind": "reminder", "title": text}));
    }
    let mut next = s.clone();
    let mark = |w: &mut glasswork_core::settings::WidgetInstance| {
        for (id, i, _) in &due {
            if &w.id == id {
                if let Some(it) = w.config.get_mut("items").and_then(|x| x.get_mut(*i)) {
                    it["notified"] = json!(true);
                }
            }
        }
    };
    for w in next.widgets.items.iter_mut() {
        mark(w);
        for m in w.stack.iter_mut() {
            mark(m);
        }
    }
    let _ = crate::apply::apply(app, next);
}

// --------------------------------------------------------- gaming session

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// A fullscreen app or game is in front right now.
    pub active: bool,
    /// Its name (from the executable).
    pub game: String,
    /// When the current session started (Unix ms), 0 when none.
    pub started: u64,
    /// Fullscreen time today, seconds (this run of Glasswork).
    pub today: u64,
    /// The previous session's length in seconds, and its game.
    pub last: u64,
    pub last_game: String,
}

static SESSION: LazyLock<Mutex<(Session, u32)>> = LazyLock::new(Default::default);

/// Called about every 2 s by the services loop.
pub fn track_session() {
    let fs = win::fullscreen::fullscreen_monitor().is_some();
    let mut g = SESSION.lock();
    let (s, day) = &mut *g;
    let today = (now_ms() / 86_400_000) as u32;
    if *day != today {
        *day = today;
        s.today = 0;
    }
    if fs {
        if !s.active {
            s.active = true;
            s.started = now_ms();
            s.game = win::winlist::foreground_info()
                .map(|(_, exe, _, title)| {
                    let name = crate::dock::pretty_exe_name(&exe);
                    if name.is_empty() {
                        title
                    } else {
                        name
                    }
                })
                .unwrap_or_default();
        }
        s.today += 2;
    } else if s.active {
        s.last = (now_ms().saturating_sub(s.started)) / 1000;
        s.last_game = std::mem::take(&mut s.game);
        s.active = false;
        s.started = 0;
    }
}

pub fn session() -> Session {
    SESSION.lock().0.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lrc_lines_are_timed_and_sorted() {
        let l = parse_lrc("[00:12.50] second\n[00:01.00][00:30.00] first and again\nno stamp\n");
        assert_eq!(
            l,
            vec![
                (1000, "first and again".into()),
                (12500, "second".into()),
                (30000, "first and again".into())
            ]
        );
    }

    #[test]
    fn steam_manifest_pairs() {
        let kv: HashMap<String, String> =
            vdf_pairs("\"AppState\"\n{\n\t\"appid\"\t\t\"570\"\n\t\"name\"\t\t\"Dota 2\"\n\t\"LastPlayed\"\t\t\"1700000000\"\n}")
                .into_iter()
                .collect();
        assert_eq!(kv.get("appid").map(String::as_str), Some("570"));
        assert_eq!(kv.get("name").map(String::as_str), Some("Dota 2"));
        assert_eq!(kv.get("lastplayed").map(String::as_str), Some("1700000000"));
    }
}
