//! Keyboard shortcuts of the desktop environments: parsing "Win+Shift+3",
//! the action vocabulary and each environment's defaults.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const WIN: u8 = 1;
pub const CTRL: u8 = 2;
pub const ALT: u8 = 4;
pub const SHIFT: u8 = 8;

/// The "key" of the bare Super bind ("Win"): the Win key pressed and
/// released on its own.
pub const SUPER_TAP: u16 = 0x5B;
/// Mouse wheel steps, as pseudo keys outside the virtual-key range.
pub const WHEEL_UP: u16 = 0x100;
pub const WHEEL_DOWN: u16 = 0x101;

/// Programs the "app" action can start. A fixed list, so an imported
/// settings file can never bind a key to an arbitrary command.
pub const APPS: [&str; 6] = ["terminal", "browser", "editor", "files", "sound", "taskmanager"];
/// Desktop modes the "mode" action can switch to.
pub const MODES: [&str; 4] = ["windows", "classic", "caelestia", "serpantinum"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Bind {
    /// "Win+Shift+3", "Win+Tab", "Win+Alt+Left"…
    pub keys: String,
    /// See `ACTIONS`; some take an argument ("workspace 3", "focus left").
    pub action: String,
}

/// Every action a shortcut can run, with a description for the editor.
pub const ACTIONS: [(&str, &str); 44] = [
    ("workspace N", "Go to workspace N (created when missing)"),
    ("movetoworkspace N", "Move the window to workspace N and follow it"),
    ("movetoworkspacesilent N", "Move the window to workspace N and stay"),
    ("workspace prev", "Previous workspace"),
    ("workspace next", "Next workspace"),
    ("movetoworkspace prev", "Move the window one workspace left"),
    ("movetoworkspace next", "Move the window one workspace right"),
    ("overview", "Workspace overview"),
    ("focus DIR", "Focus the window left/right/up/down"),
    ("movewindow DIR", "Swap the window with its neighbour"),
    ("togglefloating", "Float or tile the window"),
    ("fullscreen", "Fullscreen the window"),
    ("maximize", "Maximize or restore the window"),
    ("center", "Center the window"),
    ("resize +", "Grow the first tile"),
    ("resize -", "Shrink the first tile"),
    ("layout next", "Next tiling layout"),
    ("togglegroup", "Group the window with its neighbour, or ungroup"),
    ("cyclegroup", "Next window of the group"),
    ("togglespecial", "Show or hide the special workspace"),
    ("movetospecial", "Send the window to the special workspace"),
    ("pin", "Show the window on every workspace"),
    ("close", "Close the window"),
    ("launcher", "Open the launcher"),
    ("dashboard", "Open the dashboard"),
    ("sidebar", "Open the side panel"),
    ("clipboard", "Clipboard history"),
    ("wallpapers", "Wallpaper picker"),
    ("session", "Power menu"),
    ("lock", "Lock the PC"),
    ("panels", "Open the launcher and the dashboard together"),
    ("ungroup", "Take the window out of its group"),
    ("movefromspecial", "Bring the window back from the special workspace"),
    ("pip", "Small pinned window in the bottom right corner"),
    ("dragwindow", "Move the window under the pointer (mouse button)"),
    ("dragresize", "Resize the window under the pointer (mouse button)"),
    ("media toggle", "Play or pause"),
    ("media next", "Next track"),
    ("media prev", "Previous track"),
    ("volume mute", "Mute or unmute"),
    ("app NAME", "Open terminal, browser, editor, files, sound or taskmanager"),
    ("mode NAME", "Switch to windows, classic, caelestia or serpantinum"),
    ("startmenu", "Open the Windows Start menu"),
    ("none", "Do nothing (blocks Windows' own shortcut)"),
];

/// Actions that run again while their keys are held, as in Caelestia.
/// Everything else runs once per press.
pub fn repeats(action: &str) -> bool {
    let mut it = action.split_whitespace();
    matches!(
        (it.next(), it.next()),
        (Some("resize" | "focus"), _)
            | (Some("workspace" | "movetoworkspace"), Some("prev" | "next"))
    )
}

/// Shortcuts that keep working while a fullscreen game has the rest of the
/// keyboard: changing workspace, with Win held. Without Win the keys could
/// be the game's own.
pub fn works_in_games(mods: u8, action: &str) -> bool {
    mods & WIN != 0 && action.split_whitespace().next() == Some("workspace")
}

/// Virtual-key code of a key name ("3", "Q", "Tab", "Left", "F5"…).
pub fn vk(name: &str) -> Option<u16> {
    let n = name.trim();
    let up = n.to_ascii_uppercase();
    if up.len() == 1 {
        let c = up.as_bytes()[0];
        if c.is_ascii_digit() || c.is_ascii_uppercase() {
            return Some(c as u16);
        }
    }
    if let Some(f) = up.strip_prefix('F') {
        if let Ok(k) = f.parse::<u16>() {
            if (1..=24).contains(&k) {
                return Some(0x6F + k);
            }
        }
    }
    Some(match up.as_str() {
        "TAB" => 0x09,
        "ENTER" | "RETURN" => 0x0D,
        "SPACE" => 0x20,
        "ESC" | "ESCAPE" => 0x1B,
        "BACKSPACE" => 0x08,
        "DELETE" | "DEL" => 0x2E,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "PLUS" | "=" => 0xBB,
        "MINUS" | "-" => 0xBD,
        "COMMA" | "," => 0xBC,
        "PERIOD" | "." => 0xBE,
        "SLASH" | "/" => 0xBF,
        "`" | "GRAVE" => 0xC0,
        "\\" | "BACKSLASH" => 0xDC,
        "LMB" => 0x01,
        "RMB" => 0x02,
        "MMB" => 0x04,
        "WHEELUP" => WHEEL_UP,
        "WHEELDOWN" => WHEEL_DOWN,
        ";" => 0xBA,
        "[" => 0xDB,
        "]" => 0xDD,
        _ => return None,
    })
}

/// Parses "Win+Shift+3" into (modifier bits, virtual key). Needs at least
/// one modifier and exactly one key; "Win" alone is the bare Super key.
pub fn parse(combo: &str) -> Option<(u8, u16)> {
    let mut mods = 0u8;
    let mut key = None;
    let fixed;
    let combo = match combo.trim().strip_suffix("++") {
        Some(head) => {
            fixed = format!("{head}+Plus");
            fixed.as_str()
        }
        None => combo,
    };
    for part in combo.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "win" | "super" | "meta" => mods |= WIN,
            "ctrl" | "control" => mods |= CTRL,
            "alt" => mods |= ALT,
            "shift" => mods |= SHIFT,
            other => {
                if key.is_some() {
                    return None;
                }
                key = Some(vk(other)?);
            }
        }
    }
    if mods == WIN && key.is_none() {
        return Some((WIN, SUPER_TAP));
    }
    (mods != 0).then_some(())?;
    Some((mods, key?))
}

