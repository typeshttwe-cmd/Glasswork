//! The complete user configuration. Every struct uses `#[serde(default)]` so an
//! older or partially written file still loads: missing fields take defaults
//! and unknown fields are ignored. `sanitize` clamps every number into range
//! so a hand-edited file cannot put the UI into an unusable state.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SETTINGS_VERSION: u32 = 4;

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
    pub menubar: MenuBar,
    pub launchpad: Launchpad,
    pub notifications: Notifications,
    pub stage: Stage,
    /// Default scene for music visualizers (each widget can override it).
    pub visualizer: Visualizer,
    /// Desktop profiles: complete setups to switch between.
    pub profiles: Vec<crate::profiles::DesktopProfile>,
    /// Name of the profile last applied ("" when none).
    pub active_profile: String,
    /// Desktop environment in front and the saved state of the others.
    pub shell: crate::environments::Shell,
    /// Shell settings of the environment in front (shortcuts, tiling,
    /// workspaces, scheme).
    pub mode: crate::environments::Mode,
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
            menubar: MenuBar::default(),
            launchpad: Launchpad::default(),
            notifications: Notifications::default(),
            stage: Stage::default(),
            visualizer: Visualizer::default(),
            profiles: Vec::new(),
            active_profile: String::new(),
            shell: Default::default(),
            mode: Default::default(),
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

/// Desktop styles ("" is the classic macOS-like look).
pub const STYLES: [&str; 3] = ["", "caelestia", "serpantinum"];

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
    /// The glass material every surface uses.
    pub material: Material,
    /// Optional tint mixed into the glass, `#rrggbb`; empty = neutral.
    pub tint: String,
    /// 0..1: how strongly the tint colors the glass.
    pub tint_strength: f64,
    /// 0..1: depth of the shadow under floating surfaces.
    pub shadow: f64,
    /// 0..1: brightness of the glass rim.
    pub border: f64,
    /// Desktop style that reshapes the menu bar, panels, Dock and widgets:
    /// "" (classic), "caelestia" or "serpantinum".
    pub style: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Material {
    /// Clear, refractive glass with bright rims (macOS Tahoe).
    Liquid,
    /// Frosted glass with grain (Windows acrylic).
    Acrylic,
    /// Soft, mostly opaque, tinted by the wallpaper (Windows Mica).
    Mica,
    /// Opaque surfaces, no transparency.
    Solid,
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
            material: Material::Liquid,
            tint: String::new(),
            tint_strength: 0.25,
            shadow: 0.6,
            border: 0.6,
            style: String::new(),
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
    pub show_network: bool,
    /// Microphone and camera in use (best-effort, see the docs).
    pub show_privacy: bool,
    pub show_focus: bool,
    pub animation: IslandAnimation,
    /// Background color override, `#rrggbb`; empty = style default.
    pub color: String,
    /// 0..1 background opacity (glass style).
    pub opacity: f64,
    /// Expanded width in px.
    pub expanded_width: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IslandAnimation {
    /// Springy morph with a little overshoot.
    Spring,
    /// Smooth ease, no overshoot.
    Smooth,
    /// Quick and crisp.
    Snappy,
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
            show_network: true,
            show_privacy: true,
            show_focus: true,
            animation: IslandAnimation::Spring,
            color: String::new(),
            opacity: 0.85,
            expanded_width: 420.0,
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
    /// Opens Spotlight.
    Launcher,
    /// Opens Launchpad.
    Launchpad,
    /// A folder shown as a fan/grid of its newest files when clicked.
    Stack {
        path: String,
    },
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
    /// Hide only while the front window overlaps the Dock (like macOS
    /// windows pushing the Dock away); otherwise it stays visible.
    pub smart_hide: bool,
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
    /// Show recently closed apps after the running ones.
    pub show_recent: bool,
    pub recent_count: u32,
    /// Folder of PNG icons named after apps (e.g. `chrome.png`), or empty.
    pub icon_pack: String,
    /// Magnification curve width in icons.
    pub magnify_range: f64,
    /// Saved Dock layouts (items only).
    pub profiles: Vec<DockProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DockProfile {
    pub name: String,
    pub items: Vec<DockItem>,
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
            id: "launchpad".into(),
            label: "Launchpad".into(),
            kind: DockItemKind::Launchpad,
            custom_icon: None,
        },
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
            kind: DockItemKind::Stack {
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
            smart_hide: true,
            show_indicators: true,
            show_running: true,
            theme: DockTheme::Glass,
            opacity: 0.55,
            launch_animation: LaunchAnimation::Bounce,
            labels: true,
            margin: 8.0,
            hide_taskbar: true,
            show_recent: false,
            recent_count: 3,
            icon_pack: String::new(),
            magnify_range: 2.5,
            profiles: Vec::new(),
        }
    }
}

