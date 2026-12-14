//! Desktop profiles: a named, complete desktop (widgets with their stacks,
//! wallpaper, glass, island, Dock and music scene) that can be switched to
//! instantly. Templates give a starting point for common moods.

use crate::settings::{
    sanitize_widgets, Appearance, Dock, Island, Settings, ThemeMode, Visualizer, Wallpaper,
    WidgetInstance, WidgetStyle,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct DesktopProfile {
    pub name: String,
    /// Icon glyph name shown in switchers.
    pub icon: String,
    pub widgets: Vec<WidgetInstance>,
    pub widget_opacity: f64,
    pub wallpaper: Wallpaper,
    pub appearance: Appearance,
    pub island: Island,
    pub dock: Dock,
    pub visualizer: Visualizer,
}

impl Default for DesktopProfile {
    fn default() -> Self {
        let s = Settings::default();
        capture(&s, "Profile", "sparkles")
    }
}

/// Snapshot of the current desktop.
pub fn capture(s: &Settings, name: &str, icon: &str) -> DesktopProfile {
    DesktopProfile {
        name: name.trim().chars().take(40).collect(),
        icon: if icon.is_empty() {
            "sparkles".into()
        } else {
            icon.chars().take(24).collect()
        },
        widgets: s.widgets.items.clone(),
        widget_opacity: s.widgets.opacity,
        wallpaper: s.wallpaper.clone(),
        appearance: s.appearance.clone(),
        island: s.island.clone(),
        dock: s.dock.clone(),
        visualizer: s.visualizer.clone(),
    }
}

/// Switches the desktop to a profile. The taskbar choice stays with the
/// current settings: a profile never turns taskbar hiding on by itself.
pub fn apply(s: &mut Settings, p: &DesktopProfile) {
    let keep_taskbar = s.dock.hide_taskbar;
    s.widgets.items = p.widgets.clone();
    sanitize_widgets(&mut s.widgets.items);
    s.widgets.opacity = p.widget_opacity;
    s.widgets.enabled = true;
    s.wallpaper = p.wallpaper.clone();
    s.appearance = p.appearance.clone();
    s.island = p.island.clone();
    s.dock = p.dock.clone();
    s.dock.hide_taskbar = keep_taskbar;
    s.visualizer = p.visualizer.clone();
    // Caelestia's control center carries a mini calendar.
    if p.appearance.style == "caelestia" && !s.control_center.tiles.iter().any(|t| t == "calendar")
    {
        s.control_center.tiles.push("calendar".into());
    }
    s.active_profile = p.name.clone();
    s.sanitize();
}

fn w(id: &str, kind: &str, x: f64, y: f64, wd: f64, h: f64, config: Value) -> WidgetInstance {
    WidgetInstance {
        id: id.into(),
        kind: kind.into(),
        x,
        y,
        w: wd,
        h,
        config,
        ..Default::default()
    }
}

fn styled(mut i: WidgetInstance, f: impl FnOnce(&mut WidgetStyle)) -> WidgetInstance {
    f(&mut i.style);
    i
}

fn stacked(mut top: WidgetInstance, rest: Vec<WidgetInstance>) -> WidgetInstance {
    top.stack = rest;
    top
}

/// Ready-made profiles built on the current desktop (wallpaper and Dock
/// items are kept; layouts, glass and scenes change).
pub fn templates(s: &Settings) -> Vec<DesktopProfile> {
    let n = Value::Null;
    let base = |name: &str, icon: &str| capture(s, name, icon);

    let mut minimal = base("Minimal", "minus");
    minimal.widgets = vec![
        styled(
            w("m-clock", "flipclock", 40.0, 80.0, 356.0, 170.0, n.clone()),
            |st| st.material = "clear".into(),
        ),
        w("m-info", "info", 40.0, 266.0, 356.0, 120.0, n.clone()),
    ];
    minimal.appearance.glass_opacity = 0.22;
    minimal.island.show_system = false;

    let mut productivity = base("Productivity", "check");
    productivity.widgets = vec![
        stacked(
            w("p-clock", "clock", 40.0, 80.0, 170.0, 170.0, n.clone()),
            vec![w(
                "p-world",
                "worldclock",
                0.0,
                0.0,
                170.0,
                170.0,
                n.clone(),
            )],
        ),
        w("p-cal", "monthcal", 226.0, 80.0, 356.0, 356.0, n.clone()),
        w("p-todo", "todo", 40.0, 266.0, 170.0, 356.0, n.clone()),
        w("p-pomo", "pomodoro", 598.0, 80.0, 170.0, 170.0, n.clone()),
        w("p-goals", "goals", 598.0, 266.0, 170.0, 170.0, n.clone()),
        w("p-notes", "sticky", 226.0, 452.0, 356.0, 170.0, n.clone()),
    ];

    let mut gaming = base("Gaming", "gamepad");
    gaming.widgets = vec![
        w("g-games", "games", 40.0, 80.0, 356.0, 356.0, n.clone()),
        w("g-stats", "gamestats", 412.0, 80.0, 356.0, 170.0, n.clone()),
        stacked(
            w("g-gpu", "gputemp", 412.0, 266.0, 170.0, 170.0, n.clone()),
            vec![
                w("g-cpu", "cpu", 0.0, 0.0, 170.0, 170.0, n.clone()),
                w("g-mem", "memory", 0.0, 0.0, 170.0, 170.0, n.clone()),
            ],
        ),
        w("g-ping", "latency", 598.0, 266.0, 170.0, 170.0, n.clone()),
        w("g-session", "session", 40.0, 452.0, 356.0, 120.0, n.clone()),
    ];
    gaming.appearance.accent = "#30d158".into();
    gaming.appearance.use_system_accent = false;
    gaming.visualizer.scene = "geometry".into();

    let mut music = base("Music", "music");
    music.widgets = vec![
        w("mu-player", "player", 40.0, 80.0, 356.0, 170.0, n.clone()),
        w(
            "mu-viz",
            "visualizer",
            40.0,
            266.0,
            728.0,
            260.0,
            json!({"scene": "radial"}),
        ),
        stacked(
            w("mu-art", "artwork", 412.0, 80.0, 170.0, 170.0, n.clone()),
            vec![w("mu-lyrics", "lyrics", 0.0, 0.0, 170.0, 170.0, n.clone())],
        ),
    ];
    music.visualizer.scene = "radial".into();
    music.visualizer.palette = "album".into();

    let mut night = base("Night", "moon");
    night.widgets = vec![
        styled(
            w("n-clock", "clock", 40.0, 80.0, 170.0, 170.0, n.clone()),
            |st| st.variant = "orbit".into(),
        ),
        w("n-weather", "weather", 226.0, 80.0, 356.0, 170.0, n.clone()),
        w("n-sun", "sun", 40.0, 266.0, 170.0, 170.0, n.clone()),
        w(
            "n-viz",
            "visualizer",
            226.0,
            266.0,
            356.0,
            170.0,
            json!({"scene": "aurora"}),
        ),
    ];
    night.appearance.theme = ThemeMode::Dark;
    night.appearance.accent = "#bf5af2".into();
    night.appearance.use_system_accent = false;
    night.visualizer.scene = "aurora".into();
    night.visualizer.palette = "ocean".into();

    let mut work = base("Work", "briefcase");
    work.widgets = vec![
        w("w-agenda", "agenda", 40.0, 80.0, 356.0, 356.0, n.clone()),
        w(
            "w-clock",
            "worldclock",
            412.0,
            80.0,
            356.0,
            170.0,
            n.clone(),
        ),
        w("w-todo", "todo", 412.0, 266.0, 170.0, 356.0, n.clone()),
        w("w-rem", "reminders", 598.0, 266.0, 170.0, 356.0, n.clone()),
        w("w-snip", "snippets", 40.0, 452.0, 356.0, 170.0, n.clone()),
    ];

    // The two desktop styles: the look comes from the matching theme, so
    // switching the profile also reshapes the bar, panels, Dock and cards.
    let styled_base = |name: &str, icon: &str, theme: &str| {
        let mut tmp = s.clone();
        crate::themes::apply_theme(&mut tmp, theme);
        capture(&tmp, name, icon)
    };
    let variant = |v: &str| {
        let v = v.to_string();
        move |st: &mut WidgetStyle| st.variant = v
    };

    let mut caelestia = styled_base("Caelestia", "sparkles", "caelestia");
    caelestia.widgets = vec![
        stacked(
            styled(
                w("c-clock", "clock", 40.0, 80.0, 170.0, 170.0, n.clone()),
                variant("orbit"),
            ),
            vec![w(
                "c-world",
                "worldclock",
                0.0,
                0.0,
                170.0,
                170.0,
                n.clone(),
            )],
        ),
        w("c-cal", "calendar", 226.0, 80.0, 170.0, 170.0, n.clone()),
        w("c-player", "player", 40.0, 266.0, 356.0, 170.0, n.clone()),
        w("c-sys", "system", 40.0, 452.0, 356.0, 170.0, n.clone()),
        w("c-weather", "weather", 412.0, 80.0, 356.0, 170.0, n.clone()),
    ];
    caelestia.visualizer.scene = "radial".into();
    caelestia.visualizer.palette = "accent".into();

    let mut serpantinum = styled_base("Serpantinum", "command", "serpantinum");
    serpantinum.widgets = vec![
        w("s-stats", "gamestats", 40.0, 80.0, 356.0, 170.0, n.clone()),
        w(
            "s-eq",
            "visualizer",
            40.0,
            266.0,
            356.0,
            170.0,
            json!({ "scene": "matrix" }),
        ),
        styled(
            w("s-player", "player", 40.0, 452.0, 356.0, 170.0, n.clone()),
            variant("minimal"),
        ),
        styled(
            w("s-clock", "clock", 412.0, 80.0, 170.0, 170.0, n.clone()),
            variant("minimal"),
        ),
        w("s-net", "traffic", 598.0, 80.0, 170.0, 170.0, n.clone()),
        w("s-drives", "drives", 412.0, 266.0, 356.0, 170.0, n.clone()),
    ];
    serpantinum.visualizer.scene = "matrix".into();
    serpantinum.visualizer.palette = "custom".into();
    serpantinum.visualizer.colors = vec!["#ffb238".into(), "#a68bff".into(), "#a3b35c".into()];
    serpantinum.visualizer.glow = false;

    let mut all = vec![
        caelestia,
        serpantinum,
        minimal,
        productivity,
        gaming,
        music,
        night,
        work,
    ];
    for p in &mut all {
        sanitize_widgets(&mut p.widgets);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_and_apply_round_trip() {
        let mut s = Settings::default();
        s.visualizer.scene = "nebula".into();
        let p = capture(&s, "Mine", "star");
        let mut other = Settings::default();
        other.widgets.items.clear();
        apply(&mut other, &p);
        assert_eq!(other.widgets.items, s.widgets.items);
        assert_eq!(other.visualizer.scene, "nebula");
        assert_eq!(other.active_profile, "Mine");
    }

    #[test]
    fn applying_never_turns_on_taskbar_hiding() {
        let mut s = Settings::default();
        s.dock.hide_taskbar = false;
        let mut p = capture(&s, "X", "");
        p.dock.hide_taskbar = true;
        apply(&mut s, &p);
        assert!(!s.dock.hide_taskbar);
    }

    #[test]
    fn templates_have_unique_ids_and_valid_stacks() {
        let s = Settings::default();
        let t = templates(&s);
        assert_eq!(t.len(), 8);
        for p in &t {
            let mut ids: Vec<String> = p.widgets.iter().flat_map(|w| w.ids()).collect();
            let n = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), n, "{}", p.name);
            assert!(p
                .widgets
                .iter()
                .all(|w| w.stack.iter().all(|m| m.stack.is_empty())));
        }
    }

    #[test]
    fn style_templates_carry_their_style() {
        let s = Settings::default();
        let t = templates(&s);
        let c = t.iter().find(|p| p.name == "Caelestia").unwrap();
        let sp = t.iter().find(|p| p.name == "Serpantinum").unwrap();
        assert_eq!(c.appearance.style, "caelestia");
        assert_eq!(sp.appearance.style, "serpantinum");
        assert_eq!(sp.visualizer.colors.len(), 3);
        let mut d = Settings::default();
        apply(&mut d, c);
        assert!(d.control_center.tiles.iter().any(|t| t == "calendar"));
        assert!(c.widgets.iter().any(|w| w.kind == "player"));
        assert!(sp.widgets.iter().any(|w| w.kind == "visualizer"));
        // Every other template keeps the user's own style.
        assert!(t
            .iter()
            .filter(|p| p.name != "Caelestia" && p.name != "Serpantinum")
            .all(|p| p.appearance.style.is_empty()));
    }
}
