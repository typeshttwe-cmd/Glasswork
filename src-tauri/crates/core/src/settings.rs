//! The complete user configuration. Every struct uses `#[serde(default)]` so an
//! older or partially written file still loads: missing fields take defaults
//! and unknown fields are ignored. `sanitize` clamps every number into range
//! so a hand-edited file cannot put the UI into an unusable state.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SETTINGS_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub appearance: Appearance,
    pub island: Island,
    pub dock: Dock,
    pub widgets: Widgets,
    pub wallpaper: Wallpaper,
    pub control_center: ControlCenter,
    pub spotlight: Spotlight,
    pub weather: Weather,
    pub performance: Performance,
    pub startup: Startup,
    pub extensions: ExtensionSettings,
    pub cursors: Cursors,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            appearance: Appearance::default(),
            island: Island::default(),
            dock: Dock::default(),
            widgets: Widgets::default(),
            wallpaper: Wallpaper::default(),
            control_center: ControlCenter::default(),
            spotlight: Spotlight::default(),
            weather: Weather::default(),
            performance: Performance::default(),
            startup: Startup::default(),
            extensions: ExtensionSettings::default(),
            cursors: Cursors::default(),
        }
    }
}

// ---------------------------------------------------------------- appearance

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    /// Follow the Windows app theme.
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BlurLevel {
    /// No backdrop blur: surfaces use their tint only.
    Off,
    /// DWM blur-behind (clean gaussian blur).
    Light,
    /// DWM acrylic (blur plus luminosity and noise).
    Strong,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Appearance {
    pub theme: ThemeMode,
    /// Accent color as `#rrggbb`.
    pub accent: String,
    pub use_system_accent: bool,
    /// 0 = fully clear glass, 1 = opaque surfaces.
    pub glass_opacity: f64,
    pub blur: BlurLevel,
    /// Corner radius of panels in px (widgets, Spotlight, Control Center).
    pub corner_radius: f64,
    /// Specular highlight that follows the pointer across glass.
    pub dynamic_lighting: bool,
    /// Refraction-style edge highlight strength, 0..1.
    pub refraction: f64,
    /// 0.5 = twice as fast, 2 = twice as slow.
    pub animation_speed: f64,
    pub reduce_motion: bool,
    pub font_scale: f64,
    /// Name of the active built-in theme, or "custom".
    pub theme_preset: String,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent: "#0a84ff".into(),
            use_system_accent: false,
            glass_opacity: 0.42,
            blur: BlurLevel::Strong,
            corner_radius: 22.0,
            dynamic_lighting: true,
            refraction: 0.6,
            animation_speed: 1.0,
            reduce_motion: false,
            font_scale: 1.0,
            theme_preset: "tahoe".into(),
        }
    }
}

