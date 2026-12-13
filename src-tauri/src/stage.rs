//! Stage Manager: window snapping and window groups.
//!
//! Only documented window APIs are used (SetWindowPos, ShowWindow,
//! EnumWindows). Windows of elevated programs cannot be moved from a normal
//! process (UIPI); they are skipped. Virtual desktops are not switched: the
//! public COM interface cannot do it, so "workspaces" are window groups.

use crate::state::AppState;
use glasswork_core::settings::{SavedWindow, WindowGroup};
use glasswork_win as win;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Snap {
    Left,
    Right,
    Top,
    Bottom,
    Fill,
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    LeftThird,
    CenterThird,
    RightThird,
    LeftTwoThirds,
    RightTwoThirds,
}

/// The rectangle (x, y, w, h) a snap gives inside the work area
/// (left, top, right, bottom), with `gap` pixels around and between windows.
pub fn snap_rect(snap: Snap, wa: (i32, i32, i32, i32), gap: i32) -> (i32, i32, i32, i32) {
    let (l, t, r, b) = wa;
    let (x0, y0) = (l + gap, t + gap);
    let (w, h) = ((r - l - gap * 2).max(100), (b - t - gap * 2).max(100));
    let half_w = (w - gap) / 2;
    let half_h = (h - gap) / 2;
    let third = (w - gap * 2) / 3;
    match snap {
        Snap::Left => (x0, y0, half_w, h),
        Snap::Right => (x0 + half_w + gap, y0, w - half_w - gap, h),
        Snap::Top => (x0, y0, w, half_h),
        Snap::Bottom => (x0, y0 + half_h + gap, w, h - half_h - gap),
        Snap::Fill => (x0, y0, w, h),
        Snap::Center => {
            let (cw, ch) = (w * 7 / 10, h * 8 / 10);
            (x0 + (w - cw) / 2, y0 + (h - ch) / 2, cw, ch)
        }
        Snap::TopLeft => (x0, y0, half_w, half_h),
        Snap::TopRight => (x0 + half_w + gap, y0, w - half_w - gap, half_h),
        Snap::BottomLeft => (x0, y0 + half_h + gap, half_w, h - half_h - gap),
        Snap::BottomRight => (
            x0 + half_w + gap,
            y0 + half_h + gap,
            w - half_w - gap,
            h - half_h - gap,
        ),
        Snap::LeftThird => (x0, y0, third, h),
        Snap::CenterThird => (x0 + third + gap, y0, third, h),
        Snap::RightThird => (x0 + (third + gap) * 2, y0, w - (third + gap) * 2, h),
        Snap::LeftTwoThirds => (x0, y0, third * 2 + gap, h),
        Snap::RightTwoThirds => (x0 + third + gap, y0, w - third - gap, h),
    }
}

/// Snaps a window (default: the foreground app window).
pub fn snap_window(h: isize, snap: Snap, gap: f64) {
    let Some(wa) = win::winlist::work_area_of(h) else {
        return;
    };
    let scale = win::glass::dpi_scale_of(h);
    let (x, y, w, hh) = snap_rect(snap, wa, (gap * scale).round() as i32);
    win::winlist::place(h, x, y, w, hh);
}

pub fn snap_foreground(snap: Snap, gap: f64) {
    if let Some(h) = win::winlist::foreground_app() {
        snap_window(h, snap, gap);
    }
}

fn exe_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Windows on screen, grouped by app, for the Stage Manager overview.
pub fn overview(app: &AppHandle) -> Value {
    let s = app.state::<AppState>().settings.read().clone();
    let wins = win::winlist::list();
    let mut apps: Vec<(String, Vec<Value>)> = Vec::new();
    for w in &wins {
        let key = if w.exe.is_empty() {
            w.title.clone()
        } else {
            w.exe.clone()
        };
        let entry = json!({
            "hwnd": w.hwnd,
            "title": w.title,
            "exe": w.exe,
            "minimized": w.minimized,
            "foreground": w.foreground,
        });
        match apps.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(entry),
            None => apps.push((key, vec![entry])),
        }
    }
    let apps: Vec<Value> = apps
        .into_iter()
        .map(|(exe, windows)| json!({"exe": exe, "name": pretty(&exe), "windows": windows}))
        .collect();
    json!({"apps": apps, "groups": s.stage.groups})
}

fn pretty(exe: &str) -> String {
    let stem = std::path::Path::new(exe)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| exe.to_string());
    let mut c = stem.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => stem,
    }
}

