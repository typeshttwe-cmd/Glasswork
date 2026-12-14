//! Spotlight search: apps, files, calculator, quick actions, custom and
//! extension commands, timers and web search. Results are ranked here;
//! the window only renders them and sends back the index to run.

use crate::extensions_rt;
use crate::state::AppState;
use glasswork_core::{calc, duration, extensions, fuzzy, units, Settings};
use glasswork_win as win;
use parking_lot::{Mutex, RwLock};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    Open { target: String, args: String },
    Copy { text: String },
    Builtin { name: String },
    Timer { secs: u64, label: String },
    Profile { name: String, template: bool },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub kind: String,
    pub title: String,
    pub subtitle: String,
    /// Shell parsing name for the icon protocol, or "glyph:<name>".
    pub icon: String,
    pub action: Action,
    /// Path that "reveal in Explorer" (Ctrl+Enter) opens, if any.
    pub reveal: Option<String>,
    /// Requires a second Enter to confirm.
    pub confirm: bool,
    #[serde(skip)]
    score: i32,
}

static LAST: LazyLock<Mutex<Vec<Item>>> = LazyLock::new(Default::default);

// ------------------------------------------------------------------ usage

static USAGE: LazyLock<Mutex<Option<HashMap<String, u32>>>> = LazyLock::new(Default::default);

fn usage_path(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().data_dir.join("usage.json")
}

fn usage_boost(app: &AppHandle, key: &str) -> i32 {
    let mut u = USAGE.lock();
    if u.is_none() {
        *u = Some(
            std::fs::read_to_string(usage_path(app))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default(),
        );
    }
    u.as_ref()
        .unwrap()
        .get(key)
        .map(|n| (*n as i32 * 25).min(250))
        .unwrap_or(0)
}

fn record_usage(app: &AppHandle, key: &str) {
    let mut u = USAGE.lock();
    let map = u.get_or_insert_with(Default::default);
    *map.entry(key.to_string()).or_default() += 1;
    if let Ok(b) = serde_json::to_vec(&*map) {
        let _ = std::fs::write(usage_path(app), b);
    }
}

// ------------------------------------------------------------- file index

struct FileIndex {
    files: Vec<(String, PathBuf, bool)>,
    built: Option<Instant>,
    building: bool,
}

static FILES: LazyLock<Arc<RwLock<FileIndex>>> = LazyLock::new(|| {
    Arc::new(RwLock::new(FileIndex {
        files: Vec::new(),
        built: None,
        building: false,
    }))
});

const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "$recycle.bin",
    "appdata",
    ".cache",
    "__pycache__",
];
const MAX_FILES: usize = 80_000;