// ------------------------------------------------------------------ widgets

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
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
    /// Per-widget look; empty values follow the global appearance.
    #[serde(default)]
    pub style: WidgetStyle,
    /// Hidden widgets keep their place and settings but are not drawn.
    #[serde(default)]
    pub hidden: bool,
    /// Other widgets stacked under this one (drag one widget onto another).
    /// Their own x/y/w/h are ignored while stacked; the stack uses this
    /// widget's box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stack: Vec<WidgetInstance>,
    /// Which face of the stack is showing: 0 is this widget, n is stack[n-1].
    #[serde(default)]
    pub active: usize,
    /// Workspace (1-based) this widget belongs to; 0 shows it on all.
    #[serde(default)]
    pub workspace: u8,
}

/// Appearance overrides for one widget.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct WidgetStyle {
    /// "" (follow Appearance), liquid, acrylic, mica, solid, clear
    pub material: String,
    /// Tint color as #rrggbb; "" for none.
    pub tint: String,
    /// Accent color for rings, bars and highlights as #rrggbb; "" for the system accent.
    pub accent: String,
    /// Glass opacity 0..1; None follows Widgets › Card opacity.
    pub opacity: Option<f64>,
    /// Backdrop blur in px (0..40); None follows the default.
    pub blur: Option<f64>,
    /// Corner radius in px (0..48); None follows Appearance.
    pub radius: Option<f64>,
    /// "" (system), rounded, serif, mono, condensed
    pub font: String,
    /// "" (follow theme), light, dark
    pub appearance: String,
    /// Widget-specific visual variant (e.g. a clock face); "" for the default.
    pub variant: String,
    pub animate: bool,
}

impl Default for WidgetStyle {
    fn default() -> Self {
        Self {
            material: String::new(),
            tint: String::new(),
            accent: String::new(),
            opacity: None,
            blur: None,
            radius: None,
            font: String::new(),
            appearance: String::new(),
            variant: String::new(),
            animate: true,
        }
    }
}

impl WidgetStyle {
    pub fn sanitize(&mut self) {
        let pick = |v: &mut String, ok: &[&str]| {
            if !ok.contains(&v.as_str()) {
                v.clear();
            }
        };
        pick(
            &mut self.material,
            &["", "liquid", "acrylic", "mica", "solid", "clear"],
        );
        pick(
            &mut self.font,
            &["", "rounded", "serif", "mono", "condensed"],
        );
        pick(&mut self.appearance, &["", "light", "dark"]);
        for c in [&mut self.tint, &mut self.accent] {
            if !is_hex_color(c) {
                c.clear();
            }
        }
        self.variant
            .retain(|ch| ch.is_ascii_alphanumeric() || ch == '-');
        self.variant.truncate(32);
        if let Some(v) = self.opacity.as_mut() {
            *v = if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.34
            };
        }
        if let Some(v) = self.blur.as_mut() {
            *v = if v.is_finite() {
                v.clamp(0.0, 40.0)
            } else {
                12.0
            };
        }
        if let Some(v) = self.radius.as_mut() {
            *v = if v.is_finite() {
                v.clamp(0.0, 48.0)
            } else {
                22.0
            };
        }
    }
}

