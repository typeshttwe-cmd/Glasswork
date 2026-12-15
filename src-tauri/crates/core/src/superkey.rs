//! The decision logic of the keyboard and mouse hooks, without any Windows
//! calls so every rule can be tested.
//!
//! The Super (Windows) key behaves as in Caelestia/Hyprland: pressing and
//! releasing it on its own runs the action bound to "Win" (the launcher);
//! pressing any other key or mouse button in between interrupts that.
//!
//! Win itself is never swallowed. Its state in Windows therefore always
//! matches the real key, so it cannot get stuck and combinations Glasswork
//! does not use (Win+E, Win+L, Win+R…) keep working. Start is kept closed by
//! tapping an unassigned key just before Win is released (`Out::mask`):
//! Windows then sees a combination instead of a lone Win press.

use crate::keys::{self, SUPER_TAP, WHEEL_DOWN, WHEEL_UP, WIN};
use std::collections::HashMap;

pub type Table = HashMap<(u8, u16), String>;

/// A gap this long between two "key down" events is a new press, not
/// auto-repeat (Windows' slowest repeat delay is one second). Needed when
/// the release went to the lock screen or an elevated app.
const REPEAT_GAP_MS: u32 = 1100;
/// One wheel action per this many ms (touchpads send dozens of steps).
const WHEEL_GAP_MS: u32 = 160;

const LWIN: u16 = 0x5B;
const RWIN: u16 = 0x5C;

/// What the hook does with an event.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Out {
    /// Keep the event from Windows and the app in front.
    pub swallow: bool,
    /// Tap the unassigned key now (before this Win release goes on).
    pub mask: bool,
    pub action: Option<String>,
}

#[derive(Default)]
pub struct Engine {
    table: Table,
    /// Win went down alone and nothing else has happened since.
    pending: bool,
    /// Windows must not see this Win press as a lone tap.
    guard: bool,
    win_down: bool,
    /// Swallowed keys still held, with the time of their last event.
    held: HashMap<u16, u32>,
    last_wheel: Option<u32>,
}

fn is_modifier(vk: u16) -> bool {
    matches!(vk, LWIN | RWIN | 0x10..=0x12 | 0xA0..=0xA5)
}

/// Unassigned codes that tools (Glasswork, AutoHotkey, PowerToys) tap to
/// keep Start closed. They are not real key presses.
fn is_mask_key(vk: u16) -> bool {
    matches!(vk, 0x07 | 0xE8 | 0xFF)
}