/// The lookup table the keyboard hook uses. Later binds win over earlier
/// ones with the same keys; unparsable ones are skipped.
pub fn table(binds: &[Bind]) -> HashMap<(u8, u16), String> {
    binds
        .iter()
        .filter(|b| !b.action.trim().is_empty())
        .filter_map(|b| parse(&b.keys).map(|k| (k, b.action.trim().to_string())))
        .collect()
}

/// True if `action` is known (with a valid argument where one is needed).
pub fn valid_action(action: &str) -> bool {
    let mut it = action.split_whitespace();
    let Some(verb) = it.next() else {
        return false;
    };
    let arg = it.next();
    let n_ok = |a: Option<&str>| {
        a.is_some_and(|a| a == "prev" || a == "next" || a.parse::<u8>().is_ok_and(|n| (1..=20).contains(&n)))
    };
    let dir_ok = |a: Option<&str>| matches!(a, Some("left" | "right" | "up" | "down"));
    match verb {
        "workspace" | "movetoworkspace" => n_ok(arg),
        "movetoworkspacesilent" => arg.is_some_and(|a| a.parse::<u8>().is_ok_and(|n| (1..=20).contains(&n))),
        "focus" | "movewindow" => dir_ok(arg),
        "resize" => matches!(arg, Some("+" | "-")),
        "layout" => matches!(arg, Some("next")),
        "media" => matches!(arg, Some("toggle" | "next" | "prev")),
        "volume" => matches!(arg, Some("mute")),
        "app" => arg.is_some_and(|a| APPS.contains(&a)),
        "mode" => arg.is_some_and(|a| MODES.contains(&a)),
        _ => ACTIONS.iter().any(|(a, _)| *a == verb) && arg.is_none(),
    }
}