/// "#rrggbb" or "" (empty is valid: no color).
pub fn is_hex_color(s: &str) -> bool {
    s.is_empty()
        || (s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()))
}

impl WidgetInstance {
    /// The widget showing in a stack (itself when not stacked).
    pub fn face(&self) -> &WidgetInstance {
        if self.active == 0 {
            self
        } else {
            self.stack.get(self.active - 1).unwrap_or(self)
        }
    }
    /// Every id in this widget and its stack.
    pub fn ids(&self) -> Vec<String> {
        let mut v = vec![self.id.clone()];
        v.extend(self.stack.iter().map(|w| w.id.clone()));
        v
    }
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
    /// Saved widget layouts.
    pub profiles: Vec<WidgetProfile>,
    /// 0..1 glass opacity of widget cards (separate from panels).
    pub opacity: f64,
    /// Widget kinds starred in the gallery.
    pub favorites: Vec<String>,
    /// Widget kinds most recently added, newest first.
    pub recent: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetProfile {
    pub name: String,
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
        ..Default::default()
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
            profiles: Vec::new(),
            opacity: 0.34,
            favorites: Vec::new(),
            recent: Vec::new(),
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
    pub unit_conversion: bool,
    /// Keep a history of copied text (off by default; never stores content
    /// that password managers mark as sensitive, never written to disk).
    pub clipboard_history: bool,
    pub clipboard_limit: u32,
    pub recent_files: bool,
    pub system_commands: bool,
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
            unit_conversion: true,
            clipboard_history: false,
            clipboard_limit: 40,
            recent_files: true,
            system_commands: true,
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
#[derive(Default)]
pub struct Weather {
    pub city: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub fahrenheit: bool,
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
    /// Fingerprints of extensions the user allowed to start programs.
    pub approved: Vec<String>,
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

// ------------------------------------------------------------------ menu bar

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MenuBar {
    pub enabled: bool,
    /// -1 = the island's monitor.
    pub monitor: i32,
    /// Height in px.
    pub height: f64,
    /// Reserve the strip like the taskbar does, so maximized windows stop
    /// below it.
    pub reserve_space: bool,
    pub show_app_name: bool,
    pub show_battery: bool,
    pub show_wifi: bool,
    pub show_bluetooth: bool,
    pub show_volume: bool,
    pub show_cpu: bool,
    pub show_date: bool,
    pub show_seconds: bool,
    pub clock_24h: bool,
    /// 0..1 background opacity.
    pub opacity: f64,
    /// Workspace (virtual desktop) indicator, in the styled bars.
    pub show_workspaces: bool,
    /// Compact CPU, memory and GPU readouts, in the styled bars.
    pub show_telemetry: bool,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            enabled: true,
            monitor: -1,
            height: 30.0,
            reserve_space: true,
            show_app_name: true,
            show_battery: true,
            show_wifi: true,
            show_bluetooth: false,
            show_volume: true,
            show_cpu: false,
            show_date: true,
            show_seconds: false,
            clock_24h: true,
            opacity: 0.35,
            show_workspaces: true,
            show_telemetry: true,
        }
    }
}

// ----------------------------------------------------------------- launchpad

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchFolder {
    pub id: String,
    pub name: String,
    /// App ids (from the app index) in this folder.
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Launchpad {
    pub enabled: bool,
    pub hotkey: String,
    pub icon_size: f64,
    pub columns: u32,
    /// App ids and folder ids in the user's order; apps not listed follow
    /// alphabetically.
    pub order: Vec<String>,
    pub folders: Vec<LaunchFolder>,
    /// Hidden app ids.
    pub hidden: Vec<String>,
    /// Group the grid by category instead of the custom order.
    pub by_category: bool,
}

impl Default for Launchpad {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: "Alt+Shift+L".into(),
            icon_size: 72.0,
            columns: 7,
            order: Vec::new(),
            folders: Vec::new(),
            hidden: Vec::new(),
            by_category: false,
        }
    }
}

