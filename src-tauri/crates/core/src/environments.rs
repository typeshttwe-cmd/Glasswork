//! Desktop environments: Glasswork Classic, Caelestia and Serpantinum.
//!
//! An environment is a complete desktop: its shell (bar, panels, launcher),
//! look, wallpaper, widgets, Dock, menu bar, keyboard shortcuts, tiling and
//! workspace setup. The one in front lives in the normal settings plus
//! `Settings::mode`; the others are kept in `Shell::saved`. Switching saves
//! the one being left and restores the one being entered, so each keeps
//! its own configuration; an environment never used before starts from its
//! built-in defaults, built on the current settings.

use crate::keys::{self, Bind};
use crate::profiles::{self, DesktopProfile};
use crate::settings::{MenuBar, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ENVIRONMENTS: [&str; 3] = ["", "caelestia", "serpantinum"];

/// The key environments are saved under ("" is stored as "classic").
pub fn slot(env: &str) -> &str {
    if env.is_empty() {
        "classic"
    } else {
        env
    }
}

pub fn label(env: &str) -> &'static str {
    match env {
        "caelestia" => "Caelestia",
        "serpantinum" => "Serpantinum",
        _ => "Glasswork Classic",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Shell {
    /// "" (Glasswork Classic), "caelestia" or "serpantinum".
    pub environment: String,
    /// Windows mode: the plain Windows desktop. Glasswork keeps running in
    /// the tray but shows nothing, takes no keys and moves no windows.
    /// `environment` stays what it was, to return to.
    pub windows_mode: bool,
    /// Switches between Windows mode and the last desktop. A normal
    /// system hotkey, so it works even without the keyboard hook.
    pub mode_hotkey: String,
    /// Master switch for the shortcut layer (Win+1…0 and the rest).
    pub shortcuts: bool,
    /// Shortcuts rest while a fullscreen app or game is in front.
    pub pause_in_fullscreen: bool,
    /// Environments not in front, by `slot` name.
    pub saved: BTreeMap<String, EnvState>,
    /// The workspace in front when Glasswork last ran (0-based).
    pub last_workspace: usize,
}

impl Default for Shell {
    fn default() -> Self {
        Shell {
            environment: String::new(),
            windows_mode: false,
            mode_hotkey: "Ctrl+Alt+Shift+W".into(),
            shortcuts: true,
            pause_in_fullscreen: true,
            saved: BTreeMap::new(),
            last_workspace: 0,
        }
    }
}

/// Everything an environment keeps for itself.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvState {
    pub profile: DesktopProfile,
    pub menubar: MenuBar,
    pub control_tiles: Vec<String>,
    pub hide_taskbar: bool,
    pub mode: Mode,
}

/// Per-environment shell settings (live in `Settings::mode`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Mode {
    pub binds: Vec<Bind>,
    pub wm: Wm,
    pub workspaces: Workspaces,
    /// "dynamic" (Material You from the wallpaper) or a preset id.
    pub scheme: String,
    /// Light variant of the scheme.
    pub scheme_light: bool,
    /// Caelestia's rounded frame around the screen edges.
    pub frame: bool,
    /// Frame thickness in px (Caelestia: 10).
    pub frame_thickness: f64,
    /// Bar thickness in px (Caelestia's side bar width, Serpantinum's
    /// top bar height).
    pub bar_size: f64,
    /// Serpantinum bar style: "modular" (separate pills), "fill" (edge to
    /// edge, rounding into the screen) or "solid".
    pub bar_style: String,
    /// Workspace indicator: "pills", "numbers" or "dots".
    pub workspace_style: String,
    /// Global corner radius of shell panels, px.
    pub radius: f64,
    /// Hide the Windows taskbar while this environment runs (restored on
    /// exit, crash or switching back).
    pub hide_taskbar: bool,
    /// Panel transparency 0..1 (1 = opaque).
    pub opacity: f64,
}

