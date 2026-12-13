//! Custom widgets made in the Widget Studio, or shared by the community.
//!
//! A custom widget is *data*, never code: a list of elements (text, values,
//! bars, rings, graphs, images, shapes) placed on a grid, whose content
//! comes from a fixed set of data bindings Glasswork provides. Every file is
//! validated here before it is saved or shown, so a shared widget can only
//! display things; it cannot run scripts, read files or reach the network.

use serde::{Deserialize, Serialize};

/// Format version written into every file.
pub const FORMAT: u32 = 1;
pub const MAX_ELEMENTS: usize = 64;
pub const MAX_TEXT: usize = 400;
pub const MAX_FILE_BYTES: usize = 256 * 1024;

/// Data a custom widget may show, and the permission each needs.
pub const BINDINGS: [(&str, &str); 18] = [
    ("", "none"),
    ("time", "none"),
    ("date", "none"),
    ("day", "none"),
    ("cpu", "system"),
    ("gpu", "system"),
    ("memory", "system"),
    ("disk", "system"),
    ("netDown", "system"),
    ("netUp", "system"),
    ("uptime", "system"),
    ("battery", "battery"),
    ("track", "music"),
    ("artist", "music"),
    ("art", "music"),
    ("progress", "music"),
    ("temperature", "weather"),
    ("condition", "weather"),
];