// ------------------------------------------------------- notification center

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Notifications {
    pub enabled: bool,
    pub hotkey: String,
    /// How many entries the history keeps.
    pub history_limit: u32,
    pub group_by_source: bool,
    pub show_calendar: bool,
    pub show_weather: bool,
    pub show_media: bool,
    /// Kinds of activity that are not recorded (e.g. `volume`).
    pub muted: Vec<String>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: "Alt+Shift+N".into(),
            history_limit: 100,
            group_by_source: true,
            show_calendar: true,
            show_weather: true,
            show_media: true,
            muted: vec!["volume".into(), "brightness".into()],
        }
    }
}

// ------------------------------------------------------------- stage manager

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SavedWindow {
    /// Executable file name, e.g. `chrome.exe`.
    pub exe: String,
    /// Part of the window title used to tell windows of one app apart.
    #[serde(default)]
    pub title: String,
    /// Fractions of the work area (0..1), so layouts survive resolution changes.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowGroup {
    pub id: String,
    pub name: String,
    pub windows: Vec<SavedWindow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Stage {
    pub enabled: bool,
    /// Opens the Stage Manager overview.
    pub hotkey: String,
    /// Ctrl+Alt+arrows and friends snap the active window.
    pub snap_hotkeys: bool,
    /// Gap between snapped windows, px.
    pub gap: f64,
    pub groups: Vec<WindowGroup>,
    /// Minimize other windows when switching to a group.
    pub minimize_others: bool,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: "Alt+Shift+S".into(),
            snap_hotkeys: false,
            gap: 8.0,
            groups: Vec::new(),
            minimize_others: true,
        }
    }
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
        clamp(
            &mut i.activity_seconds,
            0.8,
            10.0,
            d.island.activity_seconds,
        );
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
        crate::environments::sanitize(self);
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
        clamp(&mut self.appearance.tint_strength, 0.0, 1.0, 0.25);
        clamp(&mut self.appearance.shadow, 0.0, 1.0, 0.6);
        clamp(&mut self.appearance.border, 0.0, 1.0, 0.6);
        if !self.appearance.tint.is_empty() && !valid_hex(&self.appearance.tint) {
            self.appearance.tint.clear();
        }
        clamp(&mut self.island.opacity, 0.2, 1.0, 0.85);
        clamp(&mut self.island.expanded_width, 360.0, 560.0, 420.0);
        if !self.island.color.is_empty() && !valid_hex(&self.island.color) {
            self.island.color.clear();
        }
        clamp(&mut self.dock.magnify_range, 1.0, 5.0, 2.5);
        self.dock.recent_count = self.dock.recent_count.min(8);
        clamp(&mut self.widgets.opacity, 0.0, 1.0, 0.34);
        sanitize_widgets(&mut self.widgets.items);
        self.widgets.favorites.truncate(200);
        self.widgets.recent.truncate(12);
        self.visualizer.sanitize();
        self.profiles.retain(|p| !p.name.trim().is_empty());
        self.profiles.truncate(40);
        for p in &mut self.profiles {
            sanitize_widgets(&mut p.widgets);
        }
        clamp(&mut self.menubar.height, 24.0, 44.0, 30.0);
        if !STYLES.contains(&self.appearance.style.as_str()) {
            self.appearance.style.clear();
        }
        clamp(&mut self.menubar.opacity, 0.0, 1.0, 0.35);
        clamp(&mut self.launchpad.icon_size, 48.0, 112.0, 72.0);
        self.launchpad.columns = self.launchpad.columns.clamp(4, 10);
        self.notifications.history_limit = self.notifications.history_limit.clamp(10, 500);
        self.spotlight.clipboard_limit = self.spotlight.clipboard_limit.clamp(5, 200);
        clamp(&mut self.stage.gap, 0.0, 40.0, 8.0);
        // Version 3: the Dock gains a Launchpad button and a Downloads stack.
        if self.version < 3
            && !self
                .dock
                .items
                .iter()
                .any(|i| i.kind == DockItemKind::Launchpad)
        {
            self.dock.items.insert(
                0,
                DockItem {
                    id: "launchpad".into(),
                    label: "Launchpad".into(),
                    kind: DockItemKind::Launchpad,
                    custom_icon: None,
                },
            );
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
    fn stacks_flatten_and_ids_stay_unique() {
        let mk = |id: &str| WidgetInstance {
            id: id.into(),
            kind: "clock".into(),
            w: 170.0,
            h: 170.0,
            ..Default::default()
        };
        let mut inner = mk("b");
        inner.stack = vec![mk("c")];
        let mut top = mk("a");
        top.stack = vec![inner, mk("a")];
        top.active = 9;
        let mut items = vec![top, mk("c")];
        sanitize_widgets(&mut items);
        let ids: Vec<String> = items.iter().flat_map(|w| w.ids()).collect();
        assert_eq!(ids, vec!["a", "b", "c"]);
        assert!(items[0].stack.iter().all(|m| m.stack.is_empty()));
        assert_eq!(items[0].active, 0);
    }

    #[test]
    fn widget_style_is_repaired() {
        let mut st = WidgetStyle {
            material: "plasma".into(),
            tint: "red".into(),
            accent: "#12ab3F".into(),
            opacity: Some(7.0),
            radius: Some(f64::NAN),
            variant: "orbit; drop".into(),
            ..Default::default()
        };
        st.sanitize();
        assert_eq!(st.material, "");
        assert_eq!(st.tint, "");
        assert_eq!(st.accent, "#12ab3F");
        assert_eq!(st.opacity, Some(1.0));
        assert_eq!(st.radius, Some(22.0));
        assert_eq!(st.variant, "orbitdrop");
    }

    #[test]
    fn version_2_docks_gain_launchpad_once() {
        let mut s = Settings::default();
        s.version = 2;
        s.dock.items.retain(|i| i.kind != DockItemKind::Launchpad);
        let before = s.dock.items.len();
        s.sanitize();
        assert_eq!(s.dock.items.len(), before + 1);
        assert_eq!(s.dock.items[0].kind, DockItemKind::Launchpad);
        assert_eq!(s.version, SETTINGS_VERSION);
        // Removing it afterwards is respected.
        s.dock.items.remove(0);
        s.sanitize();
        assert!(!s
            .dock
            .items
            .iter()
            .any(|i| i.kind == DockItemKind::Launchpad));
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
        assert_eq!(
            s.appearance.glass_opacity,
            Appearance::default().glass_opacity
        );
        assert_eq!(s.appearance.accent, "#0a84ff");
        let ids: std::collections::HashSet<_> = s.dock.items.iter().map(|i| &i.id).collect();
        assert_eq!(ids.len(), s.dock.items.len());
        assert_eq!(s.sanitize(), 0);
    }

    #[test]
    fn dock_item_json_shape() {
        let items = default_dock_items();
        let item = items.iter().find(|i| i.id == "explorer").unwrap();
        let v = serde_json::to_value(item).unwrap();
        assert_eq!(v["type"], "app");
        assert_eq!(v["target"], "C:\\Windows\\explorer.exe");
    }
}

