//! Plain-text clipboard writes.

use crate::Res;
use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;

pub fn set_text(text: &str) -> Res<()> {
    let w = crate::wide(text);
    unsafe {
        let mut opened = false;
        for _ in 0..10 {
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !opened {
            return Err("The clipboard is busy".into());
        }
        let result = (|| {
            EmptyClipboard().map_err(|e| e.to_string())?;
            let mem: HGLOBAL =
                GlobalAlloc(GMEM_MOVEABLE, w.len() * 2).map_err(|e| e.to_string())?;
            let ptr = GlobalLock(mem) as *mut u16;
            if ptr.is_null() {
                return Err("GlobalLock failed".to_string());
            }
            std::ptr::copy_nonoverlapping(w.as_ptr(), ptr, w.len());
            let _ = GlobalUnlock(mem);
            SetClipboardData(CF_UNICODETEXT, Some(HANDLE(mem.0))).map_err(|e| e.to_string())?;
            Ok(())
        })();
        let _ = CloseClipboard();
        result
    }
}

/// Reads the clipboard's text, unless the program that put it there marked
/// it as private (password managers set "ExcludeClipboardContentFromMonitorProcessing"
/// or "CanIncludeInClipboardHistory" = 0).
pub fn read_text_if_shareable() -> Option<String> {
    use windows::core::w;
    use windows::Win32::System::DataExchange::{
        GetClipboardData, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
        let history = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        if IsClipboardFormatAvailable(exclude).is_ok() {
            return None;
        }
        // Retry: another program may hold the clipboard open for a moment.
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !opened {
            return None;
        }
        let mut out = None;
        let private = if IsClipboardFormatAvailable(history).is_ok() {
            match GetClipboardData(history) {
                Ok(h) => {
                    let p = GlobalLock(HGLOBAL(h.0)) as *const u32;
                    let v = if p.is_null() { 1 } else { *p };
                    let _ = GlobalUnlock(HGLOBAL(h.0));
                    v == 0
                }
                Err(_) => false,
            }
        } else {
            false
        };
        if !private {
            if let Ok(h) = GetClipboardData(CF_UNICODETEXT) {
                let p = GlobalLock(HGLOBAL(h.0)) as *const u16;
                if !p.is_null() {
                    let mut len = 0usize;
                    while *p.add(len) != 0 && len < 200_000 {
                        len += 1;
                    }
                    out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)));
                    let _ = GlobalUnlock(HGLOBAL(h.0));
                }
            }
        }
        let _ = CloseClipboard();
        out
    }
}

unsafe extern "system" fn clip_proc(
    h: windows::Win32::Foundation::HWND,
    m: u32,
    w: windows::Win32::Foundation::WPARAM,
    l: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    windows::Win32::UI::WindowsAndMessaging::DefWindowProcW(h, m, w, l)
}

/// Calls `on_change` on a dedicated thread every time the clipboard
/// changes, for as long as `keep_going` returns true (checked on each
/// change and once a second).
pub fn watch(
    on_change: impl Fn() + Send + 'static,
    keep_going: impl Fn() -> bool + Send + 'static,
) {
    use windows::core::w;
    use windows::Win32::System::DataExchange::{
        AddClipboardFormatListener, RemoveClipboardFormatListener,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;
    std::thread::Builder::new()
        .name("clipboard".into())
        .spawn(move || unsafe {
            let inst = GetModuleHandleW(None).unwrap_or_default();
            let class = w!("GlassworkClipboard");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(clip_proc),
                hInstance: inst.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let Ok(h) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(inst.into()),
                None,
            ) else {
                return;
            };
            if AddClipboardFormatListener(h).is_err() {
                let _ = DestroyWindow(h);
                return;
            }
            let _ = SetTimer(Some(h), 1, 1000, None);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message == 0x031D {
                    // WM_CLIPBOARDUPDATE
                    on_change();
                }
                if !keep_going() {
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = RemoveClipboardFormatListener(h);
            let _ = DestroyWindow(h);
        })
        .ok();
}