impl Engine {
    /// Replaces the shortcuts. Keys held right now keep their release
    /// swallowed.
    pub fn set_table(&mut self, t: Table) {
        self.table = t;
        self.pending = false;
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// True when a lone Super tap belongs to Glasswork.
    pub fn owns_super(&self) -> bool {
        self.table.contains_key(&(WIN, SUPER_TAP))
    }

    pub fn win_down(&self) -> bool {
        self.win_down
    }

    /// Windows says Win is up although its release never arrived (it went
    /// to the lock screen or an elevated window).
    pub fn lost_win(&mut self) {
        self.win_down = false;
        self.pending = false;
        self.guard = false;
    }

    /// A keyboard event. `mods` are the modifiers Windows reports as held
    /// *before* this event; `paused` is true in fullscreen games.
    pub fn key(&mut self, vk: u16, down: bool, mods: u8, time: u32, paused: bool) -> Out {
        if is_mask_key(vk) {
            return Out::default();
        }
        if vk == LWIN || vk == RWIN {
            return self.win(down, mods, paused);
        }
        if is_modifier(vk) {
            self.pending = false;
            return Out::default();
        }
        if down {
            self.pending = false;
            self.press(vk, mods, time, paused)
        } else {
            self.release(vk)
        }
    }

    fn win(&mut self, down: bool, mods: u8, paused: bool) -> Out {
        if down {
            // Windows saying "not held yet" marks a new press. Anything else
            // is auto-repeat, or the second Win key.
            if mods & WIN == 0 {
                self.win_down = true;
                self.guard = !paused && self.owns_super();
                self.pending = self.guard && mods == 0;
            }
            return Out::default();
        }
        self.win_down = false;
        let tapped = std::mem::take(&mut self.pending) && !paused;
        let mask = std::mem::take(&mut self.guard);
        Out {
            swallow: false,
            mask,
            action: tapped
                .then(|| self.table.get(&(WIN, SUPER_TAP)).cloned())
                .flatten()
                .filter(|a| a != "none"),
        }
    }

    fn release(&mut self, vk: u16) -> Out {
        Out {
            swallow: self.held.remove(&vk).is_some(),
            ..Out::default()
        }
    }

    fn lookup(&self, vk: u16, mods: u8, paused: bool) -> Option<String> {
        self.table
            .get(&(mods, vk))
            .filter(|a| !paused || keys::works_in_games(mods, a))
            .cloned()
    }

    fn press(&mut self, vk: u16, mods: u8, time: u32, paused: bool) -> Out {
        let repeat = self
            .held
            .get(&vk)
            .is_some_and(|t| time.wrapping_sub(*t) < REPEAT_GAP_MS);
        let Some(action) = self.lookup(vk, mods, paused) else {
            // A key Glasswork took stays taken until it is released, even
            // if a modifier was let go first: no stray characters.
            if repeat {
                self.held.insert(vk, time);
            } else {
                self.held.remove(&vk);
            }
            return Out {
                swallow: repeat,
                ..Out::default()
            };
        };
        self.held.insert(vk, time);
        if mods & WIN != 0 {
            self.guard = true;
        }
        let run = action != "none" && (!repeat || keys::repeats(&action));
        Out {
            swallow: true,
            mask: false,
            action: run.then_some(action),
        }
    }

    /// A mouse button (its virtual key: 1 left, 2 right, 4 middle).
    pub fn button(&mut self, vk: u16, down: bool, mods: u8, time: u32, paused: bool) -> Out {
        if !down {
            return self.release(vk);
        }
        self.pending = false;
        // A button does not auto-repeat: forget a lost release.
        self.held.remove(&vk);
        self.press(vk, mods, time, paused)
    }

    pub fn wheel(&mut self, up: bool, mods: u8, time: u32, paused: bool) -> Out {
        self.pending = false;
        let vk = if up { WHEEL_UP } else { WHEEL_DOWN };
        let Some(action) = self.lookup(vk, mods, paused) else {
            return Out::default();
        };
        if mods & WIN != 0 {
            self.guard = true;
        }
        let early = self
            .last_wheel
            .is_some_and(|t| time.wrapping_sub(t) < WHEEL_GAP_MS);
        if !early {
            self.last_wheel = Some(time);
        }
        Out {
            swallow: true,
            mask: false,
            action: (!early && action != "none").then_some(action),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{defaults, table, Bind, ALT, CTRL, SHIFT};

    fn engine(env: &str) -> Engine {
        let mut e = Engine::default();
        e.set_table(table(&defaults(env)));
        e
    }
    const Q: u16 = b'Q' as u16;
    const E: u16 = b'E' as u16;

    #[test]
    fn a_lone_tap_opens_the_launcher_once_and_never_start() {
        for env in ["caelestia", "serpantinum"] {
            for vk in [LWIN, RWIN] {
                let mut e = engine(env);
                assert_eq!(e.key(vk, true, 0, 0, false), Out::default(), "Win goes through");
                let up = e.key(vk, false, WIN, 80, false);
                assert_eq!(up.action.as_deref(), Some("launcher"));
                assert!(up.mask, "Start stays closed");
                assert!(!up.swallow, "Win can never get stuck");
            }
        }
    }

    #[test]
    fn holding_win_is_still_one_tap() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        for t in 1..40 {
            assert_eq!(e.key(LWIN, true, WIN, 500 + t * 30, false), Out::default());
        }
        let up = e.key(LWIN, false, WIN, 1800, false);
        assert_eq!(up.action.as_deref(), Some("launcher"));
        assert_eq!(e.key(LWIN, false, 0, 1801, false), Out::default(), "only once");
    }

    #[test]
    fn rapid_taps_each_count() {
        let mut e = engine("caelestia");
        for i in 0..20u32 {
            e.key(LWIN, true, 0, i * 60, false);
            assert!(e.key(LWIN, false, WIN, i * 60 + 30, false).action.is_some());
        }
    }

    #[test]
    fn any_other_key_or_click_interrupts_the_tap() {
        // Win+E belongs to Windows: it passes, and opens no launcher.
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        assert_eq!(e.key(E, true, WIN, 10, false), Out::default());
        assert_eq!(e.key(E, false, WIN, 20, false), Out::default());
        assert_eq!(e.key(LWIN, false, WIN, 30, false).action, None);
        // Win+Shift, released without anything else.
        e.key(LWIN, true, 0, 100, false);
        e.key(0xA0, true, WIN, 110, false);
        e.key(0xA0, false, WIN | SHIFT, 120, false);
        let up = e.key(LWIN, false, WIN, 130, false);
        assert_eq!(up.action, None);
        assert!(up.mask);
        // A middle click, which has no binding, passes but interrupts.
        e.key(LWIN, true, 0, 200, false);
        assert!(!e.button(4, true, WIN, 210, false).swallow);
        assert_eq!(e.key(LWIN, false, WIN, 220, false).action, None);
    }

    #[test]
    fn a_combination_is_swallowed_with_its_release() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        let d = e.key(Q, true, WIN, 10, false);
        assert!(d.swallow);
        assert_eq!(d.action.as_deref(), Some("close"));
        // Win let go first: Q's repeats and release still stay hidden.
        let up = e.key(LWIN, false, WIN, 20, false);
        assert!(up.mask && up.action.is_none());
        let quiet = Out {
            swallow: true,
            ..Out::default()
        };
        assert_eq!(e.key(Q, true, 0, 60, false), quiet);
        assert!(e.key(Q, false, 0, 80, false).swallow);
        assert_eq!(e.key(Q, true, 0, 90, false), Out::default(), "typing q works again");
    }

    #[test]
    fn holding_a_combination_runs_it_once_unless_it_repeats() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        assert!(e.key(Q, true, WIN, 10, false).action.is_some());
        for t in 0..10 {
            let o = e.key(Q, true, WIN, 500 + t * 30, false);
            assert!(o.swallow && o.action.is_none(), "holding Win+Q closes one window");
        }
        e.key(Q, false, WIN, 900, false);
        let minus = 0xBD;
        assert!(e.key(minus, true, WIN, 1000, false).action.is_some());
        assert!(e.key(minus, true, WIN, 1500, false).action.is_some(), "resize repeats");
    }

