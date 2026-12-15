//! The tiling window manager of the Caelestia and Serpantinum environments.
//!
//! One thread owns all state. Window events (shown, destroyed, minimized,
//! dragged, focused) and actions (shortcuts, the overview, bars) arrive on
//! a channel; a short debounce turns bursts of events into one re-layout.
//!
//! Per monitor, the windows of the desktop in front are laid out with the
//! environment's layout (`glasswork_core::tiling`). Windows that are not
//! resizable, dialogs, fullscreen apps and games, maximized windows,
//! minimized windows and windows matching a "float"/"ignore" rule are left
//! alone. Grouped windows share one tile (the others wait behind it, with
//! tabs drawn by the bar). The special workspace keeps windows minimized
//! until shown on top of the current one.
//!
//! Everything is reversible: leaving the environment puts windows back where
//! they were before it (`modes.rs`), and when tiling
//! stops, frame colours and corners are reset to Windows' defaults, and
//! windows hidden in the special workspace are shown again (on exit too,
//! and by the watchdog after a crash, via the restore journal).

use crate::glide;
use crate::state::AppState;
use glasswork_core::environments::{self, Wm};
use glasswork_core::tiling::{self, Rect};
use glasswork_win::{fullscreen, glass, keyhook, vdesk, winlist, wm};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

enum Msg {
    Event(wm::Event, isize),
    Action(String),
    Settings,
    DesktopChanged,
    Forget(isize),
    /// The split ratio while Win+right-dragging a tiled window.
    Ratio(f32),
    /// Answers once every window is back to normal.
    Stop(mpsc::Sender<()>),
}

#[derive(Default)]
struct Tiler {
    on: bool,
    wm: Wm,
    accent: u32,
    order: Vec<isize>,
    floating: HashSet<isize>,
    forced_tile: HashSet<isize>,
    fullscreen: HashMap<isize, (i32, i32, i32, i32)>,
    groups: Vec<Vec<isize>>,
    special: Vec<isize>,
    special_shown: bool,
    /// Small windows pinned above the others.
    pip: HashSet<isize>,
    seen: HashSet<isize>,
    framed: HashSet<isize>,
    focused: isize,
    dragging: Option<isize>,
    placed: HashMap<isize, Rect>,
    ratio: f32,
    layout: String,
    /// Tiles of the last layout, per window (for focus/swap and the bar).
    tiles: HashMap<isize, Rect>,
}

static TX: OnceLock<Mutex<mpsc::Sender<Msg>>> = OnceLock::new();
fn send(m: Msg) {
    if let Some(tx) = TX.get() {
        if let Ok(t) = tx.lock() {
            let _ = t.send(m);
        }
    }
}

fn colorref(hex: &str) -> Option<u32> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    let (r, g, b) = ((v >> 16) & 255, (v >> 8) & 255, v & 255);
    Some(r | (g << 8) | (b << 16))
}

/// The window actions apply to. In sandbox mode Glasswork runs on a
/// separate desktop, so this is the top window of that desktop and never
/// the user's real foreground window.
fn active_window() -> isize {
    if crate::sandbox() {
        wm::windows().first().map(|w| w.hwnd).unwrap_or(0)
    } else {
        wm::foreground()
    }
}

fn rect_of(f: (i32, i32, i32, i32)) -> Rect {
    Rect::new(f.0, f.1, f.2 - f.0, f.3 - f.1)
}

fn close_to(a: Rect, b: Rect) -> bool {
    (a.x - b.x).abs() <= 2 && (a.y - b.y).abs() <= 2 && (a.w - b.w).abs() <= 2 && (a.h - b.h).abs() <= 2
}

/// Height of the tab strip above a group, physical px at 100 %.
const GROUP_TABS: i32 = 26;

impl Tiler {
    fn rule(&self, w: &wm::Win) -> Option<String> {
        environments::rule_for(&self.wm.rules, &w.exe, &w.class, &w.title).map(String::from)
    }

