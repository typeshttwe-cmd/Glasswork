//! Windows light/dark mode and accent color.

use crate::{pcwstr, reg, wide, Res};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};
use windows::UI::ViewManagement::{UIColorType, UISettings};

const PERSONALIZE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

pub fn apps_dark() -> bool {
    reg::get_dword(reg::HKCU, PERSONALIZE, "AppsUseLightTheme") == Some(0)
}

pub fn system_dark() -> bool {
    reg::get_dword(reg::HKCU, PERSONALIZE, "SystemUsesLightTheme") == Some(0)
}

pub fn transparency_enabled() -> bool {
    reg::get_dword(reg::HKCU, PERSONALIZE, "EnableTransparency") != Some(0)
}

fn broadcast(what: &str) {
    let w = wide(what);
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(pcwstr(&w).0 as isize),
            SMTO_ABORTIFHUNG,
            200,
            None,
        );
    }
}

/// Switches both the app and the system (taskbar, Start) theme, the same
/// two values the Settings app writes.
pub fn set_dark(dark: bool) -> Res<()> {
    let v = if dark { 0 } else { 1 };
    reg::set_dword(reg::HKCU, PERSONALIZE, "AppsUseLightTheme", v)?;
    reg::set_dword(reg::HKCU, PERSONALIZE, "SystemUsesLightTheme", v)?;
    std::thread::spawn(|| broadcast("ImmersiveColorSet"));
    Ok(())
}

/// The Windows accent color as `#rrggbb`.
pub fn accent() -> Option<String> {
    let s = UISettings::new().ok()?;
    let c = s.GetColorValue(UIColorType::Accent).ok()?;
    Some(format!("#{:02x}{:02x}{:02x}", c.R, c.G, c.B))
}