/// Captures the windows on screen (not minimized) as a group.
pub fn capture(name: &str, id: String) -> WindowGroup {
    let mut windows = Vec::new();
    for w in win::winlist::list() {
        if w.minimized || w.exe.is_empty() {
            continue;
        }
        let Some(r) = win::winlist::rect(w.hwnd) else {
            continue;
        };
        let Some((l, t, rr, b)) = win::winlist::work_area_of(w.hwnd) else {
            continue;
        };
        let (ww, wh) = ((rr - l).max(1) as f64, (b - t).max(1) as f64);
        windows.push(SavedWindow {
            exe: w.exe.clone(),
            title: w.title.chars().take(60).collect(),
            x: (r.left - l) as f64 / ww,
            y: (r.top - t) as f64 / wh,
            w: (r.right - r.left) as f64 / ww,
            h: (r.bottom - r.top) as f64 / wh,
            maximized: win::winlist::is_maximized(w.hwnd),
        });
    }
    WindowGroup {
        id,
        name: name.to_string(),
        windows,
    }
}

/// Puts a group on stage: its windows are restored to their saved places
/// (missing apps are started), and, if asked, every other window is
/// minimized.
pub fn apply(group: &WindowGroup, minimize_others: bool) {
    let wins = win::winlist::list();
    let mut used: Vec<isize> = Vec::new();
    for sw in &group.windows {
        let want = exe_name(&sw.exe);
        let candidates: Vec<&win::winlist::AppWindow> = wins
            .iter()
            .filter(|w| exe_name(&w.exe) == want && !used.contains(&w.hwnd))
            .collect();
        let found = candidates
            .iter()
            .find(|w| !sw.title.is_empty() && w.title.contains(&sw.title))
            .or_else(|| candidates.first())
            .copied();
        match found {
            Some(w) => {
                used.push(w.hwnd);
                win::winlist::restore(w.hwnd);
                if sw.maximized {
                    win::winlist::maximize(w.hwnd);
                } else if let Some((l, t, r, b)) = win::winlist::work_area_of(w.hwnd) {
                    let (ww, wh) = ((r - l) as f64, (b - t) as f64);
                    win::winlist::place(
                        w.hwnd,
                        l + (sw.x * ww).round() as i32,
                        t + (sw.y * wh).round() as i32,
                        (sw.w * ww).round() as i32,
                        (sw.h * wh).round() as i32,
                    );
                }
            }
            None => {
                let _ = win::launch::open(&sw.exe, "");
            }
        }
    }
    if minimize_others {
        for w in &wins {
            if !used.contains(&w.hwnd) && !w.minimized {
                win::winlist::minimize(w.hwnd);
            }
        }
    }
    if let Some(first) = used.first() {
        win::winlist::activate(*first, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WA: (i32, i32, i32, i32) = (0, 0, 1000, 800);

    #[test]
    fn halves_split_with_one_gap_between() {
        let l = snap_rect(Snap::Left, WA, 10);
        let r = snap_rect(Snap::Right, WA, 10);
        assert_eq!(l.0, 10);
        assert_eq!(r.0, l.0 + l.2 + 10);
        assert_eq!(r.0 + r.2, 990);
        assert_eq!(l.3, 780);
    }

    #[test]
    fn thirds_cover_the_width() {
        let a = snap_rect(Snap::LeftThird, WA, 8);
        let b = snap_rect(Snap::CenterThird, WA, 8);
        let c = snap_rect(Snap::RightThird, WA, 8);
        assert_eq!(b.0, a.0 + a.2 + 8);
        assert_eq!(c.0, b.0 + b.2 + 8);
        assert_eq!(c.0 + c.2, 992);
    }

    #[test]
    fn quarters_meet_in_the_middle() {
        let tl = snap_rect(Snap::TopLeft, WA, 0);
        let br = snap_rect(Snap::BottomRight, WA, 0);
        assert_eq!((tl.0 + tl.2, tl.1 + tl.3), (br.0, br.1));
        assert_eq!((br.0 + br.2, br.1 + br.3), (1000, 800));
    }

    #[test]
    fn center_is_centered_and_offset_work_area_respected() {
        let c = snap_rect(Snap::Center, (100, 30, 1100, 830), 0);
        assert_eq!(c.0 - 100, 1100 - (c.0 + c.2));
        assert_eq!(c.1 - 30, 830 - (c.1 + c.3));
    }
}