    /// True when the window takes part in tiling right now.
    fn tileable(&self, w: &wm::Win) -> bool {
        if w.other_desktop || w.minimized || w.maximized || w.fullscreen || w.dialog {
            return false;
        }
        if self.floating.contains(&w.hwnd)
            || self.fullscreen.contains_key(&w.hwnd)
            || self.special.contains(&w.hwnd)
            || self.dragging == Some(w.hwnd)
        {
            return false;
        }
        match self.rule(w).as_deref() {
            Some("float" | "ignore") => return false,
            Some("tile") => return true,
            _ => {}
        }
        if self.forced_tile.contains(&w.hwnd) {
            return true;
        }
        w.resizable
    }

    /// First sight of a window: apply its rule once.
    fn first_sight(&mut self, w: &wm::Win) {
        if !self.seen.insert(w.hwnd) {
            return;
        }
        match self.rule(w).as_deref() {
            Some(a) if a.starts_with("workspace ") => {
                if let Some(n) = a[10..].trim().parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                    if !crate::sandbox() {
                        let _ = vdesk::ensure_count(n + 1);
                        let _ = vdesk::move_window(w.hwnd, n);
                    }
                }
            }
            Some("pin") if !crate::sandbox() => {
                let _ = vdesk::pin_window(w.hwnd, true);
            }
            _ => {}
        }
    }

    fn publish_fullscreen(&self) {
        fullscreen::set_made(self.fullscreen.keys().copied().collect());
    }

    fn group_of(&self, h: isize) -> Option<usize> {
        self.groups.iter().position(|g| g.contains(&h))
    }

    fn frame(&mut self, wins: &[wm::Win]) {
        let want_corners = match self.wm.corners.as_str() {
            "square" => 1,
            "round" => 2,
            "small" => 3,
            _ => 0,
        };
        for w in wins.iter().filter(|w| !w.other_desktop) {
            let mine = self.on && (self.wm.borders || want_corners != 0);
            if !mine {
                if self.framed.remove(&w.hwnd) {
                    wm::reset_frame(w.hwnd);
                }
                continue;
            }
            if want_corners != 0 {
                wm::set_corners(w.hwnd, want_corners);
            }
            if self.wm.borders {
                // Focused: the accent; others: DWM's "no border".
                wm::set_border(
                    w.hwnd,
                    if w.hwnd == self.focused { self.accent } else { 0xFFFF_FFFE },
                );
            }
            self.framed.insert(w.hwnd);
        }
    }

    fn unframe_all(&mut self) {
        for h in self.framed.drain() {
            if wm::is_window(h) {
                wm::reset_frame(h);
            }
        }
    }

    fn show_special(&mut self) {
        for &h in &self.special {
            if wm::is_window(h) {
                wm::show(h);
            }
        }
    }

    /// Lays out every monitor. Returns the moves made (window, from, to).
    fn retile(&mut self, app: &AppHandle) -> Vec<(isize, Rect, Rect)> {
        let wins = wm::windows();
        let live: HashSet<isize> = wins.iter().map(|w| w.hwnd).collect();
        self.order.retain(|h| live.contains(h));
        self.floating.retain(|h| live.contains(h));
        self.forced_tile.retain(|h| live.contains(h));
        self.fullscreen.retain(|h, _| live.contains(h));
        self.pip.retain(|h| live.contains(h));
        self.publish_fullscreen();
        self.special.retain(|h| wm::is_window(*h));
        self.seen.retain(|h| live.contains(h));
        self.placed.retain(|h, _| live.contains(h));
        for g in &mut self.groups {
            g.retain(|h| live.contains(h));
        }
        self.groups.retain(|g| g.len() > 1);
        self.framed.retain(|h| live.contains(h));
        for w in &wins {
            self.first_sight(w);
        }
        self.frame(&wins);
        self.tiles.clear();
        if !self.on || !self.wm.tiling {
            self.emit(app);
            return vec![];
        }
        let mons = wm::monitors();
        let tileable: Vec<&wm::Win> = wins.iter().filter(|w| self.tileable(w)).collect();
        // New windows join the end of the order (dwindle splits the last
        // tile, as in Hyprland).
        for w in &tileable {
            if !self.order.contains(&w.hwnd) {
                self.order.push(w.hwnd);
            }
        }
        let by_h: HashMap<isize, &wm::Win> = tileable.iter().map(|w| (w.hwnd, *w)).collect();
        let mut moves = Vec::new();
        for (mi, m) in mons.iter().enumerate() {
            // Slots: one per ungrouped window, one per group (at the
            // position of its first member in the order).
            let mut slots: Vec<Vec<isize>> = Vec::new();
            let mut used: HashSet<usize> = HashSet::new();
            for &h in &self.order {
                let Some(w) = by_h.get(&h) else { continue };
                if wm::monitor_index(&mons, w.frame) != mi {
                    continue;
                }
                match self.group_of(h) {
                    Some(g) => {
                        if used.insert(g) {
                            let members: Vec<isize> = self.groups[g]
                                .iter()
                                .copied()
                                .filter(|x| by_h.contains_key(x))
                                .collect();
                            slots.push(members);
                        }
                    }
                    None => slots.push(vec![h]),
                }
            }
            if slots.is_empty() {
                continue;
            }
            let wa = rect_of(m.work);
            let out = (self.wm.gaps_out as f64 * m.dpi_scale) as i32;
            let gap = (self.wm.gaps_in as f64 * m.dpi_scale) as i32;
            let area = wa.inset(out);
            let rects = tiling::arrange(&self.layout, area, slots.len(), gap, self.ratio);
            for (slot, r) in slots.iter().zip(rects) {
                let mut target = r;
                if slot.len() > 1 {
                    let t = (GROUP_TABS as f64 * m.dpi_scale) as i32;
                    target = Rect::new(r.x, r.y + t, r.w, (r.h - t).max(40));
                }
                for (i, &h) in slot.iter().enumerate() {
                    self.tiles.insert(h, r);
                    let Some(w) = by_h.get(&h) else { continue };
                    let cur = rect_of(w.frame);
                    if !close_to(cur, target)
                        && self.placed.get(&h).is_none_or(|p| !close_to(*p, target) || !close_to(cur, target))
                    {
                        moves.push((h, cur, target));
                    }
                    self.placed.insert(h, target);
                    // Only a group needs it: its front window covers the
                    // others. Raising every tile would put them above the
                    // floating windows and shuffle who gets the focus next.
                    if i == 0 && slot.len() > 1 {
                        wm::raise(h);
                    }
                }
            }
        }
        self.emit(app);
        moves
    }

    fn emit(&self, app: &AppHandle) {
        let groups: Vec<_> = self
            .groups
            .iter()
            .filter_map(|g| {
                let r = self.tiles.get(g.first()?)?;
                let members: Vec<_> = g
                    .iter()
                    .map(|&h| {
                        let title = wm::describe(h).map(|w| w.title).unwrap_or_default();
                        json!({ "hwnd": h, "title": title })
                    })
                    .collect();
                Some(json!({ "rect": [r.x, r.y, r.w, r.h], "members": members }))
            })
            .collect();
        let _ = app.emit(
            "wm",
            json!({
                "on": self.on && self.wm.tiling,
                "layout": self.layout,
                "ratio": self.ratio,
                "groups": groups,
                "special": { "count": self.special.len(), "shown": self.special_shown },
                "focused": self.focused,
                "floating": self.floating.contains(&self.focused),
            }),
        );
    }

    fn animate(&self, moves: Vec<(isize, Rect, Rect)>) {
        let smooth = self.wm.animate && moves.len() <= 12;
        for (h, from, to) in moves {
            glide::to(h, from, to, smooth);
        }
    }

    fn focused_tileable(&self) -> Option<isize> {
        let f = active_window();
        self.order.contains(&f).then_some(f)
    }

    fn action(&mut self, app: &AppHandle, a: &str) -> bool {
        let mut parts = a.split_whitespace();
        let verb = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("");
        let fg = active_window();
        match verb {
            "focus" | "movewindow" => {
                let Some(h) = self.focused_tileable() else {
                    return false;
                };
                let hs: Vec<isize> = self.tiles.keys().copied().collect();
                let rects: Vec<Rect> = hs.iter().map(|h| self.tiles[h]).collect();
                let Some(from) = hs.iter().position(|x| *x == h) else {
                    return false;
                };
                let Some(to) = tiling::neighbor(&rects, from, arg) else {
                    return false;
                };
                let other = hs[to];
                if verb == "focus" {
                    let target = self
                        .group_of(other)
                        .map(|g| self.groups[g][0])
                        .unwrap_or(other);
                    winlist::activate(target, false);
                    return false;
                }
                let (i, j) = (
                    self.order.iter().position(|x| *x == h),
                    self.order.iter().position(|x| *x == other),
                );
                if let (Some(i), Some(j)) = (i, j) {
                    self.order.swap(i, j);
                }
                true
            }
            "togglefloating" => {
                let Some(w) = wm::describe(fg) else { return false };
                if self.floating.remove(&fg) {
                    self.forced_tile.insert(fg);
                } else {
                    self.forced_tile.remove(&fg);
                    self.floating.insert(fg);
                    self.order.retain(|x| *x != fg);
                    self.center(&w);
                }
                true
            }
            "center" => {
                let Some(w) = wm::describe(fg) else { return false };
                self.floating.insert(fg);
                self.order.retain(|x| *x != fg);
                self.center(&w);
                true
            }
            "fullscreen" => {
                let Some(w) = wm::describe(fg) else { return false };
                if let Some(old) = self.fullscreen.remove(&fg) {
                    wm::place(fg, old.0, old.1, old.2 - old.0, old.3 - old.1);
                } else {
                    let mons = wm::monitors();
                    let m = mons[wm::monitor_index(&mons, w.frame)];
                    self.fullscreen.insert(fg, w.frame);
                    let f = m.full;
                    wm::place(fg, f.0, f.1, f.2 - f.0, f.3 - f.1);
                    wm::raise(fg);
                }
                self.publish_fullscreen();
                true
            }
            "maximize" => {
                wm::toggle_maximize(fg);
                true
            }
            "resize" => {
                self.ratio = (self.ratio + if arg == "+" { 0.05 } else { -0.05 }).clamp(0.15, 0.85);
                true
            }
            "toggletiling" => {
                // Saved like any setting; the settings reload re-tiles or
                // lets windows go.
                let st = app.state::<AppState>();
                let mut s = st.settings.read().clone();
                s.mode.wm.tiling = !s.mode.wm.tiling;
                let a = app.clone();
                std::thread::spawn(move || {
                    let _ = crate::apply::apply(&a, s);
                });
                false
            }
            "layout" => {
                if !arg.is_empty() && tiling::LAYOUTS.contains(&arg) {
                    self.layout = arg.to_string();
                    save_layout(app, &self.layout);
                    return true;
                }
                self.layout = tiling::next_layout(&self.layout).to_string();
                save_layout(app, &self.layout);
                true
            }
            "togglegroup" => {
                if let Some(g) = self.group_of(fg) {
                    self.groups[g].retain(|x| *x != fg);
                    return true;
                }
                let Some(r) = self.tiles.get(&fg).copied() else {
                    return false;
                };
                // Join the nearest tile to the right/left/below/above.
                let hs: Vec<isize> = self.tiles.keys().copied().collect();
                let rects: Vec<Rect> = hs.iter().map(|h| self.tiles[h]).collect();
                let from = hs.iter().position(|x| *x == fg).unwrap_or(0);
                let _ = r;
                let other = ["right", "left", "down", "up"]
                    .iter()
                    .find_map(|d| tiling::neighbor(&rects, from, d))
                    .map(|i| hs[i]);
                let Some(other) = other else { return false };
                match self.group_of(other) {
                    Some(g) => self.groups[g].insert(0, fg),
                    None => self.groups.push(vec![fg, other]),
                }
                true
            }
            "ungroup" => {
                let Some(g) = self.group_of(fg) else { return false };
                self.groups[g].retain(|x| *x != fg);
                true
            }
            "pip" => {
                let Some(w) = wm::describe(fg) else { return false };
                if self.pip.remove(&fg) {
                    self.unpip(fg);
                    self.floating.remove(&fg);
                    return true;
                }
                self.pip.insert(fg);
                self.floating.insert(fg);
                self.order.retain(|x| *x != fg);
                let mons = wm::monitors();
                let m = mons[wm::monitor_index(&mons, w.frame)];
                let a = rect_of(m.work).inset((self.wm.gaps_out as f64 * m.dpi_scale) as i32);
                let pw = (a.w as f32 * 0.28) as i32;
                let ph = pw * 9 / 16;
                wm::place(fg, a.x + a.w - pw, a.y + a.h - ph, pw, ph);
                wm::set_topmost(fg, true);
                if !crate::sandbox() {
                    let _ = vdesk::pin_window(fg, true);
                }
                true
            }
            "dragwindow" | "dragresize" => {
                self.drag(verb == "dragresize");
                false
            }
            "movefromspecial" => {
                if !self.special.contains(&fg) {
                    return false;
                }
                self.special.retain(|x| *x != fg);
                if self.special.is_empty() {
                    self.special_shown = false;
                }
                journal_special(app, &self.special);
                true
            }
            "cyclegroup" => {
                let Some(g) = self.group_of(fg) else { return false };
                let grp = &mut self.groups[g];
                grp.rotate_left(1);
                let front = grp[0];
                wm::raise(front);
                winlist::activate(front, false);
                true
            }
            "movetospecial" => {
                if wm::describe(fg).is_none() || self.special.contains(&fg) {
                    return false;
                }
                self.special.push(fg);
                self.order.retain(|x| *x != fg);
                for g in &mut self.groups {
                    g.retain(|x| *x != fg);
                }
                if !self.special_shown {
                    wm::minimize(fg);
                }
                journal_special(app, &self.special);
                true
            }
            "togglespecial" => {
                self.special_shown = !self.special_shown;
                if self.special_shown {
                    let cur = vdesk::read().current;
                    let mons = wm::monitors();
                    let Some(m) = mons.first() else { return true };
                    let area = rect_of(m.work);
                    for &h in &self.special {
                        if !crate::sandbox() {
                            let _ = vdesk::move_window(h, cur);
                        }
                        wm::show(h);
                    }
                    // Restoring from minimized finishes asynchronously and
                    // would put the window back where it was: place after.
                    let list = self.special.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(140));
                        for (i, &h) in list.iter().enumerate() {
                            let mut r = tiling::centered(area, 0.72, 0.76);
                            r.x += 28 * i as i32;
                            r.y += 28 * i as i32;
                            wm::place(h, r.x, r.y, r.w, r.h);
                            wm::raise(h);
                        }
                        if let Some(&h) = list.last() {
                            winlist::activate(h, false);
                        }
                    });
                } else {
                    for &h in &self.special {
                        wm::minimize(h);
                    }
                }
                true
            }
            "pin" => {
                if !crate::sandbox() {
                    let on = !vdesk::is_pinned(fg);
                    let _ = vdesk::pin_window(fg, on);
                }
                false
            }
            "close" => {
                if wm::describe(fg).is_some() {
                    winlist::close(fg);
                }
                false
            }
            _ => false,
        }
    }

    fn center(&self, w: &wm::Win) {
        let mons = wm::monitors();
        let m = mons[wm::monitor_index(&mons, w.frame)];
        let r = tiling::centered(rect_of(m.work), 0.55, 0.7);
        wm::place(w.hwnd, r.x, r.y, r.w, r.h);
        wm::raise(w.hwnd);
    }

    fn unpip(&self, h: isize) {
        wm::set_topmost(h, false);
        if !crate::sandbox() {
            let _ = vdesk::pin_window(h, false);
        }
    }

    /// Win+drag: moves or resizes the window under the pointer until the
    /// button is released. A tiled window that is dropped on another swaps
    /// with it; resizing a tiled window moves the split.
    fn drag(&mut self, resize: bool) {
        if crate::sandbox() {
            return;
        }
        let (x0, y0) = glass::cursor();
        let Some(w) = wm::window_at(x0, y0) else { return };
        if w.maximized || w.fullscreen || self.fullscreen.contains_key(&w.hwnd) {
            return;
        }
        let h = w.hwnd;
        let start = rect_of(w.frame);
        let tiled = self.order.contains(&h) && self.tiles.contains_key(&h);
        winlist::activate(h, false);
        if resize && tiled {
            let mons = wm::monitors();
            let m = mons[wm::monitor_index(&mons, w.frame)];
            let width = (m.work.2 - m.work.0).max(1) as f32;
            let from = self.ratio;
            std::thread::spawn(move || {
                let mut last = 0;
                while keyhook::dragging() {
                    let dx = glass::cursor().0 - x0;
                    if dx != last {
                        last = dx;
                        send(Msg::Ratio((from + dx as f32 / width).clamp(0.15, 0.85)));
                    }
                    wm::wait_frame();
                }
            });
            return;
        }
        if tiled {
            self.dragging = Some(h);
        }
        let inset = wm::insets(h);
        std::thread::spawn(move || {
            let mut last = (0, 0);
            while keyhook::dragging() && wm::is_window(h) {
                let (x, y) = glass::cursor();
                let d = (x - x0, y - y0);
                if d != last {
                    last = d;
                    if resize {
                        let (nw, nh) = ((start.w + d.0).max(220), (start.h + d.1).max(140));
                        wm::place_and_wait(h, start.x, start.y, nw, nh, inset);
                    } else {
                        let (x, y) = (start.x + d.0, start.y + d.1);
                        wm::place_and_wait(h, x, y, start.w, start.h, inset);
                    }
                }
                wm::wait_frame();
            }
            if tiled {
                // The same end as dragging the title bar.
                send(Msg::Event(wm::Event::MoveEnd, h));
            }
        });
    }

    /// The user dropped a tiled window: over another tile it swaps places,
    /// elsewhere it snaps back.
    fn dropped(&mut self, h: isize) {
        let Some(w) = wm::describe(h) else { return };
        let (cx, cy) = ((w.frame.0 + w.frame.2) / 2, (w.frame.1 + w.frame.3) / 2);
        let target = self.tiles.iter().find(|(&o, r)| {
            o != h && cx >= r.x && cx < r.x + r.w && cy >= r.y && cy < r.y + r.h
        });
        if let Some((&o, _)) = target {
            let (i, j) = (
                self.order.iter().position(|x| *x == h),
                self.order.iter().position(|x| *x == o),
            );
            if let (Some(i), Some(j)) = (i, j) {
                self.order.swap(i, j);
            }
        }
        self.placed.remove(&h);
    }

    fn stop(&mut self) {
        self.unframe_all();
        self.show_special();
        self.special.clear();
        self.special_shown = false;
        for h in std::mem::take(&mut self.pip) {
            self.unpip(h);
        }
        // Stops a layout animation half way through as well.
        glide::stop();
        for (h, r) in std::mem::take(&mut self.fullscreen) {
            wm::place(h, r.0, r.1, r.2 - r.0, r.3 - r.1);
        }
        self.publish_fullscreen();
        self.dragging = None;
        self.floating.clear();
        self.forced_tile.clear();
        self.placed.clear();
        self.groups.clear();
        self.order.clear();
        self.tiles.clear();
    }
}

