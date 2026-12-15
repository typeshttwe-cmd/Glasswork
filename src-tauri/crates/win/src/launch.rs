//! Opening programs, files, folders, URLs and shell URIs.

use crate::{expand_env, pcwstr, wide, Res};
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn execute(verb: Option<&str>, file: &str, args: &str) -> Res<()> {
    let file_w = wide(&expand_env(file));
    let args_w = wide(&expand_env(args));
    let verb_w = verb.map(wide);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb_w.as_ref().map(|v| pcwstr(v)).unwrap_or(PCWSTR::null()),
        lpFile: pcwstr(&file_w),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            pcwstr(&args_w)
        },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
        .map_err(|e| format!("Could not open {file}: {}", e.message()))
}

/// Opens anything the shell can open.
pub fn open(target: &str, args: &str) -> Res<()> {
    execute(None, target, args)
}

/// The program Windows opens web links with.
fn default_browser() -> Option<String> {
    use windows::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_EXECUTABLE};
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    unsafe {
        AssocQueryStringW(
            ASSOCF_NONE,
            ASSOCSTR_EXECUTABLE,
            windows::core::w!("https"),
            windows::core::w!("open"),
            Some(windows::core::PWSTR(buf.as_mut_ptr())),
            &mut len,
        )
    }
    .ok()
    .ok()?;
    let s = crate::from_wide(&buf);
    std::path::Path::new(&s).is_file().then_some(s)
}

/// Opens one of the programs the "app" shortcut knows (`keys::APPS`).
pub fn open_app(name: &str) -> Res<()> {
    crate::winlist::allow_foreground();
    match name {
        // Windows Terminal, else the console that is always there.
        "terminal" => open("wt.exe", "").or_else(|_| open("powershell.exe", "")),
        "browser" => match default_browser() {
            Some(exe) => open(&exe, ""),
            None => open("msedge.exe", ""),
        },
        "editor" => {
            let code = [
                r"%LOCALAPPDATA%\Programs\Microsoft VS Code\Code.exe",
                r"%ProgramFiles%\Microsoft VS Code\Code.exe",
                r"%LOCALAPPDATA%\Programs\VSCodium\VSCodium.exe",
                r"%ProgramFiles%\VSCodium\VSCodium.exe",
            ]
            .iter()
            .map(|p| expand_env(p))
            .find(|p| std::path::Path::new(p).is_file());
            open(code.as_deref().unwrap_or("notepad.exe"), "")
        }
        "files" => open("explorer.exe", ""),
        "sound" => open("ms-settings:sound", ""),
        "taskmanager" => open("taskmgr.exe", ""),
        other => Err(format!("Unknown app {other}")),
    }
}

/// Opens Explorer with `path` selected.
pub fn reveal(path: &str) -> Res<()> {
    execute(
        None,
        "explorer.exe",
        &format!("/select,\"{}\"", expand_env(path)),
    )
}

pub fn run_as_admin(target: &str, args: &str) -> Res<()> {
    execute(Some("runas"), target, args)
}
