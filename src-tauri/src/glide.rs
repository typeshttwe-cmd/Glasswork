//! Moves windows smoothly to where the tiling layout wants them.
//!
//! Each moving window has one short-lived thread that moves it step by step
//! and waits for the app to handle a step before it sends the next. A slow
//! app therefore shows fewer steps. Posting a step per screen refresh to
//! every app instead fills the queue of a slow one, which then replays old
//! moves for seconds, even after Glasswork has quit.
//!
//! A new goal replaces the one a window is moving to, so the newest layout
//! always wins and at most one outdated step can still arrive.

use glasswork_core::tiling::{self, Rect};
use glasswork_win::wm;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const LENGTH: Duration = Duration::from_millis(180);

#[derive(Clone, Copy)]
struct Goal {
    /// The thread that moves the window. After `stop`, an older thread
    /// finds its number gone and ends.
    worker: u64,
    from: Rect,
    to: Rect,
    start: Instant,
    length: Duration,
    /// Measured while the window stood still.
    border: (i32, i32, i32, i32),
}

static GOALS: LazyLock<Mutex<HashMap<isize, Goal>>> = LazyLock::new(Default::default);
static WORKER: AtomicU64 = AtomicU64::new(1);

fn goals() -> MutexGuard<'static, HashMap<isize, Goal>> {
    GOALS.lock().unwrap_or_else(|e| e.into_inner())
}

fn frame(h: isize) -> Option<Rect> {
    wm::frame(h).map(|f| Rect::new(f.0, f.1, f.2 - f.0, f.3 - f.1))
}

/// Sends a window to `to`: eased, or directly when `smooth` is false.
pub fn to(h: isize, from: Rect, to: Rect, smooth: bool) {
    let length = if smooth { LENGTH } else { Duration::ZERO };
    let mut all = goals();
    if let Some(g) = all.get_mut(&h) {
        // Already on the way there: do not start the easing again.
        if g.to != to {
            *g = Goal { from, to, start: Instant::now(), length, ..*g };
        }
        return;
    }
    let worker = WORKER.fetch_add(1, Ordering::Relaxed);
    let border = wm::insets(h);
    all.insert(h, Goal { worker, from, to, start: Instant::now(), length, border });
    drop(all);
    std::thread::spawn(move || run(h, worker));
}

fn run(h: isize, worker: u64) {
    let goal = || goals().get(&h).copied().filter(|g| g.worker == worker);
    // Set once the window has reached this rectangle.
    let mut arrived: Option<Rect> = None;
    while let Some(g) = goal() {
        if !wm::is_window(h) {
            break;
        }
        if arrived == Some(g.to) {
            // Standing still now: a border that was measured wrong (the
            // window was maximized then) gets corrected.
            std::thread::sleep(Duration::from_millis(60));
            let mut all = goals();
            match all.get(&h) {
                Some(now) if now.worker == worker && now.to == g.to => {}
                _ => continue,
            }
            all.remove(&h);
            drop(all);
            if frame(h).is_some_and(|f| f != g.to) {
                wm::place(h, g.to.x, g.to.y, g.to.w, g.to.h);
            }
            return;
        }
        let t = if g.length.is_zero() {
            1.0
        } else {
            (g.start.elapsed().as_secs_f32() / g.length.as_secs_f32()).min(1.0)
        };
        let r = tiling::lerp(g.from, g.to, t);
        wm::place_and_wait(h, r.x, r.y, r.w, r.h, g.border);
        if t >= 1.0 {
            arrived = Some(g.to);
        } else {
            wm::wait_frame();
        }
    }
    let mut all = goals();
    if all.get(&h).is_some_and(|g| g.worker == worker) {
        all.remove(&h);
    }
}

/// Leaves every window where it is now.
pub fn stop() {
    goals().clear();
}
