//! Session actions offered by Spotlight and the Control Center, plus the
//! "launch at login" entry.

use crate::{reg, Res};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "Glasswork";

pub fn lock() -> Res<()> {
    unsafe { LockWorkStation() }.map_err(|e| e.message().to_string())
}

pub fn sleep() -> Res<()> {
    if unsafe { SetSuspendState(false, false, false) } {
        Ok(())
    } else {
        Err("Windows refused to sleep".into())
    }
}

fn shutdown_exe(args: &[&str]) -> Res<()> {
    std::process::Command::new("shutdown.exe")
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn restart() -> Res<()> {
    shutdown_exe(&["/r", "/t", "0"])
}

pub fn shut_down() -> Res<()> {
    shutdown_exe(&["/s", "/t", "0"])
}

pub fn sign_out() -> Res<()> {
    shutdown_exe(&["/l"])
}

pub fn launch_at_login() -> bool {
    reg::get_string(reg::HKCU, RUN_KEY, RUN_VALUE).is_some()
}

pub fn set_launch_at_login(on: bool, exe: &str) -> Res<()> {
    if on {
        reg::set_string(
            reg::HKCU,
            RUN_KEY,
            RUN_VALUE,
            &format!("\"{exe}\" --autostart"),
            false,
        )
    } else {
        reg::delete_value(reg::HKCU, RUN_KEY, RUN_VALUE)
    }
}

pub fn beep() {
    use windows::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows::Win32::UI::WindowsAndMessaging::MB_ICONASTERISK;
    unsafe {
        let _ = MessageBeep(MB_ICONASTERISK);
    }
}