fn b(keys: &str, action: &str) -> Bind {
    Bind {
        keys: keys.into(),
        action: action.into(),
    }
}

/// Workspace shortcuts every environment shares: Win+1…0 go to workspace
/// 1…10, Win+Shift+1…0 move the window there.
fn workspace_binds() -> Vec<Bind> {
    let mut v = Vec::new();
    for i in 1..=10u8 {
        let k = i % 10;
        v.push(b(&format!("Win+{k}"), &format!("workspace {i}")));
        v.push(b(&format!("Win+Shift+{k}"), &format!("movetoworkspace {i}")));
        v.push(b(&format!("Win+Alt+{k}"), &format!("movetoworkspacesilent {i}")));
    }
    v
}

/// What both shells share on top of their own table: the Super key opens
/// the launcher, Ctrl+Esc (Windows' other Start shortcut) too, and the
/// mouse works with Super held.
fn shell_binds() -> Vec<Bind> {
    vec![
        b("Win", "launcher"),
        b("Ctrl+Escape", "launcher"),
        b("Win+LMB", "dragwindow"),
        b("Win+RMB", "dragresize"),
        b("Win+WheelDown", "workspace next"),
        b("Win+WheelUp", "workspace prev"),
        // Both put the focus on the hidden taskbar.
        b("Win+B", "none"),
        b("Win+T", "app terminal"),
    ]
}

/// Glasswork 3.0's table for Caelestia and Serpantinum.
fn defaults_v3() -> Vec<Bind> {
    let mut v = workspace_binds();
    v.extend([
        b("Win+Tab", "overview"),
        b("Win+Left", "focus left"),
        b("Win+Right", "focus right"),
        b("Win+Up", "focus up"),
        b("Win+Down", "focus down"),
        b("Win+Shift+Left", "movewindow left"),
        b("Win+Shift+Right", "movewindow right"),
        b("Win+Shift+Up", "movewindow up"),
        b("Win+Shift+Down", "movewindow down"),
        b("Win+Ctrl+Shift+Left", "movetoworkspace prev"),
        b("Win+Ctrl+Shift+Right", "movetoworkspace next"),
        b("Win+Alt+F", "togglefloating"),
        b("Win+Alt+Enter", "fullscreen"),
        b("Win+Alt+M", "maximize"),
        b("Win+Alt+C", "center"),
        b("Win+Alt+=", "resize +"),
        b("Win+Alt+-", "resize -"),
        b("Win+Alt+L", "layout next"),
        b("Win+Alt+G", "togglegroup"),
        b("Win+Alt+Tab", "cyclegroup"),
        b("Win+Alt+S", "togglespecial"),
        b("Win+Alt+Shift+S", "movetospecial"),
        b("Win+Alt+P", "pin"),
        b("Win+Alt+Q", "close"),
        b("Win+Alt+Space", "launcher"),
        b("Win+Alt+D", "dashboard"),
        b("Win+Alt+N", "sidebar"),
        b("Win+Alt+V", "clipboard"),
        b("Win+Alt+W", "wallpapers"),
        b("Win+Alt+Escape", "session"),
    ]);
    v
}