fn save_layout(app: &AppHandle, layout: &str) {
    let st = app.state::<AppState>();
    let mut s = st.settings.read().clone();
    s.mode.wm.layout = layout.to_string();
    let a = app.clone();
    std::thread::spawn(move || {
        let _ = crate::apply::apply(&a, s);
    });
}

fn journal_special(app: &AppHandle, list: &[isize]) {
    let st = app.state::<AppState>();
    st.journal.lock().hidden_windows = list.to_vec();
    st.save_journal();
}

fn load_settings(t: &mut Tiler, app: &AppHandle) {
    let s = app.state::<AppState>().live();
    let on = !s.shell.environment.is_empty();
    let changed_layout = t.wm.layout != s.mode.wm.layout || t.wm.ratio != s.mode.wm.ratio;
    t.wm = s.mode.wm.clone();
    if changed_layout || t.layout.is_empty() {
        t.layout = s.mode.wm.layout.clone();
        t.ratio = s.mode.wm.ratio;
    }
    t.accent = colorref(&s.mode.wm.border_color)
        .or_else(|| colorref(&s.appearance.accent))
        .unwrap_or(0x00FF_C89B);
    if t.on && !on {
        // The special workspace's windows return, and the crash journal
        // must not list them any more.
        t.stop();
        journal_special(app, &[]);
        t.on = false;
        t.emit(app);
    }
    if !s.mode.wm.tiling {
        t.order.clear();
        t.groups.clear();
    }
    t.on = on;
}

