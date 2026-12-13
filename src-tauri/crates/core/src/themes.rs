//! Built-in themes. A theme is a named bundle of appearance and dock values
//! applied on top of the user's current settings (it never touches their
//! dock items, widgets or commands).

use crate::settings::{BlurLevel, DockTheme, IslandStyle, Settings, ThemeMode};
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
        id: "minimal",
        name: "Minimal",
        description: "No blur, flat surfaces, fewer animations. Lightest on resources.",
        swatch: ["#f2f2f7", "#636366"],
    },
];

pub fn apply_theme(settings: &mut Settings, id: &str) -> bool {
    let a = &mut settings.appearance;
    let d = &mut settings.dock;
    match id {
        "tahoe" => {
            a.theme = ThemeMode::System;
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
        _ => return false,
    }
    a.theme_preset = id.into();
    true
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
            assert_eq!(s.sanitize(), 0, "theme {} produced out-of-range values", t.id);
        }
        assert!(!apply_theme(&mut Settings::default(), "nope"));
    }
}
