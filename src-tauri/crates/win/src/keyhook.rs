//! Global keyboard shortcuts that Windows keeps for itself (Win+1…0,
//! Win+Tab, Win+arrows).
//!
//! `RegisterHotKey` cannot take combinations Explorer already owns, so a
//! low-level keyboard hook (`WH_KEYBOARD_LL`, the supported mechanism for
//! this) sees each key first. The hook procedure only looks the combination
//! up in a table and posts the action to another thread: it never blocks,
//! so Windows never times it out. Rules:
//! - Only combinations in the table are swallowed; every other key passes
//!   through untouched. Win+L and Ctrl+Alt+Del cannot be hooked at all.
//! - Injected keys (from any app, Glasswork included) are ignored.
//! - After a swallowed Win+… combination, releasing Win would open Start;
//!   an unassigned key (VK 0xE8) is tapped first, which Windows treats as
//!   "Win was used in a combination", so Start stays closed.
//! - The hook lives on its own thread with a message loop and is removed
//!   when that thread ends or Glasswork exits.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Modifier bits, as in `glasswork_core::keys`.
pub const WIN: u8 = 1;
pub const CTRL: u8 = 2;
pub const ALT: u8 = 4;
pub const SHIFT: u8 = 8;

type Table = std::collections::HashMap<(u8, u16), String>;
type Sink = Box<dyn Fn(String) + Send + Sync>;

static TABLE: RwLock<Option<Table>> = RwLock::new(None);
static SINK: OnceLock<Sink> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
static THREAD: AtomicU32 = AtomicU32::new(0);
static WIN_USED: AtomicBool = AtomicBool::new(false);
static HELD: Mutex<Option<HashSet<u16>>> = Mutex::new(None);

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
    m
}

fn is_modifier(vk: u16) -> bool {
    matches!(
        VIRTUAL_KEY(vk),
        VK_LWIN
            | VK_RWIN
            | VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
    )
}

fn tap_mask_key() {
    let k = |up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0xE8),
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                ..Default::default()
            },
        },
    };
    unsafe {
        SendInput(&[k(false), k(true)], size_of::<INPUT>() as i32);
    }
}

unsafe extern "system" fn proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && ENABLED.load(Ordering::Relaxed) {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        let injected = k.flags.0 & LLKHF_INJECTED.0 != 0;
        let vk = k.vkCode as u16;
        let msg = w.0 as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if !injected {
            if is_down && !is_modifier(vk) && !PAUSED.load(Ordering::Relaxed) {
                let m = mods();
                let action = TABLE
                    .read()
                    .ok()
                    .and_then(|t| t.as_ref().and_then(|t| t.get(&(m, vk)).cloned()));
                if let Some(a) = action {
                    if m & WIN != 0 {
                        WIN_USED.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut h) = HELD.lock() {
                        h.get_or_insert_with(HashSet::new).insert(vk);
                    }
                    if let Some(s) = SINK.get() {
                        s(a);
                    }
                    return LRESULT(1);
                }
            }
            if is_up {
                if let Ok(mut h) = HELD.lock() {
                    if h.as_mut().is_some_and(|h| h.remove(&vk)) {
                        return LRESULT(1);
                    }
                }
                if (vk == VK_LWIN.0 || vk == VK_RWIN.0) && WIN_USED.swap(false, Ordering::Relaxed)
                {
                    tap_mask_key();
                }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}

/// Installs the hook on its own thread (once). `sink` receives the action
/// string of each matched combination; it must return quickly.
pub fn start(sink: impl Fn(String) + Send + Sync + 'static) {
    if SINK.set(Box::new(sink)).is_err() {
        return;
    }
    std::thread::Builder::new()
        .name("keyhook".into())
        .spawn(|| unsafe {
            THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
            let inst = GetModuleHandleW(None).unwrap_or_default();
            let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), Some(inst.into()), 0)
            else {
                return;
            };
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hook);
        })
        .ok();
}

/// Replaces the shortcut table: (modifiers, virtual key) → action.
pub fn set_table(t: Table) {
    if let Ok(mut g) = TABLE.write() {
        *g = Some(t);
    }
}

/// Turns all shortcuts on or off (the hook stays installed but inert).
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Pauses shortcuts while a fullscreen game is in front.
pub fn set_paused(on: bool) {
    PAUSED.store(on, Ordering::Relaxed);
}

/// Removes the hook (on exit).
pub fn stop() {
    ENABLED.store(false, Ordering::Relaxed);
    let t = THREAD.load(Ordering::Relaxed);
    if t != 0 {
        unsafe {
            let _ = PostThreadMessageW(t, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