impl Default for Mode {
    fn default() -> Self {
        mode_for("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Wm {
    /// Automatic tiling of new and existing windows.
    pub tiling: bool,
    /// "dwindle", "master", "columns", "grid" or "monocle".
    pub layout: String,
    pub gaps_in: i32,
    pub gaps_out: i32,
    /// Share of the first tile (0.15–0.85).
    pub ratio: f32,
    /// Colour the focused window's frame.
    pub borders: bool,
    /// Frame colour ("" = the scheme's primary).
    pub border_color: String,
    /// "default", "round", "small" or "square".
    pub corners: String,
    /// Animate windows into their tiles.
    pub animate: bool,
    pub rules: Vec<Rule>,
}

impl Default for Wm {
    fn default() -> Self {
        Wm {
            tiling: false,
            layout: "dwindle".into(),
            gaps_in: 10,
            gaps_out: 12,
            ratio: 0.5,
            borders: false,
            border_color: String::new(),
            corners: "default".into(),
            animate: true,
            rules: default_rules(),
        }
    }
}

/// An application-specific window rule.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Rule {
    /// "exe" (file name), "class" or "title".
    pub field: String,
    /// Case-insensitive; `*` matches anything ("*.tmp", "Picture-in-*").
    pub pattern: String,
    /// "float", "tile", "ignore", "pin" or "workspace N".
    pub action: String,
}

fn default_rules() -> Vec<Rule> {
    let r = |field: &str, pattern: &str, action: &str| Rule {
        field: field.into(),
        pattern: pattern.into(),
        action: action.into(),
    };
    vec![
        r("class", "#32770", "float"),
        r("title", "Picture-in-picture", "float"),
        r("title", "Picture in picture", "float"),
        r("exe", "calculator*", "float"),
        r("exe", "steamwebhelper.exe", "float"),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Workspaces {
    /// Names shown in indicators and the overview (empty = number).
    pub names: Vec<String>,
    /// Workspace indicators always shown (more appear as they are used).
    pub shown: u8,
    /// Going to a workspace that does not exist yet creates it.
    pub auto_create: bool,
    /// Windows' slide animation when switching.
    pub animate: bool,
    /// Moving a window to a workspace also goes there.
    pub follow: bool,
    /// Return to the last workspace when Glasswork starts.
    pub restore_last: bool,
}

impl Default for Workspaces {
    fn default() -> Self {
        Workspaces {
            names: vec![],
            shown: 5,
            auto_create: true,
            animate: true,
            follow: true,
            restore_last: true,
        }
    }
}

/// The built-in shell settings of an environment.
pub fn mode_for(env: &str) -> Mode {
    let base = Mode {
        binds: keys::defaults(env),
        wm: Wm::default(),
        workspaces: Workspaces::default(),
        scheme: "dynamic".into(),
        scheme_light: false,
        frame: false,
        frame_thickness: 10.0,
        bar_size: 40.0,
        bar_style: "modular".into(),
        workspace_style: "pills".into(),
        radius: 16.0,
        hide_taskbar: false,
        opacity: 0.86,
    };
    match env {
        "caelestia" => Mode {
            wm: Wm {
                tiling: true,
                gaps_in: 10,
                gaps_out: 10,
                borders: true,
                corners: "round".into(),
                ..Wm::default()
            },
            frame: true,
            bar_size: 48.0,
            workspace_style: "pills".into(),
            radius: 25.0,
            hide_taskbar: true,
            opacity: 0.88,
            ..base
        },
        "serpantinum" => Mode {
            wm: Wm {
                tiling: true,
                layout: "master".into(),
                ratio: 0.55,
                gaps_in: 8,
                gaps_out: 8,
                borders: true,
                corners: "small".into(),
                ..Wm::default()
            },
            workspaces: Workspaces {
                shown: 8,
                ..Workspaces::default()
            },
            scheme: "catppuccin-mocha".into(),
            bar_size: 40.0,
            bar_style: "modular".into(),
            workspace_style: "pills".into(),
            radius: 10.0,
            hide_taskbar: true,
            opacity: 0.92,
            ..base
        },
        _ => base,
    }
}

impl Shell {
    /// The desktop mode in front: "windows", "classic", "caelestia" or
    /// "serpantinum".
    pub fn mode(&self) -> &str {
        if self.windows_mode {
            "windows"
        } else {
            slot(&self.environment)
        }
    }
}

/// The settings as they apply right now. In Windows mode everything that
/// shows on the desktop, takes keys or moves windows is off; the stored
/// settings are not touched, so leaving Windows mode brings back exactly
/// what was there.
pub fn effective(s: &Settings) -> std::borrow::Cow<'_, Settings> {
    if !s.shell.windows_mode {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut e = s.clone();
    e.menubar.enabled = false;
    e.island.enabled = false;
    e.dock.enabled = false;
    e.widgets.enabled = false;
    e.shell.environment.clear();
    e.mode.binds.clear();
    e.mode.wm.tiling = false;
    e.mode.hide_taskbar = false;
    if e.wallpaper.mode == crate::settings::WallpaperMode::Animated {
        e.wallpaper.mode = crate::settings::WallpaperMode::Unmanaged;
    }
    std::borrow::Cow::Owned(e)
}

/// Switches to a desktop mode ("" counts as "classic"). Returns false when
/// it is already in front or unknown.
pub fn set_mode(s: &mut Settings, mode: &str) -> bool {
    let mode = if mode.is_empty() { "classic" } else { mode };
    if !keys::MODES.contains(&mode) || s.shell.mode() == mode {
        return false;
    }
    if mode == "windows" {
        s.shell.windows_mode = true;
        return true;
    }
    s.shell.windows_mode = false;
    switch(s, if mode == "classic" { "" } else { mode });
    true
}

/// Saves the environment in front.
pub fn capture(s: &Settings) -> EnvState {
    EnvState {
        profile: profiles::capture(s, label(&s.shell.environment), "layers"),
        menubar: s.menubar.clone(),
        control_tiles: s.control_center.tiles.clone(),
        hide_taskbar: s.dock.hide_taskbar,
        mode: s.mode.clone(),
    }
}

/// Puts a saved environment in front (the active desktop profile name is
/// kept: environments are not profiles).
pub fn restore(s: &mut Settings, e: &EnvState) {
    let active = s.active_profile.clone();
    profiles::apply(s, &e.profile);
    s.active_profile = active;
    s.dock.hide_taskbar = e.hide_taskbar;
    s.menubar = e.menubar.clone();
    if !e.control_tiles.is_empty() {
        s.control_center.tiles = e.control_tiles.clone();
    }
    s.mode = e.mode.clone();
}

/// An environment's first-run state, built on the current settings: its
/// theme, its desktop profile, its own shell replacing the Glasswork menu
/// bar and island.
pub fn initial(s: &Settings, env: &str) -> EnvState {
    let mut t = s.clone();
    if let Some(p) = profiles::templates(s)
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(label(env)))
    {
        profiles::apply(&mut t, &p);
    }
    let mut e = capture(&t);
    e.mode = mode_for(env);
    if !env.is_empty() {
        e.menubar.enabled = false;
        e.profile.island.enabled = false;
        // Caelestia has no dock (launcher, bar and overview instead);
        // Serpantinum keeps a floating one along the bottom.
        e.profile.dock.enabled = env == "serpantinum";
    }
    e
}

/// Switches to `env`. Returns false when it is already in front or
/// unknown.
pub fn switch(s: &mut Settings, env: &str) -> bool {
    if !ENVIRONMENTS.contains(&env) || s.shell.environment == env {
        return false;
    }
    let leaving = s.shell.environment.clone();
    let saved = capture(s);
    let next = s
        .shell
        .saved
        .remove(slot(env))
        .unwrap_or_else(|| initial(s, env));
    s.shell.saved.insert(slot(&leaving).to_string(), saved);
    restore(s, &next);
    s.shell.environment = env.to_string();
    true
}

/// Forgets an environment's saved state, so it starts fresh next time.
pub fn reset(s: &mut Settings, env: &str) {
    if s.shell.environment == env {
        let fresh = initial(s, env);
        restore(s, &fresh);
    } else {
        s.shell.saved.remove(slot(env));
    }
}

/// Matches `text` against a rule pattern (case-insensitive, `*` wildcard).
pub fn glob(pattern: &str, text: &str) -> bool {
    let p = pattern.to_lowercase();
    let t = text.to_lowercase();
    if !p.contains('*') {
        return p == t;
    }
    let parts: Vec<&str> = p.split('*').collect();
    let mut pos = 0;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        match t[pos..].find(part) {
            Some(at) => {
                if i == 0 && at != 0 {
                    return false;
                }
                pos += at + part.len();
            }
            None => return false,
        }
    }
    parts.last().is_none_or(|l| l.is_empty() || t.ends_with(l))
}

/// The first rule action matching a window, if any.
pub fn rule_for<'a>(rules: &'a [Rule], exe: &str, class: &str, title: &str) -> Option<&'a str> {
    rules.iter().find_map(|r| {
        let v = match r.field.as_str() {
            "exe" => exe,
            "class" => class,
            "title" => title,
            _ => return None,
        };
        glob(&r.pattern, v).then_some(r.action.as_str())
    })
}