pub const KINDS: [&str; 9] = [
    "text", "value", "bar", "ring", "graph", "image", "art", "shape", "icon",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Element {
    /// One of KINDS.
    #[serde(rename = "type")]
    pub kind: String,
    /// Position and size in percent of the widget (0..100).
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Text with {tokens}, for text elements.
    pub text: String,
    /// Data binding (BINDINGS) for value/bar/ring/graph/text.
    pub bind: String,
    pub color: String,
    pub background: String,
    /// Font size in px, 6..200.
    pub size: f64,
    pub weight: u16,
    /// left, center, right
    pub align: String,
    /// rect, circle, line (shape); icon name (icon); image path (image).
    pub shape: String,
    pub radius: f64,
    pub opacity: f64,
    /// pulse, spin, float, glow or "" (none).
    pub animation: String,
}

impl Default for Element {
    fn default() -> Self {
        Self {
            kind: "text".into(),
            x: 10.0,
            y: 10.0,
            w: 80.0,
            h: 20.0,
            text: String::new(),
            bind: String::new(),
            color: String::new(),
            background: String::new(),
            size: 16.0,
            weight: 500,
            align: "left".into(),
            shape: String::new(),
            radius: 8.0,
            opacity: 1.0,
            animation: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct StudioWidget {
    pub format: u32,
    /// Lowercase letters, digits and dashes; also the file name.
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    /// Default size in px.
    pub width: f64,
    pub height: f64,
    /// CSS color or gradient of two hex colors ("#a,#b"), or "" for glass.
    pub background: String,
    /// Font family key: "", rounded, serif, mono, condensed.
    pub font: String,
    /// One of: Minimal, Glass, Dot-matrix, Terminal, Music, Clock, Game, Retro.
    pub style: String,
    pub elements: Vec<Element>,
    /// From the community library (read-only in the studio until duplicated).
    pub community: bool,
}

impl Default for StudioWidget {
    fn default() -> Self {
        Self {
            format: FORMAT,
            id: String::new(),
            name: "My Widget".into(),
            description: String::new(),
            author: String::new(),
            version: "1.0".into(),
            width: 356.0,
            height: 170.0,
            background: String::new(),
            font: String::new(),
            style: "Glass".into(),
            elements: Vec::new(),
            community: false,
        }
    }
}

fn clip(s: &mut String, n: usize) {
    if s.chars().count() > n {
        *s = s.chars().take(n).collect();
    }
}

/// A color is a #hex value (3, 6 or 8 digits) or empty.
fn safe_color(c: &str) -> bool {
    c.is_empty() || crate::settings::is_hex_color(c)
}

pub fn slug(name: &str) -> String {
    let mut s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_string();
    let s: String = s.chars().take(40).collect();
    if s.is_empty() {
        "widget".into()
    } else {
        s
    }
}

/// The permissions a widget's bindings need ("system", "music", ...).
pub fn permissions(w: &StudioWidget) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in &w.elements {
        let mut binds = vec![e.bind.clone()];
        // Tokens inside text count too.
        let mut rest = e.text.as_str();
        while let Some(i) = rest.find('{') {
            let Some(j) = rest[i..].find('}') else { break };
            binds.push(rest[i + 1..i + j].to_string());
            rest = &rest[i + j + 1..];
        }
        if e.kind == "art" {
            binds.push("art".into());
        }
        for b in binds {
            if let Some((_, p)) = BINDINGS.iter().find(|(k, _)| *k == b) {
                if *p != "none" && !out.iter().any(|x| x == p) {
                    out.push(p.to_string());
                }
            }
        }
    }
    out
}

/// Checks and repairs a widget. Errors are reasons to refuse the file;
/// anything merely out of range is clamped.
pub fn validate(mut w: StudioWidget) -> Result<StudioWidget, String> {
    if w.format > FORMAT {
        return Err(format!(
            "This widget needs a newer Glasswork (format {})",
            w.format
        ));
    }
    w.format = FORMAT;
    clip(&mut w.name, 60);
    clip(&mut w.description, 300);
    clip(&mut w.author, 60);
    clip(&mut w.version, 16);
    if w.name.trim().is_empty() {
        return Err("The widget needs a name".into());
    }
    w.id = slug(if w.id.is_empty() { &w.name } else { &w.id });
    w.width = w.width.clamp(80.0, 1600.0);
    w.height = w.height.clamp(60.0, 1200.0);
    if !["", "rounded", "serif", "mono", "condensed"].contains(&w.font.as_str()) {
        w.font.clear();
    }
    // Background: "" (glass), a color, or "a,b" for a gradient.
    if !w.background.split(',').all(|c| safe_color(c.trim())) || w.background.split(',').count() > 3
    {
        return Err("The background must be colors like #1a2b3c".into());
    }
    if w.elements.len() > MAX_ELEMENTS {
        return Err(format!("A widget can have at most {MAX_ELEMENTS} elements"));
    }
    for e in w.elements.iter_mut() {
        if !KINDS.contains(&e.kind.as_str()) {
            return Err(format!("Unknown element type \"{}\"", e.kind));
        }
        if !BINDINGS.iter().any(|(b, _)| *b == e.bind) {
            return Err(format!("Unknown data source \"{}\"", e.bind));
        }
        if !safe_color(&e.color) || !safe_color(&e.background) {
            return Err("Element colors must be like #1a2b3c".into());
        }
        clip(&mut e.text, MAX_TEXT);
        clip(&mut e.shape, 260);
        if e.kind == "image" {
            let lower = e.shape.to_lowercase();
            let ok_ext = [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"]
                .iter()
                .any(|x| lower.ends_with(x));
            if !e.shape.is_empty() && (!ok_ext || lower.starts_with("http") || lower.contains(".."))
            {
                return Err("Images must be local picture files".into());
            }
        } else if e.kind == "shape" {
            if !["rect", "circle", "line", ""].contains(&e.shape.as_str()) {
                e.shape = "rect".into();
            }
        } else if e.kind == "icon" {
            e.shape.retain(|c| c.is_ascii_alphanumeric() || c == '-');
        }
        e.x = e.x.clamp(-50.0, 150.0);
        e.y = e.y.clamp(-50.0, 150.0);
        e.w = e.w.clamp(1.0, 200.0);
        e.h = e.h.clamp(1.0, 200.0);
        e.size = e.size.clamp(6.0, 200.0);
        e.weight = e.weight.clamp(100, 900);
        e.radius = e.radius.clamp(0.0, 200.0);
        e.opacity = e.opacity.clamp(0.0, 1.0);
        if !["left", "center", "right"].contains(&e.align.as_str()) {
            e.align = "left".into();
        }
        if !["", "pulse", "spin", "float", "glow"].contains(&e.animation.as_str()) {
            e.animation.clear();
        }
    }
    Ok(w)
}

/// Parses and validates a widget file.
pub fn parse(text: &str) -> Result<StudioWidget, String> {
    if text.len() > MAX_FILE_BYTES {
        return Err("That file is too large to be a widget".into());
    }
    let w: StudioWidget =
        serde_json::from_str(text).map_err(|e| format!("Not a Glasswork widget: {e}"))?;
    validate(w)
}

/// A few ready-made widgets so the studio never starts empty.
pub fn samples() -> Vec<StudioWidget> {
    let el = |kind: &str, x: f64, y: f64, w: f64, h: f64| Element {
        kind: kind.into(),
        x,
        y,
        w,
        h,
        ..Default::default()
    };
    vec![
        StudioWidget {
            id: "terminal-stats".into(),
            name: "Terminal Stats".into(),
            description: "System load in a retro terminal.".into(),
            author: "Glasswork".into(),
            background: "#0b0f0c".into(),
            font: "mono".into(),
            style: "Terminal".into(),
            elements: vec![
                Element {
                    text: "> glasswork --stats".into(),
                    color: "#39ff88".into(),
                    size: 13.0,
                    ..el("text", 6.0, 8.0, 90.0, 14.0)
                },
                Element {
                    text: "CPU {cpu}   MEM {mem}".into(),
                    color: "#39ff88".into(),
                    size: 18.0,
                    weight: 700,
                    ..el("text", 6.0, 32.0, 90.0, 20.0)
                },
                Element {
                    bind: "cpu".into(),
                    color: "#39ff88".into(),
                    background: "#123321".into(),
                    radius: 0.0,
                    ..el("bar", 6.0, 62.0, 88.0, 8.0)
                },
                Element {
                    text: "up {uptime}".into(),
                    color: "#1f9a54".into(),
                    size: 12.0,
                    animation: "pulse".into(),
                    ..el("text", 6.0, 80.0, 90.0, 12.0)
                },
            ],
            ..Default::default()
        },
        StudioWidget {
            id: "dot-clock".into(),
            name: "Dot Clock".into(),
            description: "A big minimalist clock with the date.".into(),
            author: "Glasswork".into(),
            width: 170.0,
            height: 170.0,
            style: "Clock".into(),
            font: "rounded".into(),
            elements: vec![
                Element {
                    text: "{time}".into(),
                    size: 40.0,
                    weight: 700,
                    align: "center".into(),
                    ..el("text", 0.0, 28.0, 100.0, 30.0)
                },
                Element {
                    text: "{day}".into(),
                    size: 13.0,
                    align: "center".into(),
                    color: "#ff9f0a".into(),
                    ..el("text", 0.0, 62.0, 100.0, 12.0)
                },
            ],
            ..Default::default()
        },
        StudioWidget {
            id: "music-card".into(),
            name: "Music Card".into(),
            description: "Album art, track and a progress line.".into(),
            author: "Glasswork".into(),
            style: "Music".into(),
            background: "#1c1c2e,#3a1c4e".into(),
            elements: vec![
                Element {
                    radius: 12.0,
                    ..el("art", 5.0, 10.0, 34.0, 80.0)
                },
                Element {
                    text: "{track}".into(),
                    size: 16.0,
                    weight: 700,
                    color: "#ffffff".into(),
                    ..el("text", 45.0, 22.0, 52.0, 18.0)
                },
                Element {
                    text: "{artist}".into(),
                    size: 13.0,
                    color: "#c8c0e0".into(),
                    ..el("text", 45.0, 44.0, 52.0, 14.0)
                },
                Element {
                    bind: "progress".into(),
                    color: "#bf5af2".into(),
                    ..el("bar", 45.0, 70.0, 50.0, 4.0)
                },
            ],
            ..Default::default()
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        for s in samples() {
            assert!(validate(s.clone()).is_ok(), "{}", s.name);
        }
    }

    #[test]
    fn unsafe_content_is_refused() {
        let mut w = samples().remove(0);
        w.elements[0].color = "red;background:url(http://x)".into();
        assert!(validate(w).is_err());
        let mut w = samples().remove(0);
        w.elements[0].kind = "script".into();
        assert!(validate(w).is_err());
        let mut w = samples().remove(0);
        w.elements[0].kind = "image".into();
        w.elements[0].shape = "https://example.com/a.png".into();
        assert!(validate(w).is_err());
        let mut w = samples().remove(0);
        w.elements[0].bind = "password".into();
        assert!(validate(w).is_err());
        assert!(parse(&"x".repeat(MAX_FILE_BYTES + 1)).is_err());
    }

    #[test]
    fn permissions_follow_bindings() {
        let p = permissions(&samples()[2]);
        assert_eq!(p, vec!["music".to_string()]);
        let p = permissions(&samples()[0]);
        assert_eq!(p, vec!["system".to_string()]);
        assert!(permissions(&samples()[1]).is_empty());
    }

    #[test]
    fn values_are_clamped_and_named() {
        let mut w = StudioWidget {
            name: "  Hello World!! ".into(),
            ..Default::default()
        };
        w.elements.push(Element {
            x: 999.0,
            size: 1.0,
            opacity: 4.0,
            align: "middle".into(),
            ..Default::default()
        });
        let w = validate(w).unwrap();
        assert_eq!(w.id, "hello-world");
        assert_eq!(w.elements[0].x, 150.0);
        assert_eq!(w.elements[0].size, 6.0);
        assert_eq!(w.elements[0].opacity, 1.0);
        assert_eq!(w.elements[0].align, "left");
    }
}
