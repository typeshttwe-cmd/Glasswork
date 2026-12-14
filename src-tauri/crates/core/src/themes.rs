//! Built-in themes. A theme is a named bundle of appearance and dock values
//! applied on top of the user's current settings (it never touches their
//! dock items, widgets or commands).

use crate::settings::{BlurLevel, DockTheme, IslandStyle, Material, Settings, ThemeMode};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Two colors for the swatch in the dashboard.
    pub swatch: [&'static str; 2],
}

pub const THEMES: &[ThemeInfo] = &[
    ThemeInfo {
        id: "tahoe",
        name: "Tahoe",
        description: "Clear Liquid Glass that follows the system theme.",
        swatch: ["#dfe9f5", "#0a84ff"],
    },
    ThemeInfo {
        id: "sequoia",
        name: "Sequoia",
        description: "Frosted dark glass with warm accents.",
        swatch: ["#1d1f24", "#ff9f0a"],
    },
    ThemeInfo {
        id: "graphite",
        name: "Graphite",
        description: "Neutral graphite surfaces and a quiet accent.",
        swatch: ["#3a3a3c", "#8e8e93"],
    },
    ThemeInfo {
        id: "daylight",
        name: "Daylight",
        description: "Bright, airy glass for light wallpapers.",
        swatch: ["#ffffff", "#34c759"],
    },
    ThemeInfo {
        id: "aurora",
        name: "Aurora",
        description: "Deep tinted glass with a violet glow.",
        swatch: ["#1a1033", "#bf5af2"],
    },
    ThemeInfo {
        id: "caelestia",
        name: "Caelestia",
        description: "Frosted pastel glass, a floating pill bar with workspaces and telemetry, soft rounded cards.",
        swatch: ["#e8e0ff", "#b9a6ff"],
    },
    ThemeInfo {
        id: "serpantinum",
        name: "Serpantinum",
        description: "Dark smoked glass, a segmented bar with monospace readouts, amber, violet and olive accents.",
        swatch: ["#141416", "#ffb238"],
    },
    ThemeInfo {
        id: "minimal",
        name: "Minimal",
        description: "No blur, flat surfaces, fewer animations. Lightest on resources.",
        swatch: ["#f2f2f7", "#636366"],
    },
];

