//! Tiling layouts: pure geometry, no Windows calls.
//!
//! `arrange` splits an area into one rectangle per window for a layout,
//! with gaps. `neighbor` finds the tile in a direction, for focus and swap
//! commands.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn inset(self, d: i32) -> Self {
        Rect {
            x: self.x + d,
            y: self.y + d,
            w: (self.w - 2 * d).max(1),
            h: (self.h - 2 * d).max(1),
        }
    }
    pub fn cx(&self) -> i32 {
        self.x + self.w / 2
    }
    pub fn cy(&self) -> i32 {
        self.y + self.h / 2
    }
}

pub const LAYOUTS: [&str; 5] = ["dwindle", "master", "columns", "grid", "monocle"];

/// The layout after `name` in `LAYOUTS` (wrapping).
pub fn next_layout(name: &str) -> &'static str {
    let i = LAYOUTS.iter().position(|l| *l == name).unwrap_or(0);
    LAYOUTS[(i + 1) % LAYOUTS.len()]
}

/// Splits `r` at `ratio` along its longer side (or `vertical` if given).
fn split(r: Rect, ratio: f32, vertical: bool) -> (Rect, Rect) {
    if vertical {
        let a = (r.w as f32 * ratio).round() as i32;
        (Rect::new(r.x, r.y, a, r.h), Rect::new(r.x + a, r.y, r.w - a, r.h))
    } else {
        let a = (r.h as f32 * ratio).round() as i32;
        (Rect::new(r.x, r.y, r.w, a), Rect::new(r.x, r.y + a, r.w, r.h - a))
    }
}

/// One rectangle per window. `area` is the usable area (outer gaps already
/// taken off), `gap` the space between windows, `ratio` the share of the
/// first window (dwindle's first split, the master column).
pub fn arrange(layout: &str, area: Rect, n: usize, gap: i32, ratio: f32) -> Vec<Rect> {
    if n == 0 {
        return vec![];
    }
    let ratio = ratio.clamp(0.15, 0.85);
    let raw: Vec<Rect> = match layout {
        "monocle" => vec![area; n],
        "columns" => {
            let w = area.w / n as i32;
            (0..n)
                .map(|i| {
                    let x = area.x + w * i as i32;
                    let ww = if i + 1 == n { area.x + area.w - x } else { w };
                    Rect::new(x, area.y, ww, area.h)
                })
                .collect()
        }
        "grid" => {
            let cols = (n as f64).sqrt().ceil() as usize;
            let rows = n.div_ceil(cols);
            let mut v = Vec::with_capacity(n);
            for i in 0..n {
                let row = i / cols;
                // The last row stretches its windows over the full width.
                let in_row = if row + 1 == rows { n - row * cols } else { cols };
                let col = i % cols;
                let w = area.w / in_row as i32;
                let h = area.h / rows as i32;
                let x = area.x + w * col as i32;
                let y = area.y + h * row as i32;
                let ww = if col + 1 == in_row { area.x + area.w - x } else { w };
                let hh = if row + 1 == rows { area.y + area.h - y } else { h };
                v.push(Rect::new(x, y, ww, hh));
            }
            v
        }
        "master" => {
            if n == 1 {
                vec![area]
            } else {
                let (m, rest) = split(area, ratio, true);
                let k = (n - 1) as i32;
                let h = rest.h / k;
                let mut v = vec![m];
                for i in 0..k {
                    let y = rest.y + h * i;
                    let hh = if i + 1 == k { rest.y + rest.h - y } else { h };
                    v.push(Rect::new(rest.x, y, rest.w, hh));
                }
                v
            }
        }
        // Dwindle: each window halves the space left, alternating the
        // longer side, like Hyprland's default.
        _ => {
            let mut v = Vec::with_capacity(n);
            let mut rest = area;
            for i in 0..n {
                if i + 1 == n {
                    v.push(rest);
                    break;
                }
                let r = if i == 0 { ratio } else { 0.5 };
                let (a, b) = split(rest, r, rest.w >= rest.h);
                v.push(a);
                rest = b;
            }
            v
        }
    };
    let half = gap / 2;
    raw.into_iter()
        .map(|r| {
            // Inner gaps only between tiles: shrink edges that touch
            // another tile, not the outer border of the area.
            let l = if r.x > area.x { half } else { 0 };
            let t = if r.y > area.y { half } else { 0 };
            let rr = if r.x + r.w < area.x + area.w { gap - half } else { 0 };
            let b = if r.y + r.h < area.y + area.h { gap - half } else { 0 };
            Rect::new(r.x + l, r.y + t, (r.w - l - rr).max(1), (r.h - t - b).max(1))
        })
        .collect()
}

