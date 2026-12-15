//! The global keyboard and mouse hooks behind the desktop shells' shortcuts.
//!
//! Explorer owns the Win key and most Win+… combinations, and
//! `RegisterHotKey` cannot take those over. Low-level hooks see each event
//! first. What to do with an event is decided in `glasswork_core::superkey`
//! (pure and tested); this module only connects it to Windows. Rules:
//!
//! - The hook procedure does a table lookup and nothing else. Actions are
//!   queued and leave from the hook thread's message loop, after the key
//!   event itself has finished; another thread runs them. Input never waits
//!   for Glasswork.
//! - The keyboard hook exists only while there are shortcuts to handle. In
//!   Windows mode there is no hook at all.
//! - The mouse hook exists only while Win is held (or a Win+drag is under
//!   way), so it adds nothing to normal mouse input.
//! - Win is never swallowed, so it cannot get stuck. Start is kept closed
//!   by tapping the unassigned key 0xE8 before Win is released.
//! - Keys Glasswork sends itself carry `OURS` and are ignored here. Keys
//!   sent by other programs (remappers, on-screen keyboard, remote desktop)
//!   count as real ones.
//! - Windows hides input to elevated windows from this hook, and takes a
//!   hook away without notice if it ever answers too slowly. `check`
//!   notices a hook that stopped seeing the keyboard and installs it again.
//!
//! No key is ever recorded: the diagnostics hold counters and the names of
//! shortcuts that matched.

use glasswork_core::keys::{ALT, CTRL, SHIFT, WIN};
use glasswork_core::superkey::{Engine, Out, Table};
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Marks input Glasswork sends itself (`dwExtraInfo`).
pub const OURS: usize = 0x4757_4B31;

const WM_RUN: u32 = WM_APP + 1;
const WM_SYNC: u32 = WM_APP + 2;
const WM_REHOOK: u32 = WM_APP + 3;

type Sink = Box<dyn Fn(String) + Send + Sync>;

static ENGINE: LazyLock<Mutex<Engine>> = LazyLock::new(Default::default);
static QUEUE: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static SINK: OnceLock<Sink> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
static THREAD: AtomicU32 = AtomicU32::new(0);
static KEY_HOOK: AtomicIsize = AtomicIsize::new(0);
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
/// The mouse button of the Win+drag under way (0 = none).
static DRAG: AtomicU32 = AtomicU32::new(0);

/// When the hook last saw a Win key event or a key pressed with Win held.
static WIN_SEEN: Mutex<Option<Instant>> = Mutex::new(None);

static EVENTS: AtomicU64 = AtomicU64::new(0);
static HANDLED: AtomicU64 = AtomicU64::new(0);
static TAPS: AtomicU64 = AtomicU64::new(0);
static SLOWEST_US: AtomicU64 = AtomicU64::new(0);
static TOTAL_US: AtomicU64 = AtomicU64::new(0);
static REINSTALLS: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static RECENT: Mutex<VecDeque<Recent>> = Mutex::new(VecDeque::new());

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recent {
    /// Unix time in ms.
    pub at: u64,
    pub action: String,
}

/// The hook's health, for the diagnostics page.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub installed: bool,
    pub enabled: bool,
    pub paused: bool,
    pub owns_super: bool,
    pub events: u64,
    pub handled: u64,
    pub super_taps: u64,
    pub average_us: f64,
    pub slowest_us: u64,
    pub reinstalls: u64,
    pub install_failures: u64,
    pub recent: Vec<Recent>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0 }
}

fn mods() -> u8 {
    let mut m = 0;
    if down(VK_LWIN) || down(VK_RWIN) {
        m |= WIN;
    }
    if down(VK_CONTROL) {
        m |= CTRL;
    }
    if down(VK_MENU) {
        m |= ALT;
    }
    if down(VK_SHIFT) {
        m |= SHIFT;
    }
    // AltGr reports itself as Left Ctrl + Right Alt. It types characters
    // (é, €, @), so it must never match a Ctrl+Alt shortcut.
    if m & WIN == 0 && m & (CTRL | ALT) == CTRL | ALT && down(VK_RMENU) && !down(VK_RCONTROL) {
        m &= !(CTRL | ALT);
    }
    m
}

fn key_input(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                dwExtraInfo: OURS,
                ..Default::default()
            },
        },
    }
}

/// Sends key events marked as Glasswork's own: (virtual key, released).
pub fn send(keys: &[(u16, bool)]) {
    let v: Vec<INPUT> = keys.iter().map(|&(k, up)| key_input(k, up)).collect();
    unsafe {
        SendInput(&v, size_of::<INPUT>() as i32);
    }
}

fn post(msg: u32) {
    let t = THREAD.load(Relaxed);
    if t != 0 {
        unsafe {
            let _ = PostThreadMessageW(t, msg, WPARAM(0), LPARAM(0));
        }
    }
}