pub fn apply_theme(settings: &mut Settings, id: &str) -> bool {
    let a = &mut settings.appearance;
    let d = &mut settings.dock;
    // The classic themes use the classic shapes; the two styles below set theirs.
    let prev_style = std::mem::take(&mut a.style);
    match id {
        "caelestia" => {
            a.style = "caelestia".into();
            a.theme = ThemeMode::Dark;
            a.material = Material::Liquid;
            a.accent = "#b9a6ff".into();
            a.glass_opacity = 0.34;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.55;
            a.dynamic_lighting = true;
            a.corner_radius = 16.0;
            a.tint = "#b9a6ff".into();
            a.tint_strength = 0.22;
            a.shadow = 0.5;
            a.border = 0.75;
            d.theme = DockTheme::Glass;
            d.opacity = 0.45;
            settings.island.style = IslandStyle::Glass;
            settings.widgets.opacity = 0.3;
            // Caelestia's control center carries a mini calendar.
            if !settings
                .control_center
                .tiles
                .iter()
                .any(|t| t == "calendar")
            {
                settings.control_center.tiles.push("calendar".into());
            }
        }
        "serpantinum" => {
            a.style = "serpantinum".into();
            a.theme = ThemeMode::Dark;
            a.material = Material::Acrylic;
            a.accent = "#ffb238".into();
            a.glass_opacity = 0.78;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.15;
            a.dynamic_lighting = false;
            a.corner_radius = 8.0;
            a.tint = "#0c0c10".into();
            a.tint_strength = 0.6;
            a.shadow = 0.75;
            a.border = 0.45;
            d.theme = DockTheme::Dark;
            d.opacity = 0.72;
            settings.island.style = IslandStyle::Black;
            settings.widgets.opacity = 0.72;
        }
        "tahoe" => {
            a.theme = ThemeMode::System;
            a.material = Material::Liquid;
            a.accent = "#0a84ff".into();
            a.glass_opacity = 0.42;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.6;
            a.dynamic_lighting = true;
            a.corner_radius = 22.0;
            d.theme = DockTheme::Glass;
            d.opacity = 0.55;
            settings.island.style = IslandStyle::Black;
        }
        "sequoia" => {
            a.theme = ThemeMode::Dark;
            a.material = Material::Acrylic;
            a.accent = "#ff9f0a".into();
            a.glass_opacity = 0.55;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.45;
            a.dynamic_lighting = true;
            a.corner_radius = 20.0;
            d.theme = DockTheme::Dark;
            d.opacity = 0.6;
            settings.island.style = IslandStyle::Black;
        }
        "graphite" => {
            a.theme = ThemeMode::Dark;
            a.material = Material::Mica;
            a.accent = "#8e8e93".into();
            a.glass_opacity = 0.62;
            a.blur = BlurLevel::Light;
            a.refraction = 0.3;
            a.dynamic_lighting = false;
            a.corner_radius = 16.0;
            d.theme = DockTheme::Graphite;
            d.opacity = 0.7;
            settings.island.style = IslandStyle::Black;
        }
        "daylight" => {
            a.theme = ThemeMode::Light;
            a.material = Material::Liquid;
            a.accent = "#34c759".into();
            a.glass_opacity = 0.5;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.7;
            a.dynamic_lighting = true;
            a.corner_radius = 24.0;
            d.theme = DockTheme::Light;
            d.opacity = 0.5;
            settings.island.style = IslandStyle::Black;
        }
        "aurora" => {
            a.theme = ThemeMode::Dark;
            a.material = Material::Liquid;
            a.accent = "#bf5af2".into();
            a.glass_opacity = 0.38;
            a.blur = BlurLevel::Strong;
            a.refraction = 0.85;
            a.dynamic_lighting = true;
            a.corner_radius = 26.0;
            d.theme = DockTheme::Clear;
            d.opacity = 0.4;
            settings.island.style = IslandStyle::Glass;
        }
        "minimal" => {
            a.theme = ThemeMode::System;
            a.material = Material::Solid;
            a.accent = "#636366".into();
            a.glass_opacity = 0.9;
            a.blur = BlurLevel::Off;
            a.refraction = 0.0;
            a.dynamic_lighting = false;
            a.corner_radius = 14.0;
            d.theme = DockTheme::Light;
            d.opacity = 0.92;
            d.magnification = false;
            settings.island.style = IslandStyle::Black;
        }
        _ => {
            settings.appearance.style = prev_style;
            return false;
        }
    }
    let a = &mut settings.appearance;
    // Leaving a style drops the tint it brought; a tint set by hand stays.
    if a.style.is_empty() && !prev_style.is_empty() {
        a.tint.clear();
    }
    a.theme_preset = id.into();
    true
}

// ------------------------------------------------------------ theme files

/// The settings a theme file may change: looks only. Dock items, widgets,
/// commands, hotkeys, wallpaper paths and everything else are never taken
/// from a theme file, so a shared theme cannot rearrange or run anything.
const THEME_KEYS: &[(&str, &[&str])] = &[
    (
        "appearance",
        &[
            "theme",
            "accent",
            "useSystemAccent",
            "glassOpacity",
            "blur",
            "cornerRadius",
            "dynamicLighting",
            "refraction",
            "animationSpeed",
            "material",
            "tint",
            "tintStrength",
            "shadow",
            "border",
            "style",
        ],
    ),
    (
        "dock",
        &[
            "theme",
            "opacity",
            "iconSize",
            "magnification",
            "magnifyScale",
            "magnifyRange",
            "launchAnimation",
            "labels",
        ],
    ),
    (
        "island",
        &[
            "style",
            "color",
            "opacity",
            "animation",
            "width",
            "expandedWidth",
        ],
    ),
    ("menubar", &["opacity", "height"]),
    ("widgets", &["opacity"]),
];

/// A shareable theme: `{ "name", "description", "swatch", "values": { "appearance": {...}, ... } }`.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeFile {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub swatch: Vec<String>,
    pub values: serde_json::Value,
}

/// Applies the allowed values of a theme file. Returns how many values were
/// taken; anything outside the allowed list is ignored.
pub fn apply_theme_file(settings: &mut Settings, file: &ThemeFile) -> usize {
    let Ok(mut cur) = serde_json::to_value(&*settings) else {
        return 0;
    };
    let mut n = 0;
    for (section, keys) in THEME_KEYS {
        let (Some(src), Some(dst)) = (file.values.get(section), cur.get_mut(*section)) else {
            continue;
        };
        for k in *keys {
            if let Some(v) = src.get(*k) {
                dst[*k] = v.clone();
                n += 1;
            }
        }
    }
    match serde_json::from_value::<Settings>(cur) {
        Ok(mut s) => {
            s.sanitize();
            s.appearance.theme_preset = "custom".into();
            *settings = s;
            n
        }
        Err(_) => 0,
    }
}