/// Repairs a widget list: unique ids, sane boxes, valid styles, stacks one
/// level deep, active face in range.
pub fn sanitize_widgets(items: &mut Vec<WidgetInstance>) {
    let mut seen = std::collections::HashSet::new();
    items.retain(|w| !w.id.is_empty() && seen.insert(w.id.clone()));
    for w in items.iter_mut() {
        fix_box(w);
        w.style.sanitize();
        // A stacked widget cannot carry its own stack: flatten it.
        let mut flat = Vec::new();
        for mut m in std::mem::take(&mut w.stack) {
            let inner = std::mem::take(&mut m.stack);
            m.active = 0;
            m.style.sanitize();
            for id in std::iter::once(m.id.clone()) {
                if seen.insert(id) {
                    flat.push(m.clone());
                }
            }
            for mut i in inner {
                i.active = 0;
                i.style.sanitize();
                if seen.insert(i.id.clone()) {
                    flat.push(i);
                }
            }
        }
        w.stack = flat;
        if w.active > w.stack.len() {
            w.active = 0;
        }
    }
}

fn fix_box(w: &mut WidgetInstance) {
    let ok = |v: f64| v.is_finite();
    if !ok(w.x) || !ok(w.y) {
        w.x = 40.0;
        w.y = 80.0;
    }
    w.x = w.x.clamp(-4000.0, 16000.0);
    w.y = w.y.clamp(-4000.0, 16000.0);
    w.w = if ok(w.w) {
        w.w.clamp(80.0, 2400.0)
    } else {
        170.0
    };
    w.h = if ok(w.h) {
        w.h.clamp(60.0, 2400.0)
    } else {
        170.0
    };
}