/// Caelestia's own keybinds (caelestia-dots, hypr/variables.lua), where
/// Windows has an equivalent. Left to Windows because it already does the
/// same: Win+L (lock), Win+E (files), Win+Shift+S (screenshot), Win+.
/// (emoji) and Ctrl+Shift+Esc (system monitor). Alt+Tab, Win+Space (input
/// language), Win+R and Win+D stay Windows' too.
fn caelestia_binds() -> Vec<Bind> {
    let mut v = shell_binds();
    for i in 1..=10u8 {
        let k = i % 10;
        v.push(b(&format!("Win+{k}"), &format!("workspace {i}")));
        v.push(b(&format!("Win+Alt+{k}"), &format!("movetoworkspace {i}")));
        v.push(b(&format!("Win+Shift+{k}"), &format!("movetoworkspacesilent {i}")));
    }
    v.extend([
        b("Win+Tab", "overview"),
        b("Win+PageDown", "workspace next"),
        b("Win+PageUp", "workspace prev"),
        b("Ctrl+Win+Right", "workspace next"),
        b("Ctrl+Win+Left", "workspace prev"),
        b("Win+Alt+PageDown", "movetoworkspace next"),
        b("Win+Alt+PageUp", "movetoworkspace prev"),
        b("Win+Alt+WheelDown", "movetoworkspace next"),
        b("Win+Alt+WheelUp", "movetoworkspace prev"),
        b("Ctrl+Win+Shift+Right", "movetoworkspace next"),
        b("Ctrl+Win+Shift+Left", "movetoworkspace prev"),
        b("Win+S", "togglespecial"),
        b("Win+Alt+S", "movetospecial"),
        b("Ctrl+Win+Shift+Up", "movetospecial"),
        b("Ctrl+Win+Shift+Down", "movefromspecial"),
        b("Win+Left", "focus left"),
        b("Win+Right", "focus right"),
        b("Win+Up", "focus up"),
        b("Win+Down", "focus down"),
        b("Win+Shift+Left", "movewindow left"),
        b("Win+Shift+Right", "movewindow right"),
        b("Win+Shift+Up", "movewindow up"),
        b("Win+Shift+Down", "movewindow down"),
        b("Win+-", "resize -"),
        b("Win+=", "resize +"),
        b("Win+Alt+Left", "resize -"),
        b("Win+Alt+Right", "resize +"),
        b("Win+,", "togglegroup"),
        b("Win+U", "ungroup"),
        b("Ctrl+Alt+Tab", "cyclegroup"),
        b("Ctrl+Win+Backslash", "center"),
        b("Win+Alt+Backslash", "pip"),
        b("Win+P", "pin"),
        b("Win+F", "fullscreen"),
        b("Win+Alt+F", "maximize"),
        b("Win+Alt+Space", "togglefloating"),
        b("Win+Q", "close"),
        b("Win+W", "app browser"),
        b("Win+C", "app editor"),
        b("Ctrl+Win+Space", "media toggle"),
        b("Ctrl+Win+=", "media next"),
        b("Ctrl+Win+-", "media prev"),
        b("Win+Shift+M", "volume mute"),
        b("Win+N", "sidebar"),
        b("Win+K", "panels"),
        b("Win+V", "clipboard"),
        // Glasswork's additions, on keys Caelestia leaves free.
        b("Win+A", "dashboard"),
        b("Win+Alt+W", "wallpapers"),
        b("Win+Alt+L", "layout next"),
        b("Win+Alt+Escape", "session"),
    ]);
    v
}

/// The default shortcuts of an environment ("" = Glasswork Classic, which
/// leaves the Win key, Win+Tab and Win+arrows to Windows).
pub fn defaults(env: &str) -> Vec<Bind> {
    match env {
        "caelestia" => caelestia_binds(),
        "serpantinum" => {
            let mut v = shell_binds();
            v.extend(defaults_v3());
            v
        }
        _ => workspace_binds(),
    }
}