    #[test]
    fn lost_releases_do_not_block_the_next_press() {
        // Win+L: the lock screen gets both releases.
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        e.key(b'L' as u16, true, WIN, 10, false);
        // After unlocking, Windows reports Win as up: a fresh, clean tap.
        e.key(LWIN, true, 0, 90_000, false);
        assert!(e.key(LWIN, false, WIN, 90_080, false).action.is_some());
        // Win+Q whose release went to an elevated window.
        e.key(LWIN, true, 0, 100_000, false);
        e.key(Q, true, WIN, 100_010, false);
        e.key(LWIN, true, 0, 105_000, false);
        assert!(e.key(Q, true, WIN, 105_010, false).action.is_some());
    }

    #[test]
    fn games_keep_every_key() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, true);
        assert_eq!(e.key(Q, true, WIN, 10, true), Out::default());
        assert_eq!(e.key(Q, false, WIN, 20, true), Out::default());
        assert_eq!(e.key(LWIN, false, WIN, 30, true), Out::default(), "no injected key either");
    }

    #[test]
    fn workspaces_can_be_changed_from_a_game() {
        for env in ["classic", "caelestia", "serpantinum"] {
            let mut e = engine(env);
            e.key(LWIN, true, 0, 0, true);
            let out = e.key(0x32, true, WIN, 10, true);
            assert_eq!(out.action.as_deref(), Some("workspace 2"), "{env}");
            assert!(out.swallow, "the game does not get the 2");
            assert!(e.key(0x32, false, WIN, 20, true).swallow);
            assert!(e.key(LWIN, false, WIN, 30, true).mask, "Start stays closed");
            // Moving windows stays off, and so do the same keys without Win.
            assert_eq!(e.key(0x32, true, WIN | SHIFT, 40, true), Out::default());
            e.key(0x32, false, WIN | SHIFT, 50, true);
            assert_eq!(e.key(0x32, true, 0, 60, true), Out::default());
        }
        let mut e = engine("serpantinum");
        e.key(LWIN, true, 0, 0, true);
        assert_eq!(
            e.wheel(false, WIN, 10, true).action.as_deref(),
            Some("workspace next")
        );
        assert_eq!(e.wheel(false, 0, 400, true), Out::default());
        assert_eq!(e.button(1, true, WIN, 500, true), Out::default());
    }

    #[test]
    fn plain_typing_is_never_touched() {
        let mut e = engine("caelestia");
        for vk in 0x08..0xFEu16 {
            if is_modifier(vk) {
                continue;
            }
            for m in [0, SHIFT] {
                assert_eq!(e.key(vk, true, m, 1, false), Out::default(), "{vk:#x}");
                assert_eq!(e.key(vk, false, m, 2, false), Out::default(), "{vk:#x}");
            }
        }
        // Common app shortcuts.
        for vk in *b"CVXZASFTWNP" {
            assert_eq!(e.key(vk as u16, true, CTRL, 3, false), Out::default());
        }
        assert_eq!(e.key(0x73, true, ALT, 4, false), Out::default(), "Alt+F4");
        assert_eq!(e.key(0x09, true, ALT, 5, false), Out::default(), "Alt+Tab");
    }

    #[test]
    fn classic_leaves_the_win_key_to_windows() {
        let mut e = engine("");
        e.key(LWIN, true, 0, 0, false);
        assert_eq!(e.key(LWIN, false, WIN, 50, false), Out::default(), "Start opens");
        e.key(LWIN, true, 0, 100, false);
        assert!(e.key(0x31, true, WIN, 110, false).swallow, "Win+1 is a workspace");
        e.key(0x31, false, WIN, 120, false);
        assert!(e.key(LWIN, false, WIN, 130, false).mask, "no Start after it");
    }

    #[test]
    fn blocked_combinations_do_nothing() {
        let mut e = Engine::default();
        e.set_table(table(&[Bind {
            keys: "Win+B".into(),
            action: "none".into(),
        }]));
        e.key(LWIN, true, 0, 0, false);
        let o = e.key(b'B' as u16, true, WIN, 5, false);
        assert!(o.swallow && o.action.is_none());
    }

    #[test]
    fn mouse_drag_and_wheel() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        let d = e.button(1, true, WIN, 10, false);
        assert_eq!(d.action.as_deref(), Some("dragwindow"));
        assert_eq!(e.key(LWIN, false, WIN, 20, false).action, None);
        assert!(e.button(1, false, 0, 30, false).swallow, "no app sees half a click");
        assert_eq!(e.button(1, true, 0, 40, false), Out::default(), "normal clicks pass");
        let w = e.wheel(false, WIN, 1000, false);
        assert_eq!(w.action.as_deref(), Some("workspace next"));
        let fast = e.wheel(false, WIN, 1010, false);
        assert!(fast.swallow && fast.action.is_none());
        let w = e.wheel(true, WIN, 1400, false);
        assert_eq!(w.action.as_deref(), Some("workspace prev"));
        assert_eq!(e.wheel(true, 0, 1900, false), Out::default(), "scrolling passes");
    }

    #[test]
    fn mask_keys_of_other_tools_do_not_interrupt() {
        let mut e = engine("caelestia");
        e.key(LWIN, true, 0, 0, false);
        e.key(0xE8, true, WIN, 5, false);
        e.key(0xE8, false, WIN, 6, false);
        assert!(e.key(LWIN, false, WIN, 50, false).action.is_some());
    }
}