/// The current look as a theme file.
pub fn export_theme(settings: &Settings, name: &str) -> ThemeFile {
    let cur = serde_json::to_value(settings).unwrap_or_default();
    let mut values = serde_json::Map::new();
    for (section, keys) in THEME_KEYS {
        let mut m = serde_json::Map::new();
        for k in *keys {
            if let Some(v) = cur.get(*section).and_then(|s| s.get(*k)) {
                m.insert((*k).to_string(), v.clone());
            }
        }
        values.insert((*section).to_string(), serde_json::Value::Object(m));
    }
    let tint = if settings.appearance.tint.is_empty() {
        "#1d1d1f".to_string()
    } else {
        settings.appearance.tint.clone()
    };
    ThemeFile {
        name: name.to_string(),
        description: String::new(),
        author: String::new(),
        swatch: vec![tint, settings.appearance.accent.clone()],
        values: serde_json::Value::Object(values),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_applies_and_keeps_user_content() {
        for t in THEMES {
            let mut s = Settings::default();
            s.dock.items.truncate(2);
            assert!(apply_theme(&mut s, t.id), "{}", t.id);
            assert_eq!(s.dock.items.len(), 2);
            assert_eq!(s.appearance.theme_preset, t.id);
            assert_eq!(
                s.sanitize(),
                0,
                "theme {} produced out-of-range values",
                t.id
            );
        }
        assert!(!apply_theme(&mut Settings::default(), "nope"));
    }

    #[test]
    fn theme_files_change_looks_only() {
        let file: ThemeFile = serde_json::from_str(
            r##"{"name":"X","values":{"appearance":{"accent":"#ff0000","material":"mica"},
            "dock":{"opacity":0.3,"items":[],"hideTaskbar":false},"spotlight":{"hotkey":"Ctrl+A"}}}"##,
        )
        .unwrap();
        let mut s = Settings::default();
        let items = s.dock.items.len();
        assert_eq!(apply_theme_file(&mut s, &file), 3);
        assert_eq!(s.appearance.accent, "#ff0000");
        assert_eq!(s.appearance.material, Material::Mica);
        assert_eq!(s.dock.items.len(), items);
        assert!(s.dock.hide_taskbar);
        assert_ne!(s.spotlight.hotkey, "Ctrl+A");
    }

    #[test]
    fn export_round_trips() {
        let mut s = Settings::default();
        s.appearance.accent = "#123456".into();
        let f = export_theme(&s, "Mine");
        let mut d = Settings::default();
        apply_theme_file(&mut d, &f);
        assert_eq!(d.appearance.accent, "#123456");
    }

    #[test]
    fn styles_set_their_shape_and_classic_themes_clear_it() {
        let mut s = Settings::default();
        assert!(apply_theme(&mut s, "caelestia"));
        assert_eq!(s.appearance.style, "caelestia");
        assert_eq!(s.appearance.corner_radius, 16.0);
        assert!(s.control_center.tiles.iter().any(|t| t == "calendar"));
        assert!(apply_theme(&mut s, "serpantinum"));
        assert_eq!(s.appearance.style, "serpantinum");
        assert_eq!(s.appearance.corner_radius, 8.0);
        assert!(apply_theme(&mut s, "graphite"));
        assert_eq!(s.appearance.style, "");
        assert!(
            s.appearance.tint.is_empty(),
            "the style's tint goes with it"
        );
        // An unknown id changes nothing.
        s.appearance.style = "caelestia".into();
        assert!(!apply_theme(&mut s, "nope"));
        assert_eq!(s.appearance.style, "caelestia");
    }

    #[test]
    fn hand_set_tint_survives_a_classic_theme() {
        let mut s = Settings::default();
        s.appearance.tint = "#336699".into();
        apply_theme(&mut s, "sequoia");
        assert_eq!(s.appearance.tint, "#336699");
    }

    #[test]
    fn theme_files_may_set_a_known_style_only() {
        let mut s = Settings::default();
        let f = |style: &str| ThemeFile {
            name: "x".into(),
            description: String::new(),
            author: String::new(),
            swatch: vec![],
            values: serde_json::json!({ "appearance": { "style": style } }),
        };
        apply_theme_file(&mut s, &f("serpantinum"));
        assert_eq!(s.appearance.style, "serpantinum");
        apply_theme_file(&mut s, &f("<script>"));
        assert_eq!(s.appearance.style, "");
    }
}
