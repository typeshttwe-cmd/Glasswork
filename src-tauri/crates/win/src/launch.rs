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
