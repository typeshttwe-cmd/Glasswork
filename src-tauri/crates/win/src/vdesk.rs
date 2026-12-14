//! Virtual desktops, for the workspace indicator in the menu bar.
//!
//! The list and the current desktop are read from Explorer's own state in
//! HKCU (read-only). Windows offers no public API to switch desktops, so
//! switching sends the documented Ctrl+Win+Left/Right shortcut, exactly as
//! if the user pressed it; nothing in Explorer is patched or injected.

use crate::reg::{self, HKCU};
use serde::Serialize;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Desktops {
    pub count: usize,
    /// 0-based index of the desktop in front.
    pub current: usize,
    /// User-given names ("" when unnamed), in order.
    pub names: Vec<String>,
}

fn guid_string(b: &[u8]) -> String {
    let d1 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let d2 = u16::from_le_bytes([b[4], b[5]]);
    let d3 = u16::from_le_bytes([b[6], b[7]]);
    format!(
        "{{{d1:08X}-{d2:04X}-{d3:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

fn session_id() -> u32 {
    let mut id = 0u32;
    unsafe {
        let _ = windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(
            windows::Win32::System::Threading::GetCurrentProcessId(),
            &mut id,
        );
    }
    id
}

/// The desktops and which one is in front. With a single desktop Windows
/// keeps no list, which reads as one desktop.
pub fn read() -> Desktops {
    let ids = reg::get_binary(HKCU, KEY, "VirtualDesktopIDs").unwrap_or_default();
    let list: Vec<&[u8]> = ids.chunks_exact(16).collect();
    if list.len() < 2 {
        return Desktops {
            count: 1,
            current: 0,
            names: vec![String::new()],
        };
    }
    let cur = reg::get_binary(HKCU, KEY, "CurrentVirtualDesktop").or_else(|| {
        let k = format!(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\{}\VirtualDesktops",
            session_id()
        );
        reg::get_binary(HKCU, &k, "CurrentVirtualDesktop")
    });
    let current = cur
        .filter(|c| c.len() >= 16)
        .and_then(|c| list.iter().position(|g| **g == c[..16]))
        .unwrap_or(0);
    let names = list
        .iter()
        .map(|g| {
            let k = format!(r"{KEY}\Desktops\{}", guid_string(g));
            reg::get_string(HKCU, &k, "Name").unwrap_or_default()
        })
        .collect();
    Desktops {
        count: list.len(),
        current,
        names,
    }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                } | if vk == VK_LEFT || vk == VK_RIGHT {
                    KEYEVENTF_EXTENDEDKEY
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                ..Default::default()
            },
        },
    }
}

/// Moves `delta` desktops left (negative) or right, one shortcut per step.
pub fn switch_by(delta: i32) {
    let arrow = if delta < 0 { VK_LEFT } else { VK_RIGHT };
    for _ in 0..delta.unsigned_abs().min(20) {
        let seq = [
            key(VK_LCONTROL, false),
            key(VK_LWIN, false),
            key(arrow, false),
            key(arrow, true),
            key(VK_LWIN, true),
            key(VK_LCONTROL, true),
        ];
        unsafe {
            SendInput(&seq, size_of::<INPUT>() as i32);
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn guid_formats_like_the_registry() {
        let b = [
            0x75, 0x15, 0x66, 0x38, 0x85, 0xDF, 0x90, 0x4D, 0x8A, 0x81, 0xC7, 0x28, 0x8C, 0xF1,
            0x1D, 0xFA,
        ];
        assert_eq!(
            super::guid_string(&b),
            "{38661575-DF85-4D90-8A81-C7288CF11DFA}"
        );
    }
}