// --------------------------------------------------------------- visualizer

/// Look of the music visualizer. Widgets may override any of it in their
/// own config.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Visualizer {
    /// bars, radial, orbit, wave, aurora, nebula, crystal, matrix,
    /// phosphor, liquid, geometry
    pub scene: String,
    /// album, accent, sunset, ocean, mono, neon, custom
    pub palette: String,
    /// Two #rrggbb colors used by the "custom" palette.
    pub colors: Vec<String>,
    /// Gain applied to the signal, 0.2..4.
    pub sensitivity: f64,
    /// Animation speed multiplier, 0.25..3.
    pub speed: f64,
    /// Smoothing between frames, 0..0.95.
    pub smoothing: f64,
    /// "system" (what the PC plays) or "mic" (default microphone).
    pub source: String,
    /// transparent, glass, dark, album
    pub background: String,
    /// Glow around shapes.
    pub glow: bool,
    /// Mirror the shape (bars and waves).
    pub mirror: bool,
    /// 0..1 opacity of the scene itself.
    pub opacity: f64,
}

pub const VISUALIZER_SCENES: [&str; 11] = [
    "bars", "radial", "orbit", "wave", "aurora", "nebula", "crystal", "matrix", "phosphor",
    "liquid", "geometry",
];

impl Default for Visualizer {
    fn default() -> Self {
        Self {
            scene: "bars".into(),
            palette: "album".into(),
            colors: vec!["#0a84ff".into(), "#bf5af2".into()],
            sensitivity: 1.0,
            speed: 1.0,
            smoothing: 0.6,
            source: "system".into(),
            background: "transparent".into(),
            glow: true,
            mirror: false,
            opacity: 1.0,
        }
    }
}

impl Visualizer {
    pub fn sanitize(&mut self) {
        let d = Visualizer::default();
        if !VISUALIZER_SCENES.contains(&self.scene.as_str()) {
            self.scene = d.scene.clone();
        }
        if ![
            "album", "accent", "sunset", "ocean", "mono", "neon", "custom",
        ]
        .contains(&self.palette.as_str())
        {
            self.palette = d.palette.clone();
        }
        self.colors.retain(|c| !c.is_empty() && is_hex_color(c));
        self.colors.truncate(4);
        if self.colors.len() < 2 {
            self.colors = d.colors.clone();
        }
        if !["system", "mic"].contains(&self.source.as_str()) {
            self.source = d.source.clone();
        }
        if !["transparent", "glass", "dark", "album"].contains(&self.background.as_str()) {
            self.background = d.background.clone();
        }
        clamp(&mut self.sensitivity, 0.2, 4.0, 1.0);
        clamp(&mut self.speed, 0.25, 3.0, 1.0);
        clamp(&mut self.smoothing, 0.0, 0.95, 0.6);
        clamp(&mut self.opacity, 0.1, 1.0, 1.0);
    }
}
