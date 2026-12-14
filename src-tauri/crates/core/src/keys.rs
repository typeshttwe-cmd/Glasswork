//! Keyboard shortcuts of the desktop environments: parsing "Win+Shift+3",
//! the action vocabulary and each environment's defaults.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const WIN: u8 = 1;
pub const CTRL: u8 = 2;
pub const ALT: u8 = 4;
pub const SHIFT: u8 = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Bind {
    /// "Win+Shift+3", "Win+Tab", "Win+Alt+Left"…
    pub keys: String,
    /// See `ACTIONS`; some take an argument ("workspace 3", "focus left").
    pub action: String,
}

/// Every action a shortcut can run, with a description for the editor.
pub const ACTIONS: [(&str, &str); 30] = [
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
];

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
        ";" => 0xBA,
        "[" => 0xDB,
        "]" => 0xDD,
        _ => return None,
    })
}

/// Parses "Win+Shift+3" into (modifier bits, virtual key). Needs at least
/// one modifier and exactly one key.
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

/// The default shortcuts of an environment ("" = Glasswork Classic, which
/// leaves Win+Tab and Win+arrows to Windows).
pub fn defaults(env: &str) -> Vec<Bind> {
    let mut v = workspace_binds();
    if env.is_empty() {
        return v;
    }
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
            assert_eq!(
                t.get(&(WIN | SHIFT, 0x33)).map(String::as_str),
                Some("movetoworkspace 3")
            );
        }
        assert!(!table(&defaults("")).contains_key(&(WIN, 0x09)), "Classic keeps Task View");
        assert!(table(&defaults("caelestia")).contains_key(&(WIN, 0x09)));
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
    }
}