/// Brings a 3.0 table up to date: an unchanged one becomes the new default,
/// an edited one keeps every edit and gains the new keys that are free.
pub fn upgrade_v3(env: &str, binds: &mut Vec<Bind>) {
    if env.is_empty() {
        return;
    }
    if *binds == defaults_v3() {
        *binds = defaults(env);
        return;
    }
    let taken = table(binds);
    let mut add: Vec<Bind> = shell_binds()
        .into_iter()
        .filter(|n| parse(&n.keys).is_some_and(|k| !taken.contains_key(&k)))
        .collect();
    add.append(binds);
    *binds = add;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combinations() {
        assert_eq!(parse("Win+1"), Some((WIN, 0x31)));
        assert_eq!(parse("win + shift + 0"), Some((WIN | SHIFT, 0x30)));
        assert_eq!(parse("Win+Tab"), Some((WIN, 0x09)));
        assert_eq!(parse("Super+Alt+Left"), Some((WIN | ALT, 0x25)));
        assert_eq!(parse("Win+Alt+="), Some((WIN | ALT, 0xBB)));
        assert_eq!(parse("Win++"), Some((WIN, 0xBB)));
        assert_eq!(parse("Win+F5"), Some((WIN, 0x74)));
        assert_eq!(parse("Q"), None, "needs a modifier");
        assert_eq!(parse("Win+Q+W"), None, "one key only");
        assert_eq!(parse("Win+Nope"), None);
        assert_eq!(parse("Win"), Some((WIN, SUPER_TAP)), "the bare Super key");
        assert_eq!(parse("super"), Some((WIN, SUPER_TAP)));
        assert_eq!(parse("Ctrl"), None);
        assert_eq!(parse("Ctrl+Win"), None);
        assert_eq!(parse("Win+LMB"), Some((WIN, 1)));
        assert_eq!(parse("Win+WheelUp"), Some((WIN, WHEEL_UP)));
        assert_eq!(parse("Ctrl+Win+Backslash"), Some((WIN | CTRL, 0xDC)));
    }

    #[test]
    fn defaults_cover_ten_workspaces_and_parse() {
        for env in ["", "caelestia", "serpantinum"] {
            let d = defaults(env);
            let t = table(&d);
            assert_eq!(t.len(), d.len(), "{env}: duplicate or bad combo");
            for bnd in &d {
                assert!(valid_action(&bnd.action), "{env}: {}", bnd.action);
            }
            assert_eq!(t.get(&(WIN, 0x31)).map(String::as_str), Some("workspace 1"));
            assert_eq!(t.get(&(WIN, 0x30)).map(String::as_str), Some("workspace 10"));
        }
        assert!(!table(&defaults("")).contains_key(&(WIN, 0x09)), "Classic keeps Task View");
        assert!(table(&defaults("caelestia")).contains_key(&(WIN, 0x09)));
        for env in ["caelestia", "serpantinum"] {
            let t = table(&defaults(env));
            assert_eq!(t.get(&(WIN, SUPER_TAP)).map(String::as_str), Some("launcher"));
            assert!(!t.contains_key(&(ALT, 0x09)), "Alt+Tab stays with Windows");
            assert!(!t.contains_key(&(WIN, 0x4C)), "Win+L cannot be taken");
            assert!(t.keys().all(|(m, _)| *m != SHIFT && *m != 0), "never plain typing");
        }
        assert!(!table(&defaults("")).contains_key(&(WIN, SUPER_TAP)));
    }

    #[test]
    fn upgrades_3_0_tables() {
        let mut untouched = defaults_v3();
        upgrade_v3("caelestia", &mut untouched);
        assert_eq!(untouched, defaults("caelestia"));

        let mut edited = vec![b("Win+T", "pin"), b("Win+Alt+Q", "close")];
        upgrade_v3("caelestia", &mut edited);
        let t = table(&edited);
        assert_eq!(t.get(&(WIN, SUPER_TAP)).map(String::as_str), Some("launcher"));
        assert_eq!(t.get(&(WIN, 0x54)).map(String::as_str), Some("pin"), "the edit stays");
        assert!(t.contains_key(&(WIN | ALT, 0x51)));

        let mut classic = defaults("");
        upgrade_v3("", &mut classic);
        assert_eq!(classic, defaults(""));
    }

    #[test]
    fn validates_actions() {
        assert!(valid_action("workspace 4"));
        assert!(valid_action("workspace next"));
        assert!(!valid_action("workspace 0"));
        assert!(!valid_action("focus sideways"));
        assert!(valid_action("overview"));
        assert!(!valid_action("overview now"));
        assert!(!valid_action("format c:"));
        assert!(valid_action("app terminal"));
        assert!(!valid_action("app cmd.exe"), "only the fixed list");
        assert!(valid_action("mode windows"));
        assert!(valid_action("none"));
        assert!(!valid_action("media"));
    }
}
