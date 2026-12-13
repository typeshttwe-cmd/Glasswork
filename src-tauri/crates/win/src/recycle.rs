//! Recycle Bin state for the dock's trash item.

use windows::core::PCWSTR;
use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHQueryRecycleBinW, SHQUERYRBINFO};

pub fn item_count() -> i64 {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if SHQueryRecycleBinW(PCWSTR::null(), &mut info).is_ok() {
            info.i64NumItems
        } else {
            0
        }
    }
}

/// Empties the Recycle Bin. Windows shows its own confirmation dialog.
pub fn empty() -> Result<(), String> {
    unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) }.map_err(|e| e.message().to_string())
}