fn walk(dir: &Path, depth: u32, out: &mut Vec<(String, PathBuf, bool)>) {
    if depth > 6 || out.len() >= MAX_FILES {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if out.len() >= MAX_FILES {
            return;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.')
            || name.starts_with('~')
            || name.eq_ignore_ascii_case("desktop.ini")
        {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let is_dir = ft.is_dir();
        out.push((name.to_lowercase(), e.path(), is_dir));
        if is_dir && !SKIP_DIRS.contains(&name.to_lowercase().as_str()) {
            walk(&e.path(), depth + 1, out);
        }
    }
}

/// Rebuilds the index in the background when it is older than 10 minutes.
pub fn refresh_files(s: &Settings, force: bool) {
    if !s.spotlight.search_files {
        return;
    }
    {
        let mut idx = FILES.write();
        let fresh = idx
            .built
            .map(|t| t.elapsed() < Duration::from_secs(600))
            .unwrap_or(false);
        if idx.building || (fresh && !force) {
            return;
        }
        idx.building = true;
    }
    let roots: Vec<PathBuf> = s
        .spotlight
        .file_roots
        .iter()
        .map(|r| PathBuf::from(win::expand_env(r)))
        .collect();
    let files = FILES.clone();
    std::thread::Builder::new()
        .name("file-index".into())
        .spawn(move || {
            let mut out = Vec::new();
            for r in roots {
                walk(&r, 0, &mut out);
            }
            let mut idx = files.write();
            idx.files = out;
            idx.built = Some(Instant::now());
            idx.building = false;
        })
        .ok();
}

// --------------------------------------------------------------- builtins

struct Builtin {
    name: &'static str,
    title: &'static str,
    subtitle: &'static str,
    keywords: &'static str,
    glyph: &'static str,
    confirm: bool,
}

const BUILTINS: &[Builtin] = &[
    Builtin {
        name: "lock",
        title: "Lock Screen",
        subtitle: "Lock this PC",
        keywords: "lock screen away",
        glyph: "lock",
        confirm: false,
    },
    Builtin {
        name: "sleep",
        title: "Sleep",
        subtitle: "Put the PC to sleep",
        keywords: "sleep suspend",
        glyph: "moon",
        confirm: false,
    },
    Builtin {
        name: "restart",
        title: "Restart",
        subtitle: "Restart Windows now",
        keywords: "restart reboot",
        glyph: "restart",
        confirm: true,
    },
    Builtin {
        name: "shutdown",
        title: "Shut Down",
        subtitle: "Turn off the PC now",
        keywords: "shut down shutdown power off turn off",
        glyph: "power",
        confirm: true,
    },
    Builtin {
        name: "signout",
        title: "Sign Out",
        subtitle: "Sign out of Windows",
        keywords: "sign out log off logout",
        glyph: "logout",
        confirm: true,
    },
    Builtin {
        name: "dark",
        title: "Toggle Dark Mode",
        subtitle: "Switch Windows between light and dark",
        keywords: "dark mode light mode theme appearance",
        glyph: "contrast",
        confirm: false,
    },
    Builtin {
        name: "empty-trash",
        title: "Empty Recycle Bin",
        subtitle: "Windows asks for confirmation",
        keywords: "empty recycle bin trash",
        glyph: "trash",
        confirm: false,
    },
    Builtin {
        name: "screenshot",
        title: "Take Screenshot",
        subtitle: "Open Snipping Tool capture",
        keywords: "screenshot capture snip screen",
        glyph: "camera",
        confirm: false,
    },
    Builtin {
        name: "control",
        title: "Control Center",
        subtitle: "Quick settings",
        keywords: "control center quick settings wifi bluetooth volume",
        glyph: "sliders",
        confirm: false,
    },
    Builtin {
        name: "dashboard",
        title: "Glasswork Settings",
        subtitle: "Customize everything",
        keywords: "glasswork settings preferences customize dashboard",
        glyph: "gear",
        confirm: false,
    },
    Builtin {
        name: "toggle-dock",
        title: "Show/Hide Dock",
        subtitle: "Glasswork",
        keywords: "dock toggle hide show",
        glyph: "dock",
        confirm: false,
    },
    Builtin {
        name: "toggle-island",
        title: "Show/Hide Dynamic Island",
        subtitle: "Glasswork",
        keywords: "island dynamic toggle hide show",
        glyph: "island",
        confirm: false,
    },
    Builtin {
        name: "toggle-widgets",
        title: "Show/Hide Widgets",
        subtitle: "Glasswork",
        keywords: "widgets toggle hide show desktop",
        glyph: "widgets",
        confirm: false,
    },
    Builtin {
        name: "reindex",
        title: "Rebuild File Index",
        subtitle: "Rescan the folders Spotlight searches",
        keywords: "reindex rebuild index files",
        glyph: "search",
        confirm: false,
    },
    Builtin {
        name: "quit",
        title: "Quit Glasswork",
        subtitle: "Restore the taskbar and exit",
        keywords: "quit exit glasswork close",
        glyph: "close",
        confirm: false,
    },
];

const SETTINGS_PAGES: &[(&str, &str, &str)] = &[
    (
        "Wi-Fi Settings",
        "ms-settings:network-wifi",
        "wifi wireless network internet",
    ),
    (
        "Bluetooth & Devices",
        "ms-settings:bluetooth",
        "bluetooth devices pair",
    ),
    (
        "Display Settings",
        "ms-settings:display",
        "display monitor resolution scale brightness",
    ),
    (
        "Sound Settings",
        "ms-settings:sound",
        "sound audio output input volume",
    ),
    (
        "Notifications & Focus",
        "ms-settings:notifications",
        "notifications focus do not disturb",
    ),
    (
        "Night Light",
        "ms-settings:nightlight",
        "night light blue light",
    ),
    (
        "Power & Battery",
        "ms-settings:powersleep",
        "power battery sleep energy saver",
    ),
    (
        "Installed Apps",
        "ms-settings:appsfeatures",
        "apps uninstall programs installed",
    ),
    (
        "Windows Update",
        "ms-settings:windowsupdate",
        "update windows update",
    ),
    (
        "Personalization",
        "ms-settings:personalization",
        "personalization background colors themes",
    ),
    (
        "Mouse Settings",
        "ms-settings:mousetouchpad",
        "mouse cursor pointer touchpad",
    ),
    (
        "Default Apps",
        "ms-settings:defaultapps",
        "default apps browser",
    ),
    (
        "Storage",
        "ms-settings:storagesense",
        "storage disk space cleanup",
    ),
    ("Task Manager", "taskmgr.exe", "task manager processes"),
];

fn best_score(q: &str, fields: &[&str]) -> Option<i32> {
    fields.iter().filter_map(|f| fuzzy::score(q, f)).max()
}

fn human_size(n: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", units[i])
    }
}

pub fn search(app: &AppHandle, query: &str) -> Vec<Item> {
    let state = app.state::<AppState>();
    let s = state.settings.read().clone();
    let q = query.trim();
    let mut items: Vec<Item> = Vec::new();
    if q.is_empty() {
        // With nothing typed: recently opened files, so Spotlight is useful
        // before the first key.
        if s.spotlight.recent_files {
            items = recent_files(6);
        }
        *LAST.lock() = items.clone();
        return items;
    }

    // Clipboard history: "clip" lists it, "clip foo" filters it.
    let lower_q = q.to_lowercase();
    if s.spotlight.clipboard_history && (lower_q == "clip" || lower_q.starts_with("clip ")) {
        let filter = lower_q
            .strip_prefix("clip")
            .unwrap_or("")
            .trim()
            .to_string();
        for (i, text) in state.clipboard.lock().iter().enumerate() {
            if !filter.is_empty() && !text.to_lowercase().contains(&filter) {
                continue;
            }
            let one_line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
            items.push(Item {
                kind: "clipboard".into(),
                title: one_line.chars().take(90).collect(),
                subtitle: format!(
                    "Clipboard  ·  {} characters  ·  Enter copies",
                    text.chars().count()
                ),
                icon: "glyph:copy".into(),
                action: Action::Copy { text: text.clone() },
                reveal: None,
                confirm: false,
                score: 3000 - i as i32,
            });
        }
        items.truncate(s.spotlight.max_results as usize);
        *LAST.lock() = items.clone();
        return items;
    }

    // Unit conversion.
    if s.spotlight.unit_conversion {
        if let Some(c) = units::convert(q) {
            let value = units::format_value(c.value);
            items.push(Item {
                kind: "calc".into(),
                title: format!("= {value} {}", c.unit),
                subtitle: format!("{}  ·  Enter copies the number", c.text),
                icon: "glyph:calc".into(),
                action: Action::Copy { text: value },
                reveal: None,
                confirm: false,
                score: 1950,
            });
        }
    }

    // Commands: settings + enabled extensions.
    let mut commands = s.spotlight.commands.clone();
    for ext in extensions_rt::load_all(&extensions_rt::dir(app), &s) {
        if let (true, Some(m)) = (ext.enabled, ext.manifest) {
            commands.extend(m.commands);
        }
    }
    if let Some((cmd, rest)) = extensions::match_command(q, &commands) {
        let target = extensions::expand_target(&cmd.target, rest);
        let args = extensions::expand_target(&cmd.args, rest);
        items.push(Item {
            kind: "command".into(),
            title: if rest.is_empty() {
                cmd.title.clone()
            } else {
                format!("{}: {rest}", cmd.title)
            },
            subtitle: target.clone(),
            icon: "glyph:command".into(),
            action: Action::Open { target, args },
            reveal: None,
            confirm: false,
            score: 2000,
        });
    }

    // Calculator.
    if s.spotlight.calculator {
        if let Some(v) = calc::evaluate(q) {
            let text = calc::format(v);
            items.push(Item {
                kind: "calc".into(),
                title: format!("= {text}"),
                subtitle: format!("{q}  ·  Enter copies the result"),
                icon: "glyph:calc".into(),
                action: Action::Copy {
                    text: text.replace(',', ""),
                },
                reveal: None,
                confirm: false,
                score: 1900,
            });
        }
    }

    // Timer: "timer 5m" / "5m timer".
    let lower = q.to_lowercase();
    let timer_arg = lower
        .strip_prefix("timer ")
        .or_else(|| lower.strip_suffix(" timer"))
        .map(|x| x.trim().to_string());
    if let Some(arg) = timer_arg {
        if let Some(secs) = duration::parse_duration_secs(&arg) {
            items.push(Item {
                kind: "timer".into(),
                title: format!("Start a {} timer", duration::format_clock(secs)),
                subtitle: "Counts down in the Dynamic Island".into(),
                icon: "glyph:timer".into(),
                action: Action::Timer {
                    secs,
                    label: "Timer".into(),
                },
                reveal: None,
                confirm: false,
                score: 1850,
            });
        }
    }

    // Apps.
    if s.spotlight.search_apps {
        let apps = state.apps.read().clone();
        for a in apps.iter() {
            if let Some(sc) = fuzzy::score(q, &a.name) {
                items.push(Item {
                    kind: "app".into(),
                    title: a.name.clone(),
                    subtitle: "Application".into(),
                    icon: a.target.clone(),
                    action: Action::Open {
                        target: a.target.clone(),
                        args: String::new(),
                    },
                    reveal: a.exe.clone(),
                    confirm: false,
                    score: sc + 200 + usage_boost(app, &a.target),
                });
            }
        }
    }

    // Built-in actions and Windows settings pages.
    // Lock, sleep, restart, shut down, sign out and the like can be turned
    // off as a group (Settings > Spotlight > System commands).
    for b in BUILTINS.iter().filter(|_| s.spotlight.system_commands) {
        if let Some(sc) = best_score(q, &[b.title, b.keywords]) {
            items.push(Item {
                kind: "action".into(),
                title: b.title.into(),
                subtitle: b.subtitle.into(),
                icon: format!("glyph:{}", b.glyph),
                action: Action::Builtin {
                    name: b.name.into(),
                },
                reveal: None,
                confirm: b.confirm,
                score: sc + usage_boost(app, b.name),
            });
        }
    }
    // Desktop profiles: switch layouts by name.
    // Saved profiles first, then ready-made ones not saved yet.
    let saved = s.profiles.iter().map(|p| (p.clone(), false));
    let ready = glasswork_core::profiles::templates(&s)
        .into_iter()
        .filter(|t| !s.profiles.iter().any(|p| p.name == t.name))
        .map(|p| (p, true));
    for (p, template) in saved.chain(ready) {
        if p.name == s.active_profile {
            continue;
        }
        if let Some(sc) = best_score(
            q,
            &[
                &p.name,
                &format!("profile {}", p.name),
                "desktop profile switch",
            ],
        ) {
            items.push(Item {
                kind: "action".into(),
                title: format!("Switch to {}", p.name),
                subtitle: if template {
                    "Desktop profile · ready-made".into()
                } else {
                    "Desktop profile".into()
                },
                icon: format!(
                    "glyph:{}",
                    if p.icon.is_empty() { "layers" } else { &p.icon }
                ),
                action: Action::Profile {
                    name: p.name.clone(),
                    template,
                },
                reveal: None,
                confirm: false,
                score: sc + 120,
            });
        }
    }
    for (title, uri, kw) in SETTINGS_PAGES {
        if let Some(sc) = best_score(q, &[title, kw]) {
            items.push(Item {
                kind: "setting".into(),
                title: (*title).into(),
                subtitle: "Windows Settings".into(),
                icon: "glyph:gear".into(),
                action: Action::Open {
                    target: (*uri).into(),
                    args: String::new(),
                },
                reveal: None,
                confirm: false,
                score: sc - 50 + usage_boost(app, uri),
            });
        }
    }

    // Commands by name (so users can discover keywords).
    for c in &commands {
        if let Some(sc) = best_score(q, &[&c.title]) {
            items.push(Item {
                kind: "command".into(),
                title: c.title.clone(),
                subtitle: format!("Type \"{} …\"", c.keyword),
                icon: "glyph:command".into(),
                action: Action::Open {
                    target: extensions::expand_target(&c.target, ""),
                    args: c.args.clone(),
                },
                reveal: None,
                confirm: false,
                score: sc - 100,
            });
        }
    }

    // Recently opened files.
    if s.spotlight.recent_files && q.chars().count() >= 2 {
        for mut it in recent_files(40) {
            if let Some(sc) = fuzzy::score(q, &it.title).filter(|sc| *sc >= 500) {
                it.score = sc - 300;
                items.push(it);
            }
        }
    }

    // Files.
    if s.spotlight.search_files && q.chars().count() >= 2 {
        refresh_files(&s, false);
        let idx = FILES.read();
        let mut hits: Vec<(i32, &PathBuf, bool)> = idx
            .files
            .iter()
            .filter_map(|(name, p, dir)| {
                fuzzy::score(q, name)
                    .filter(|sc| *sc >= 500)
                    .map(|sc| (sc, p, *dir))
            })
            .collect();
        hits.sort_by(|a, b| b.0.cmp(&a.0));
        for (sc, p, dir) in hits.into_iter().take(12) {
            let ps = p.to_string_lossy().to_string();
            let parent = p
                .parent()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            let size = if dir {
                None
            } else {
                std::fs::metadata(p).ok().map(|m| human_size(m.len()))
            };
            items.push(Item {
                kind: if dir { "folder".into() } else { "file".into() },
                title: p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                subtitle: match size {
                    Some(sz) => format!("{parent}  ·  {sz}"),
                    None => parent,
                },
                icon: ps.clone(),
                action: Action::Open {
                    target: ps.clone(),
                    args: String::new(),
                },
                reveal: Some(ps.clone()),
                confirm: false,
                score: sc - 350 + usage_boost(app, &ps),
            });
        }
    }

    items.sort_by(|a, b| b.score.cmp(&a.score));
    items.truncate(s.spotlight.max_results as usize);

    // Web search is always offered last.
    items.push(Item {
        kind: "web".into(),
        title: format!("Search the web for \u{201c}{q}\u{201d}"),
        subtitle: s
            .spotlight
            .web_search_url
            .split('/')
            .nth(2)
            .unwrap_or("web")
            .to_string(),
        icon: "glyph:globe".into(),
        action: Action::Open {
            target: extensions::expand_target(&s.spotlight.web_search_url, q),
            args: String::new(),
        },
        reveal: None,
        confirm: false,
        score: 0,
    });
    *LAST.lock() = items.clone();
    items
}

/// The newest entries of the Windows Recent folder (shortcuts Explorer and
/// the file dialogs create when a file is opened).
fn recent_files(limit: usize) -> Vec<Item> {
    let dir = PathBuf::from(win::expand_env("%APPDATA%\\Microsoft\\Windows\\Recent"));
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = rd
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .map(|x| x.eq_ignore_ascii_case("lnk"))
                .unwrap_or(false)
        })
        // Windows also records settings pages and app URIs (ms-settings…,
        // ms-gamingoverlay…); those are not files.
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            !(n.starts_with("ms-") || n.contains('=') || n.contains("://"))
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter()
        .take(limit)
        .map(|(_, p)| {
            let ps = p.to_string_lossy().to_string();
            let name = p
                .file_stem()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            Item {
                kind: "recent".into(),
                title: name,
                subtitle: "Recently opened".into(),
                icon: ps.clone(),
                action: Action::Open {
                    target: ps,
                    args: String::new(),
                },
                reveal: None,
                confirm: false,
                score: 0,
            }
        })
        .collect()
}

/// Runs result `index` of the last search. `alt` reveals files in
/// Explorer instead of opening them.
pub fn run(app: &AppHandle, index: usize, alt: bool) -> Result<String, String> {
    let item = LAST
        .lock()
        .get(index)
        .cloned()
        .ok_or("That result is no longer available")?;
    if alt {
        if let Some(p) = &item.reveal {
            return win::launch::reveal(p).map(|_| "revealed".into());
        }
    }
    match &item.action {
        Action::Open { target, args } => {
            record_usage(app, target);
            win::launch::open(target, args)?;
            Ok("opened".into())
        }
        Action::Copy { text } => {
            crate::commands::set_clipboard(text)?;
            Ok("copied".into())
        }
        Action::Timer { secs, label } => {
            crate::commands::start_timer(app, *secs, label);
            Ok("timer".into())
        }
        Action::Builtin { name } => {
            record_usage(app, name);
            crate::commands::run_builtin(app, name)
        }
        Action::Profile { name, template } => {
            crate::commands::profile_apply(app.clone(), name.clone(), Some(*template))?;
            Ok("profile".into())
        }
    }
}