/// Keeps shell settings in range (called by `Settings::sanitize`).
pub fn sanitize(s: &mut Settings) {
    if !ENVIRONMENTS.contains(&s.shell.environment.as_str()) {
        s.shell.environment.clear();
    }
    s.shell
        .saved
        .retain(|k, _| matches!(k.as_str(), "classic" | "caelestia" | "serpantinum"));
    if s.shell.mode_hotkey.trim().is_empty() {
        s.shell.mode_hotkey = Shell::default().mode_hotkey;
    }
    // Version 4: the Super key and Caelestia's own key table.
    if s.version < 4 {
        let env = s.shell.environment.clone();
        keys::upgrade_v3(&env, &mut s.mode.binds);
        for (k, e) in s.shell.saved.iter_mut() {
            keys::upgrade_v3(if k == "classic" { "" } else { k }, &mut e.mode.binds);
        }
    }
    let fix = |m: &mut Mode| {
        m.binds
            .retain(|b| keys::parse(&b.keys).is_some() && keys::valid_action(&b.action));
        let w = &mut m.wm;
        if !crate::tiling::LAYOUTS.contains(&w.layout.as_str()) {
            w.layout = "dwindle".into();
        }
        w.gaps_in = w.gaps_in.clamp(0, 64);
        w.gaps_out = w.gaps_out.clamp(0, 96);
        if !w.ratio.is_finite() {
            w.ratio = 0.5;
        }
        w.ratio = w.ratio.clamp(0.15, 0.85);
        if !matches!(w.corners.as_str(), "default" | "round" | "small" | "square") {
            w.corners = "default".into();
        }
        w.rules.retain(|r| {
            matches!(r.field.as_str(), "exe" | "class" | "title")
                && !r.pattern.trim().is_empty()
                && (matches!(r.action.as_str(), "float" | "tile" | "ignore" | "pin")
                    || r.action
                        .strip_prefix("workspace ")
                        .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=20).contains(&n))))
        });
        let ws = &mut m.workspaces;
        ws.shown = ws.shown.clamp(1, 10);
        ws.names.truncate(20);
        for n in &mut ws.names {
            *n = n.chars().take(24).collect();
        }
        m.frame_thickness = m.frame_thickness.clamp(0.0, 32.0);
        m.bar_size = m.bar_size.clamp(28.0, 72.0);
        m.radius = m.radius.clamp(0.0, 40.0);
        m.opacity = m.opacity.clamp(0.3, 1.0);
        if !matches!(m.bar_style.as_str(), "modular" | "fill" | "solid") {
            m.bar_style = "modular".into();
        }
        if !matches!(m.workspace_style.as_str(), "pills" | "numbers" | "dots") {
            m.workspace_style = "pills".into();
        }
        if m.scheme.trim().is_empty() {
            m.scheme = "dynamic".into();
        }
    };
    fix(&mut s.mode);
    for e in s.shell.saved.values_mut() {
        fix(&mut e.mode);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_round_trips_each_environments_own_state() {
        let mut s = Settings::default();
        s.wallpaper.static_path = "C:\\classic.jpg".into();
        s.menubar.height = 33.0;
        let classic_binds = s.mode.binds.clone();

        assert!(switch(&mut s, "caelestia"));
        assert_eq!(s.shell.environment, "caelestia");
        assert!(!s.menubar.enabled, "the Caelestia bar replaces the menu bar");
        assert!(!s.island.enabled);
        assert!(!s.dock.enabled, "Caelestia has no dock");
        assert!(s.mode.wm.tiling);
        assert!(s.mode.frame);
        assert_eq!(s.appearance.style, "caelestia");
        // Change something that belongs to Caelestia only.
        s.mode.wm.layout = "grid".into();
        s.wallpaper.static_path = "C:\\cae.jpg".into();

        assert!(switch(&mut s, "serpantinum"));
        assert!(s.dock.enabled, "Serpantinum keeps a dock");
        assert_eq!(s.mode.wm.layout, "master");
        assert_eq!(s.appearance.style, "serpantinum");

        assert!(switch(&mut s, ""));
        assert_eq!(s.wallpaper.static_path, "C:\\classic.jpg");
        assert_eq!(s.menubar.height, 33.0);
        assert!(s.menubar.enabled);
        assert_eq!(s.mode.binds, classic_binds);
        assert!(!s.mode.wm.tiling);

        assert!(switch(&mut s, "caelestia"));
        assert_eq!(s.mode.wm.layout, "grid", "Caelestia kept its layout");
        assert_eq!(s.wallpaper.static_path, "C:\\cae.jpg");
        assert!(!switch(&mut s, "caelestia"), "already in front");
        assert!(!switch(&mut s, "plasma"), "unknown");
        assert_eq!(s.shell.saved.len(), 2);
    }

    #[test]
    fn windows_mode_turns_everything_off_and_back() {
        let mut s = Settings::default();
        assert!(set_mode(&mut s, "caelestia"));
        let before = s.clone();
        assert!(set_mode(&mut s, "windows"));
        assert_eq!(s.shell.mode(), "windows");
        let e = effective(&s);
        assert!(!e.menubar.enabled && !e.island.enabled && !e.dock.enabled && !e.widgets.enabled);
        assert!(e.shell.environment.is_empty() && e.mode.binds.is_empty());
        assert!(!e.mode.wm.tiling && !e.mode.hide_taskbar);
        assert!(!set_mode(&mut s, "windows"), "already there");
        assert!(set_mode(&mut s, "caelestia"));
        assert_eq!(s, before, "exactly what was there");
    }

    #[test]
    fn every_mode_change_lands_in_one_clean_state() {
        let modes = keys::MODES;
        for from in modes {
            for to in modes {
                let mut s = Settings::default();
                set_mode(&mut s, from);
                set_mode(&mut s, to);
                assert_eq!(s.shell.mode(), to, "{from} -> {to}");
                let e = effective(&s);
                // Never two bars, never shortcuts without a desktop.
                assert!(!(e.menubar.enabled && !e.shell.environment.is_empty()), "{from} -> {to}");
                assert_eq!(e.mode.binds.is_empty(), to == "windows", "{from} -> {to}");
            }
        }
        assert!(!set_mode(&mut Settings::default(), "plasma"));
    }

    #[test]
    fn version_3_files_gain_the_super_key() {
        let mut s = Settings::default();
        switch(&mut s, "caelestia");
        s.mode.binds = vec![Bind {
            keys: "Win+Alt+Q".into(),
            action: "close".into(),
        }];
        s.version = 3;
        s.sanitize();
        assert!(s.mode.binds.iter().any(|b| b.keys == "Win" && b.action == "launcher"));
        let n = s.mode.binds.len();
        // Removing it later is the user's choice and stays.
        s.mode.binds.retain(|b| b.keys != "Win");
        s.sanitize();
        assert_eq!(s.mode.binds.len(), n - 1);
    }

    #[test]
    fn switching_keeps_the_active_profile_name() {
        let mut s = Settings::default();
        s.active_profile = "Work".into();
        switch(&mut s, "serpantinum");
        assert_eq!(s.active_profile, "Work");
    }

    #[test]
    fn reset_forgets_saved_state() {
        let mut s = Settings::default();
        switch(&mut s, "caelestia");
        s.mode.wm.layout = "grid".into();
        switch(&mut s, "");
        reset(&mut s, "caelestia");
        switch(&mut s, "caelestia");
        assert_eq!(s.mode.wm.layout, "dwindle");
    }

    #[test]
    fn globs_and_rules() {
        assert!(glob("calculator*", "CalculatorApp.exe"));
        assert!(glob("*.tmp", "a.tmp"));
        assert!(glob("Picture-in-*", "picture-in-picture"));
        assert!(!glob("*.tmp", "a.tmpx"));
        assert!(glob("#32770", "#32770"));
        assert!(!glob("code.exe", "vscode.exe"));
        let r = Wm::default().rules;
        assert_eq!(rule_for(&r, "x.exe", "#32770", "Save as"), Some("float"));
        assert_eq!(rule_for(&r, "code.exe", "Chrome_WidgetWin_1", "main.rs"), None);
    }

    #[test]
    fn sanitize_drops_bad_binds_and_clamps() {
        let mut s = Settings::default();
        s.shell.environment = "kde".into();
        s.mode.binds.push(Bind {
            keys: "Q".into(),
            action: "close".into(),
        });
        s.mode.binds.push(Bind {
            keys: "Win+Z".into(),
            action: "rm -rf".into(),
        });
        s.mode.wm.gaps_in = 999;
        s.mode.wm.ratio = f32::NAN;
        s.mode.wm.rules.push(Rule {
            field: "exe".into(),
            pattern: "x".into(),
            action: "explode".into(),
        });
        let rules = s.mode.wm.rules.len();
        sanitize(&mut s);
        assert_eq!(s.shell.environment, "");
        assert_eq!(s.mode.binds, keys::defaults(""));
        assert_eq!(s.mode.wm.gaps_in, 64);
        assert_eq!(s.mode.wm.ratio, 0.5);
        assert_eq!(s.mode.wm.rules.len(), rules - 1);
    }
}