// ------------------------------------------------------------------- island

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IslandStyle {
    /// Solid black, like a hardware notch.
    Black,
    /// Dark tinted glass.
    Glass,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Island {
    pub enabled: bool,
    /// Index into the monitor list; -1 = primary monitor.
    pub monitor: i32,
    pub style: IslandStyle,
    /// Collapsed width in px.
    pub width: f64,
    pub offset_y: f64,
    pub expand_on_hover: bool,
    /// Seconds a transient activity (volume, track change, …) stays visible.
    pub activity_seconds: f64,
    pub show_media: bool,
    pub show_volume: bool,
    pub show_brightness: bool,
    pub show_battery: bool,
    pub show_downloads: bool,
    pub show_timer: bool,
    pub show_notifications: bool,
    pub show_system: bool,
    /// Order of the pages in the expanded island.
    pub modules: Vec<String>,
}

impl Default for Island {
    fn default() -> Self {
        Self {
            enabled: true,
            monitor: -1,
            style: IslandStyle::Black,
            width: 190.0,
            offset_y: 8.0,
            expand_on_hover: true,
            activity_seconds: 2.4,
            show_media: true,
            show_volume: true,
            show_brightness: true,
            show_battery: true,
            show_downloads: true,
            show_timer: true,
            show_notifications: true,
            show_system: true,
            modules: vec![
                "media".into(),
                "timer".into(),
                "system".into(),
                "battery".into(),
            ],
        }
    }
}

// --------------------------------------------------------------------- dock

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DockPosition {
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DockTheme {
    Glass,
    Dark,
    Light,
    Clear,
    Graphite,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LaunchAnimation {
    Bounce,
    Pulse,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DockItemKind {
    /// An executable, shortcut, or `shell:AppsFolder\<AUMID>` target.
    App {
        target: String,
        #[serde(default)]
        args: String,
    },
    Folder {
        path: String,
    },
    Separator,
    Trash,
    /// Opens Spotlight (the "Launchpad" slot).
    Launcher,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DockItem {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub kind: DockItemKind,
    /// Optional path to a PNG/ICO that replaces the app's icon.
    #[serde(default)]
    pub custom_icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Dock {
    pub enabled: bool,
    pub items: Vec<DockItem>,
    pub icon_size: f64,
    pub magnification: bool,
    /// Maximum scale of the hovered icon.
    pub magnify_scale: f64,
    pub position: DockPosition,
    pub monitor: i32,
    pub autohide: bool,
    pub autohide_delay_ms: u32,
    pub show_indicators: bool,
    /// Show running apps that are not pinned, after a separator.
    pub show_running: bool,
    pub theme: DockTheme,
    pub opacity: f64,
    pub launch_animation: LaunchAnimation,
    pub labels: bool,
    pub margin: f64,
    /// Hide the Windows taskbar while the dock runs (restored on exit).
    pub hide_taskbar: bool,
}

pub fn default_dock_items() -> Vec<DockItem> {
    let app = |id: &str, label: &str, target: &str| DockItem {
        id: id.into(),
        label: label.into(),
        kind: DockItemKind::App {
            target: target.into(),
            args: String::new(),
        },
        custom_icon: None,
    };
    vec![
        DockItem {
            id: "launcher".into(),
            label: "Spotlight".into(),
            kind: DockItemKind::Launcher,
            custom_icon: None,
        },
        app("explorer", "File Explorer", "C:\\Windows\\explorer.exe"),
        app("edge", "Microsoft Edge", "shell:AppsFolder\\MSEdge"),
        app("terminal", "Terminal", "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App"),
        app("notepad", "Notepad", "shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"),
        app("settings", "Settings", "shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"),
        DockItem {
            id: "sep-1".into(),
            label: String::new(),
            kind: DockItemKind::Separator,
            custom_icon: None,
        },
        DockItem {
            id: "downloads".into(),
            label: "Downloads".into(),
            kind: DockItemKind::Folder {
                path: "%USERPROFILE%\\Downloads".into(),
            },
            custom_icon: None,
        },
        DockItem {
            id: "trash".into(),
            label: "Recycle Bin".into(),
            kind: DockItemKind::Trash,
            custom_icon: None,
        },
    ]
}

impl Default for Dock {
    fn default() -> Self {
        Self {
            enabled: true,
            items: default_dock_items(),
            icon_size: 52.0,
            magnification: true,
            magnify_scale: 1.6,
            position: DockPosition::Bottom,
            monitor: -1,
            autohide: false,
            autohide_delay_ms: 350,
            show_indicators: true,
            show_running: true,
            theme: DockTheme::Glass,
            opacity: 0.55,
            launch_animation: LaunchAnimation::Bounce,
            labels: true,
            margin: 8.0,
            hide_taskbar: true,
        }
    }
}

// ------------------------------------------------------------------ widgets

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetInstance {
    pub id: String,
    /// clock, calendar, weather, cpu, gpu, memory, network, media, battery,
    /// notes, todo, system, custom
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub config: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Widgets {
    pub enabled: bool,
    pub monitor: i32,
    /// When locked, widgets cannot be dragged or resized.
    pub locked: bool,
    pub snap_to_grid: bool,
    pub items: Vec<WidgetInstance>,
}

pub fn default_widgets() -> Vec<WidgetInstance> {
    let w = |id: &str, kind: &str, x: f64, y: f64, w: f64, h: f64| WidgetInstance {
        id: id.into(),
        kind: kind.into(),
        x,
        y,
        w,
        h,
        config: Value::Null,
    };
    vec![
        w("clock", "clock", 40.0, 80.0, 170.0, 170.0),
        w("calendar", "calendar", 226.0, 80.0, 170.0, 170.0),
        w("weather", "weather", 40.0, 266.0, 356.0, 170.0),
        w("system", "system", 40.0, 452.0, 356.0, 170.0),
        w("todo", "todo", 412.0, 80.0, 220.0, 356.0),
    ]
}

impl Default for Widgets {
    fn default() -> Self {
        Self {
            enabled: true,
            monitor: -1,
            locked: false,
            snap_to_grid: true,
            items: default_widgets(),
        }
    }
}

// ---------------------------------------------------------------- wallpaper

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum WallpaperMode {
    /// Leave the Windows wallpaper alone.
    Unmanaged,
    Static,
    /// A video or animated image rendered behind the desktop icons.
    Animated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Wallpaper {
    pub mode: WallpaperMode,
    pub static_path: String,
    pub animated_path: String,
    /// The wallpaper Windows had before Glasswork changed it, for restore.
    pub original: Option<String>,
    pub pause_when_covered: bool,
    pub animated_muted: bool,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            mode: WallpaperMode::Unmanaged,
            static_path: String::new(),
            animated_path: String::new(),
            original: None,
            pause_when_covered: true,
            animated_muted: true,
        }
    }
}

// ----------------------------------------------------------- control center

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ControlCenter {
    pub enabled: bool,
    pub hotkey: String,
    /// Visible tiles in order.
    pub tiles: Vec<String>,
}

impl Default for ControlCenter {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: "Alt+Shift+C".into(),
            tiles: vec![
                "connectivity".into(),
                "media".into(),
                "appearance".into(),
                "display".into(),
                "sound".into(),
                "battery".into(),
                "shortcuts".into(),
            ],
        }
    }
}

// ---------------------------------------------------------------- spotlight

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomCommand {
    pub keyword: String,
    pub title: String,
    /// A program, file, folder, URL or `ms-settings:` URI. `{query}` is
    /// replaced with the text typed after the keyword.
    pub target: String,
    #[serde(default)]
    pub args: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Spotlight {
    pub enabled: bool,
    pub hotkey: String,
    pub search_apps: bool,
    pub search_files: bool,
    pub file_roots: Vec<String>,
    pub calculator: bool,
    pub web_search_url: String,
    pub max_results: u32,
    pub commands: Vec<CustomCommand>,
}

impl Default for Spotlight {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: "Alt+Space".into(),
            search_apps: true,
            search_files: true,
            file_roots: vec![
                "%USERPROFILE%\\Desktop".into(),
                "%USERPROFILE%\\Documents".into(),
                "%USERPROFILE%\\Downloads".into(),
                "%USERPROFILE%\\Pictures".into(),
            ],
            calculator: true,
            web_search_url: "https://duckduckgo.com/?q={query}".into(),
            max_results: 9,
            commands: vec![CustomCommand {
                keyword: "gh".into(),
                title: "Search GitHub".into(),
                target: "https://github.com/search?q={query}".into(),
                args: String::new(),
            }],
        }
    }
}

// ------------------------------------------------------------------ weather

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Weather {
    pub city: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub fahrenheit: bool,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            city: String::new(),
            latitude: None,
            longitude: None,
            fahrenheit: false,
        }
    }
}

// -------------------------------------------------------------- performance

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Performance {
    /// Hide the island and dock while a fullscreen app or game is in front.
    pub hide_on_fullscreen: bool,
    /// How often system metrics are sampled, in ms.
    pub metrics_interval_ms: u32,
    /// Turns off blur and long animations everywhere.
    pub low_power: bool,
    pub gpu_acceleration: bool,
}

impl Default for Performance {
    fn default() -> Self {
        Self {
            hide_on_fullscreen: true,
            metrics_interval_ms: 1500,
            low_power: false,
            gpu_acceleration: true,
        }
    }
}

// ------------------------------------------------------------------ startup

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Startup {
    pub launch_at_login: bool,
    pub open_dashboard: bool,
    pub first_run_done: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            launch_at_login: false,
            open_dashboard: true,
            first_run_done: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ExtensionSettings {
    /// File names of extensions the user turned off.
    pub disabled: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Cursors {
    /// Folder of .cur/.ani files applied as the Windows cursor scheme, or
    /// empty for "leave Windows cursors alone".
    pub scheme_folder: String,
    /// The cursor registry values before Glasswork changed them.
    pub original: Option<std::collections::BTreeMap<String, String>>,
}

// ------------------------------------------------------------- validation

fn clamp(v: &mut f64, lo: f64, hi: f64, default: f64) {
    if !v.is_finite() {
        *v = default;
    }
    *v = v.clamp(lo, hi);
}

fn valid_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Settings {
    /// Brings every value into its valid range and repairs structural
    /// problems (duplicate ids, empty lists). Returns the number of fixes.
    pub fn sanitize(&mut self) -> usize {
        let before = self.clone();
        let d = Settings::default();
        let a = &mut self.appearance;
        clamp(&mut a.glass_opacity, 0.0, 1.0, d.appearance.glass_opacity);
        clamp(&mut a.corner_radius, 0.0, 40.0, d.appearance.corner_radius);
        clamp(&mut a.refraction, 0.0, 1.0, d.appearance.refraction);
        clamp(&mut a.animation_speed, 0.25, 3.0, 1.0);
        clamp(&mut a.font_scale, 0.8, 1.4, 1.0);
        if !valid_hex(&a.accent) {
            a.accent = d.appearance.accent.clone();
        }
        let i = &mut self.island;
        clamp(&mut i.width, 120.0, 400.0, d.island.width);
        clamp(&mut i.offset_y, 0.0, 80.0, d.island.offset_y);
        clamp(&mut i.activity_seconds, 0.8, 10.0, d.island.activity_seconds);
        if i.modules.is_empty() {
            i.modules = d.island.modules.clone();
        }
        let k = &mut self.dock;
        clamp(&mut k.icon_size, 28.0, 112.0, d.dock.icon_size);
        clamp(&mut k.magnify_scale, 1.0, 2.2, d.dock.magnify_scale);
        clamp(&mut k.opacity, 0.0, 1.0, d.dock.opacity);
        clamp(&mut k.margin, 0.0, 64.0, d.dock.margin);
        k.autohide_delay_ms = k.autohide_delay_ms.min(3000);
        let mut seen = std::collections::HashSet::new();
        for (n, item) in k.items.iter_mut().enumerate() {
            if item.id.is_empty() || !seen.insert(item.id.clone()) {
                item.id = format!("item-{n}-{}", seen.len());
                seen.insert(item.id.clone());
            }
        }
        let w = &mut self.widgets;
        let mut seen = std::collections::HashSet::new();
        for (n, item) in w.items.iter_mut().enumerate() {
            clamp(&mut item.w, 120.0, 1200.0, 170.0);
            clamp(&mut item.h, 100.0, 1200.0, 170.0);
            clamp(&mut item.x, -100.0, 8000.0, 40.0);
            clamp(&mut item.y, -100.0, 8000.0, 80.0);
            if item.id.is_empty() || !seen.insert(item.id.clone()) {
                item.id = format!("widget-{n}-{}", seen.len());
                seen.insert(item.id.clone());
            }
        }
        let s = &mut self.spotlight;
        s.max_results = s.max_results.clamp(3, 20);
        if s.hotkey.trim().is_empty() {
            s.hotkey = d.spotlight.hotkey.clone();
        }
        if !s.web_search_url.contains("{query}") {
            s.web_search_url = d.spotlight.web_search_url.clone();
        }
        let p = &mut self.performance;
        p.metrics_interval_ms = p.metrics_interval_ms.clamp(500, 10_000);
        if let (Some(lat), Some(lon)) = (self.weather.latitude, self.weather.longitude) {
            if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                self.weather.latitude = None;
                self.weather.longitude = None;
            }
        }
        // Version 2: the Dock replaces the taskbar by default.
        if self.version < 2 {
            self.dock.hide_taskbar = true;
        }
        self.version = SETTINGS_VERSION;
        usize::from(before != *self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        let s = Settings::default();
        let json = serde_json::to_string_pretty(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn partial_file_takes_defaults() {
        let s: Settings = serde_json::from_str(r#"{"dock":{"iconSize":64}}"#).unwrap();
        assert_eq!(s.dock.icon_size, 64.0);
        assert!(s.dock.magnification);
        assert_eq!(s.island, Island::default());
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let s: Settings = serde_json::from_str(r#"{"futureThing":1,"dock":{"zzz":2}}"#).unwrap();
        assert_eq!(s.dock, Dock::default());
    }

    #[test]
    fn version_1_settings_hide_the_taskbar() {
        let mut s = Settings::default();
        s.version = 1;
        s.dock.hide_taskbar = false;
        s.sanitize();
        assert!(s.dock.hide_taskbar);
        assert_eq!(s.version, SETTINGS_VERSION);
        // After migration the user's choice sticks.
        s.dock.hide_taskbar = false;
        s.sanitize();
        assert!(!s.dock.hide_taskbar);
    }

    #[test]
    fn sanitize_clamps_and_repairs() {
        let mut s = Settings::default();
        s.dock.icon_size = 9000.0;
        s.appearance.glass_opacity = f64::NAN;
        s.appearance.accent = "blue".into();
        s.dock.items[1].id = s.dock.items[0].id.clone();
        assert_eq!(s.sanitize(), 1);
        assert_eq!(s.dock.icon_size, 112.0);
        assert_eq!(s.appearance.glass_opacity, Appearance::default().glass_opacity);
        assert_eq!(s.appearance.accent, "#0a84ff");
        let ids: std::collections::HashSet<_> = s.dock.items.iter().map(|i| &i.id).collect();
        assert_eq!(ids.len(), s.dock.items.len());
        assert_eq!(s.sanitize(), 0);
    }

    #[test]
    fn dock_item_json_shape() {
        let item = &default_dock_items()[1];
        let v = serde_json::to_value(item).unwrap();
        assert_eq!(v["type"], "app");
        assert_eq!(v["target"], "C:\\Windows\\explorer.exe");
    }
}
