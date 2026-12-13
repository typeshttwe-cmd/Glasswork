//! Cursor schemes: points the per-role values under `HKCU\Control Panel\Cursors`
//! at .cur/.ani files from a folder (the same values the Mouse control panel
//! writes) and asks Windows to reload them. The previous values are returned
//! so the caller can store them and restore later.

use crate::{reg, Res};
use std::collections::BTreeMap;
use std::path::Path;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETCURSORS,
};

const KEY: &str = "Control Panel\\Cursors";

/// Registry role → file-name stems commonly used by cursor packs.
pub const ROLES: &[(&str, &[&str])] = &[
    (
        "Arrow",
        &["arrow", "normal", "pointer", "default", "normal select"],
    ),
    ("Help", &["help", "helpsel", "help select"]),
    (
        "AppStarting",
        &["appstarting", "working", "work", "background"],
    ),
    ("Wait", &["wait", "busy"]),
    (
        "Crosshair",
        &["crosshair", "cross", "precision", "precision select"],
    ),
    ("IBeam", &["ibeam", "text", "beam", "text select"]),
    ("NWPen", &["nwpen", "handwriting", "pen"]),
    ("No", &["no", "unavailable", "unavail"]),
    (
        "SizeNS",
        &["sizens", "vert", "vertical", "ns", "vertical resize"],
    ),
    (
        "SizeWE",
        &["sizewe", "horz", "horizontal", "ew", "horizontal resize"],
    ),
    (
        "SizeNWSE",
        &["sizenwse", "dgn1", "diagonal1", "nwse", "diagonal resize 1"],
    ),
    (
        "SizeNESW",
        &["sizenesw", "dgn2", "diagonal2", "nesw", "diagonal resize 2"],
    ),
    ("SizeAll", &["sizeall", "move"]),
    (
        "UpArrow",
        &["uparrow", "alternate", "up", "alternate select"],
    ),
    ("Hand", &["hand", "link", "link select"]),
    ("Pin", &["pin", "location"]),
    ("Person", &["person"]),
];

fn reload() {
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETCURSORS,
            0,
            None,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
}

pub fn current() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (role, _) in ROLES {
        m.insert(
            role.to_string(),
            reg::get_string(reg::HKCU, KEY, role).unwrap_or_default(),
        );
    }
    m.insert(
        String::new(),
        reg::get_string(reg::HKCU, KEY, "").unwrap_or_default(),
    );
    m
}

/// Matches files in `folder` to roles. Returns role → file path.
pub fn match_folder(folder: &Path) -> BTreeMap<String, String> {
    let mut files: Vec<(String, String)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_str()?.to_lowercase();
            if ext != "cur" && ext != "ani" {
                return None;
            }
            Some((
                p.file_stem()?.to_str()?.to_lowercase(),
                p.to_string_lossy().into_owned(),
            ))
        })
        .collect();
    files.sort();
    let mut out = BTreeMap::new();
    for (role, stems) in ROLES {
        // Exact stem first, then "contains".
        let hit = files
            .iter()
            .find(|(s, _)| stems.iter().any(|x| s == x))
            .or_else(|| {
                files
                    .iter()
                    .find(|(s, _)| stems.iter().any(|x| x.len() > 3 && s.contains(x)))
            });
        if let Some((_, p)) = hit {
            out.insert(role.to_string(), p.clone());
        }
    }
    out
}

/// Applies a folder as the cursor scheme. Returns the previous values.
pub fn apply_folder(folder: &Path) -> Res<BTreeMap<String, String>> {
    let map = match_folder(folder);
    if !map.contains_key("Arrow") {
        return Err("The folder has no normal-select (arrow) cursor (.cur or .ani)".into());
    }
    let previous = current();
    for (role, path) in &map {
        reg::set_string(reg::HKCU, KEY, role, path, true)?;
    }
    reg::set_string(reg::HKCU, KEY, "", "Glasswork", false)?;
    reload();
    Ok(previous)
}

pub fn restore(previous: &BTreeMap<String, String>) -> Res<()> {
    for (role, path) in previous {
        reg::set_string(reg::HKCU, KEY, role, path, true)?;
    }
    reload();
    Ok(())
}