fn apply(out: Out, t0: Instant) -> bool {
    if out.mask {
        // Inserted before the Win release this hook is still holding. The
        // engine is not locked here: the call comes back into this hook.
        send(&[(0xE8, false), (0xE8, true)]);
    }
    if out.swallow || out.action.is_some() {
        HANDLED.fetch_add(1, Relaxed);
    }
    if let Some(a) = out.action {
        lock(&QUEUE).push_back(a);
        post(WM_RUN);
    }
    let us = t0.elapsed().as_micros() as u64;
    TOTAL_US.fetch_add(us, Relaxed);
    SLOWEST_US.fetch_max(us, Relaxed);
    out.swallow
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && ENABLED.load(Relaxed) {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        if k.dwExtraInfo != OURS {
            let t0 = Instant::now();
            EVENTS.fetch_add(1, Relaxed);
            let vk = k.vkCode as u16;
            let is_down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let paused = PAUSED.load(Relaxed);
            let m = mods();
            let (out, win_changed) = {
                let mut e = lock(&ENGINE);
                let before = e.win_down();
                let out = e.key(vk, is_down, m, k.time, paused);
                (out, e.win_down() != before)
            };
            if m & WIN != 0 || win_changed {
                *lock(&WIN_SEEN) = Some(t0);
            }
            if win_changed {
                post(WM_SYNC);
                if out.action.is_some() {
                    TAPS.fetch_add(1, Relaxed);
                }
            }
            if apply(out, t0) {
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let msg = w.0 as u32;
    if code >= 0 && msg != WM_MOUSEMOVE && ENABLED.load(Relaxed) {
        let d = &*(l.0 as *const MSLLHOOKSTRUCT);
        let button = match msg {
            WM_LBUTTONDOWN => Some((1, true)),
            WM_LBUTTONUP => Some((1, false)),
            WM_RBUTTONDOWN => Some((2, true)),
            WM_RBUTTONUP => Some((2, false)),
            WM_MBUTTONDOWN => Some((4, true)),
            WM_MBUTTONUP => Some((4, false)),
            _ => None,
        };
        if d.dwExtraInfo != OURS && (button.is_some() || msg == WM_MOUSEWHEEL) {
            let t0 = Instant::now();
            let paused = PAUSED.load(Relaxed);
            let m = mods();
            let out = {
                let mut e = lock(&ENGINE);
                match button {
                    Some((vk, dn)) => e.button(vk, dn, m, d.time, paused),
                    None => e.wheel((d.mouseData >> 16) as i16 > 0, m, d.time, paused),
                }
            };
            if let Some((vk, dn)) = button {
                let drags = out.action.as_deref().is_some_and(|a| a.starts_with("drag"));
                if dn && drags {
                    DRAG.store(vk as u32, Relaxed);
                } else if DRAG.load(Relaxed) == vk as u32 {
                    // Released, or pressed anew after a lost release.
                    DRAG.store(0, Relaxed);
                    post(WM_SYNC);
                }
            }
            if apply(out, t0) {
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe fn unhook(slot: &AtomicIsize) {
    let h = slot.swap(0, Relaxed);
    if h != 0 {
        let _ = UnhookWindowsHookEx(HHOOK(h as *mut _));
    }
}

unsafe fn hook(slot: &AtomicIsize, kind: WINDOWS_HOOK_ID, f: HOOKPROC) {
    if slot.load(Relaxed) != 0 {
        return;
    }
    let inst = GetModuleHandleW(None).unwrap_or_default();
    match SetWindowsHookExW(kind, f, Some(inst.into()), 0) {
        Ok(h) => slot.store(h.0 as isize, Relaxed),
        Err(_) => {
            FAILED.fetch_add(1, Relaxed);
        }
    }
}

/// Installs or removes the hooks to match what is needed right now. Runs
/// on the hook thread only.
unsafe fn sync_hooks() {
    if !ENABLED.load(Relaxed) {
        unhook(&MOUSE_HOOK);
        unhook(&KEY_HOOK);
        DRAG.store(0, Relaxed);
        return;
    }
    hook(&KEY_HOOK, WH_KEYBOARD_LL, Some(on_key));
    let win = lock(&ENGINE).win_down();
    if win || DRAG.load(Relaxed) != 0 {
        hook(&MOUSE_HOOK, WH_MOUSE_LL, Some(on_mouse));
    } else {
        unhook(&MOUSE_HOOK);
    }
}

fn remember(action: &str) {
    let mut r = lock(&RECENT);
    r.push_back(Recent {
        at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0),
        action: action.into(),
    });
    while r.len() > 24 {
        r.pop_front();
    }
}

/// Starts the hook thread (once). `sink` receives the action of each
/// matched shortcut; it must return quickly.
pub fn start(sink: impl Fn(String) + Send + Sync + 'static) {
    if SINK.set(Box::new(sink)).is_err() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("keyhook".into())
        .spawn(move || unsafe {
            let mut msg = MSG::default();
            // Creates the message queue before anyone posts to it.
            let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
            THREAD.store(GetCurrentThreadId(), Relaxed);
            // Every keystroke waits for this thread: run it first, even
            // when a game or a build keeps all cores busy.
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
            let _ = tx.send(());
            sync_hooks();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                match msg.message {
                    WM_RUN => loop {
                        let Some(a) = lock(&QUEUE).pop_front() else {
                            break;
                        };
                        remember(&a);
                        if let Some(s) = SINK.get() {
                            s(a);
                        }
                    },
                    WM_SYNC => sync_hooks(),
                    WM_REHOOK => {
                        unhook(&KEY_HOOK);
                        REINSTALLS.fetch_add(1, Relaxed);
                        sync_hooks();
                    }
                    _ => {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            unhook(&MOUSE_HOOK);
            unhook(&KEY_HOOK);
            THREAD.store(0, Relaxed);
        });
    if spawned.is_ok() {
        let _ = rx.recv_timeout(Duration::from_secs(2));
    }
}

/// Replaces the shortcuts. With `on` false or an empty table the hooks are
/// removed.
pub fn configure(table: Table, on: bool) {
    let on = on && !table.is_empty();
    lock(&ENGINE).set_table(table);
    ENABLED.store(on, Relaxed);
    post(WM_SYNC);
}

/// Pauses shortcuts while a fullscreen game is in front, except the ones in
/// `keys::works_in_games`.
pub fn set_paused(on: bool) {
    PAUSED.store(on, Relaxed);
}

/// True when a lone Super press opens something of Glasswork's right now.
pub fn super_active() -> bool {
    ENABLED.load(Relaxed) && !PAUSED.load(Relaxed) && lock(&ENGINE).owns_super()
}

/// True when the hook saw the Win key in use within the last `ms`.
pub fn saw_win(ms: u64) -> bool {
    lock(&WIN_SEEN).is_some_and(|t| t.elapsed() < Duration::from_millis(ms))
}

/// True while any modifier key is physically held.
pub fn modifiers_down() -> bool {
    mods() != 0
}

/// Taps the Win key for Windows itself (opens Start); this hook ignores it.
pub fn tap_win() {
    // Inside a shortcut the modifiers are still held, and Windows would
    // read the tap as part of a combination.
    for _ in 0..100 {
        if !modifiers_down() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    send(&[(VK_LWIN.0, false), (VK_LWIN.0, true)]);
}

/// True while the mouse button of a Win+drag is held.
pub fn dragging() -> bool {
    DRAG.load(Relaxed) != 0
}

/// Called a few times a second: installs the hook again when Windows
/// reports Win as held but the hook never saw it go down, and forgets a
/// Win press whose release was lost.
pub fn check() {
    static MISSED: AtomicU32 = AtomicU32::new(0);
    static LOST: AtomicU32 = AtomicU32::new(0);
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if !ENABLED.load(Relaxed) {
        return;
    }
    let held = down(VK_LWIN) || down(VK_RWIN);
    let seen = lock(&ENGINE).win_down();
    if !held && seen {
        if LOST.fetch_add(1, Relaxed) >= 1 {
            LOST.store(0, Relaxed);
            lock(&ENGINE).lost_win();
            post(WM_SYNC);
        }
    } else {
        LOST.store(0, Relaxed);
    }
    let blind = held && !seen;
    if !blind {
        MISSED.store(0, Relaxed);
        return;
    }
    if MISSED.fetch_add(1, Relaxed) < 1 {
        return;
    }
    let mut last = lock(&LAST);
    if last.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
        *last = Some(Instant::now());
        post(WM_REHOOK);
    }
}

pub fn stats() -> Stats {
    let events = EVENTS.load(Relaxed);
    Stats {
        installed: KEY_HOOK.load(Relaxed) != 0,
        enabled: ENABLED.load(Relaxed),
        paused: PAUSED.load(Relaxed),
        owns_super: lock(&ENGINE).owns_super(),
        events,
        handled: HANDLED.load(Relaxed),
        super_taps: TAPS.load(Relaxed),
        average_us: TOTAL_US.load(Relaxed) as f64 / events.max(1) as f64,
        slowest_us: SLOWEST_US.load(Relaxed),
        reinstalls: REINSTALLS.load(Relaxed),
        install_failures: FAILED.load(Relaxed),
        recent: lock(&RECENT).iter().rev().cloned().collect(),
    }
}

/// Removes the hooks and ends the thread (on exit).
pub fn stop() {
    ENABLED.store(false, Relaxed);
    post(WM_QUIT);
}