/// Starts the manager thread and the window-event feed (once).
pub fn start(app: &AppHandle) {
    if TX.get().is_some() {
        return;
    }
    let (tx, rx) = mpsc::channel::<Msg>();
    let _ = TX.set(Mutex::new(tx));
    wm::watch_events(|e, h| send(Msg::Event(e, h)));
    let app = app.clone();
    std::thread::Builder::new()
        .name("tiler".into())
        .spawn(move || {
            let mut t = Tiler {
                ratio: 0.5,
                ..Default::default()
            };
            load_settings(&mut t, &app);
            let mut due: Option<Instant> = Some(Instant::now());
            loop {
                let wait = due
                    .map(|d| d.saturating_duration_since(Instant::now()))
                    .unwrap_or(Duration::from_secs(5));
                match rx.recv_timeout(wait) {
                    Ok(Msg::Event(e, h)) => {
                        use wm::Event::*;
                        match e {
                            MoveStart => {
                                if t.order.contains(&h) {
                                    t.dragging = Some(h);
                                }
                            }
                            MoveEnd => {
                                if t.dragging.take() == Some(h) {
                                    t.dropped(h);
                                }
                                due.get_or_insert(Instant::now() + Duration::from_millis(30));
                            }
                            Foreground => {
                                t.focused = h;
                                if t.on && t.wm.borders {
                                    let fr: Vec<_> = t.framed.iter().copied().collect();
                                    for x in fr {
                                        wm::set_border(x, if x == h { t.accent } else { 0xFFFF_FFFE });
                                    }
                                    if !t.framed.contains(&h) {
                                        due.get_or_insert(Instant::now() + Duration::from_millis(40));
                                    }
                                }
                                t.emit(&app);
                            }
                            _ => {
                                if t.on {
                                    due.get_or_insert(Instant::now() + Duration::from_millis(60));
                                }
                            }
                        }
                    }
                    Ok(Msg::Action(a)) => {
                        if t.on && t.action(&app, &a) {
                            due = Some(Instant::now());
                        }
                    }
                    Ok(Msg::Settings) => {
                        load_settings(&mut t, &app);
                        due = Some(Instant::now());
                    }
                    Ok(Msg::DesktopChanged) => {
                        t.placed.clear();
                        due = Some(Instant::now() + Duration::from_millis(80));
                    }
                    Ok(Msg::Forget(h)) => {
                        t.order.retain(|x| *x != h);
                        t.placed.remove(&h);
                        due = Some(Instant::now() + Duration::from_millis(60));
                    }
                    Ok(Msg::Ratio(r)) => {
                        if t.on {
                            t.ratio = r;
                            // Follows the pointer directly, without easing.
                            for (h, from, to) in t.retile(&app) {
                                glide::to(h, from, to, false);
                            }
                        }
                    }
                    Ok(Msg::Stop(done)) => {
                        t.stop();
                        journal_special(&app, &[]);
                        let _ = done.send(());
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                if due.is_some_and(|d| Instant::now() >= d) {
                    due = None;
                    if t.on {
                        let moves = t.retile(&app);
                        t.animate(moves);
                    } else if !t.framed.is_empty() {
                        t.unframe_all();
                    }
                }
            }
        })
        .ok();
}

/// Settings changed: reload (tiling on/off, layout, gaps, rules…).
pub fn settings_changed() {
    send(Msg::Settings);
}

pub fn desktop_changed(_app: &AppHandle) {
    send(Msg::DesktopChanged);
}

pub fn forget_placement(h: isize) {
    send(Msg::Forget(h));
}

/// Runs a window-manager action ("focus left", "togglefloating"…).
pub fn action(a: &str) {
    send(Msg::Action(a.to_string()));
}

/// Stops managing windows and undoes frame changes and hidden windows.
pub fn stop() {
    // Wait until frames and hidden windows are back before the process ends.
    let (tx, rx) = mpsc::channel();
    send(Msg::Stop(tx));
    let _ = rx.recv_timeout(Duration::from_millis(1500));
    wm::stop_events();
}

#[tauri::command]
pub fn wm_action(action: String) {
    crate::tiler::action(&action);
}