/// The index of the tile next to `from` in `dir` ("left", "right", "up",
/// "down"): the nearest one whose centre lies that way, preferring tiles
/// that overlap on the other axis.
pub fn neighbor(tiles: &[Rect], from: usize, dir: &str) -> Option<usize> {
    let a = *tiles.get(from)?;
    let mut best: Option<(i64, usize)> = None;
    for (i, b) in tiles.iter().enumerate() {
        if i == from {
            continue;
        }
        let (ahead, overlap) = match dir {
            "left" => (b.cx() < a.cx() && b.x < a.x, b.y < a.y + a.h && a.y < b.y + b.h),
            "right" => (b.cx() > a.cx() && b.x + b.w > a.x + a.w, b.y < a.y + a.h && a.y < b.y + b.h),
            "up" => (b.cy() < a.cy() && b.y < a.y, b.x < a.x + a.w && a.x < b.x + b.w),
            "down" => (b.cy() > a.cy() && b.y + b.h > a.y + a.h, b.x < a.x + a.w && a.x < b.x + b.w),
            _ => return None,
        };
        if !ahead {
            continue;
        }
        let dx = (b.cx() - a.cx()) as i64;
        let dy = (b.cy() - a.cy()) as i64;
        let d = dx * dx + dy * dy + if overlap { 0 } else { 1 << 40 };
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

/// A rectangle centred in `area`, `fw`×`fh` of its size.
pub fn centered(area: Rect, fw: f32, fh: f32) -> Rect {
    let w = (area.w as f32 * fw) as i32;
    let h = (area.h as f32 * fh) as i32;
    Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h)
}

/// Linear interpolation between two rectangles with an ease-out curve,
/// `t` from 0 to 1 (window move animations).
pub fn lerp(a: Rect, b: Rect, t: f32) -> Rect {
    let e = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    let f = |x: i32, y: i32| x + ((y - x) as f32 * e).round() as i32;
    Rect::new(f(a.x, b.x), f(a.y, b.y), f(a.w, b.w), f(a.h, b.h))
}

#[cfg(test)]
mod tests {
    use super::*;
    const AREA: Rect = Rect { x: 0, y: 0, w: 1000, h: 600 };

    fn covers(v: &[Rect]) -> i64 {
        v.iter().map(|r| r.w as i64 * r.h as i64).sum()
    }

    #[test]
    fn every_layout_gives_one_tile_per_window_without_gaps_covering_the_area() {
        for l in LAYOUTS {
            for n in 1..=7 {
                let v = arrange(l, AREA, n, 0, 0.5);
                assert_eq!(v.len(), n, "{l} {n}");
                if l != "monocle" {
                    assert_eq!(covers(&v), 600_000, "{l} {n}");
                }
                for r in &v {
                    assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 1000 && r.y + r.h <= 600);
                }
            }
        }
    }

    #[test]
    fn dwindle_splits_the_longer_side_first() {
        let v = arrange("dwindle", AREA, 3, 0, 0.5);
        assert_eq!(v[0], Rect::new(0, 0, 500, 600));
        assert_eq!(v[1], Rect::new(500, 0, 500, 300));
        assert_eq!(v[2], Rect::new(500, 300, 500, 300));
    }

    #[test]
    fn master_keeps_its_ratio_and_stacks_the_rest() {
        let v = arrange("master", AREA, 3, 0, 0.6);
        assert_eq!(v[0], Rect::new(0, 0, 600, 600));
        assert_eq!(v[1], Rect::new(600, 0, 400, 300));
        assert_eq!(v[2].y + v[2].h, 600);
    }

    #[test]
    fn gaps_appear_only_between_tiles() {
        let v = arrange("columns", AREA, 2, 10, 0.5);
        assert_eq!(v[0], Rect::new(0, 0, 495, 600));
        assert_eq!(v[1], Rect::new(505, 0, 495, 600));
    }

    #[test]
    fn grid_stretches_the_last_row() {
        let v = arrange("grid", AREA, 3, 0, 0.5);
        assert_eq!(v[2], Rect::new(0, 300, 1000, 300));
    }

    #[test]
    fn neighbors_follow_the_direction() {
        let v = arrange("dwindle", AREA, 3, 0, 0.5);
        assert_eq!(neighbor(&v, 0, "right"), Some(1));
        assert_eq!(neighbor(&v, 2, "left"), Some(0));
        assert_eq!(neighbor(&v, 1, "down"), Some(2));
        assert_eq!(neighbor(&v, 2, "up"), Some(1));
        assert_eq!(neighbor(&v, 0, "left"), None);
    }

    #[test]
    fn layouts_cycle_and_lerp_ends_on_target() {
        assert_eq!(next_layout("monocle"), "dwindle");
        assert_eq!(next_layout("dwindle"), "master");
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(100, 50, 200, 100);
        assert_eq!(lerp(a, b, 1.0), b);
        assert_eq!(lerp(a, b, 0.0), a);
    }
}
