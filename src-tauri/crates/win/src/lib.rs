//! Native Windows integration for Glasswork. Every module wraps one Windows
//! subsystem behind a small, safe API. Nothing here patches Explorer or
//! replaces system components: every change made through this crate is an
//! ordinary, documented, reversible API call (registry values are backed up
//! by the caller before they are changed).
#![cfg(windows)]
#![allow(clippy::missing_safety_doc)]

pub mod appbar;
pub mod apps;
pub mod audio;
pub mod brightness;
pub mod capture;
pub mod clipboard;
pub mod cursors;
pub mod desktop;
pub mod fullscreen;
pub mod glass;
pub mod gpu;
pub mod http;
pub mod icons;
pub mod launch;
pub mod media;
pub mod metrics;
pub mod ping;
pub mod power;
pub mod privacy;
pub mod process;
pub mod radios;
pub mod recycle;
pub mod reg;
pub mod session;
pub mod storage;
pub mod taskbar;
pub mod theme;
pub mod vdesk;
pub mod keyhook;
pub mod wm;
pub mod winlist;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED};

pub type Res<T> = Result<T, String>;

pub(crate) trait Ctx<T> {
    fn ctx(self, what: &str) -> Res<T>;
}

impl<T, E: std::fmt::Display> Ctx<T> for Result<T, E> {
    fn ctx(self, what: &str) -> Res<T> {
        self.map_err(|e| format!("{what}: {e}"))
    }
}

/// Initializes COM for the calling thread as multithreaded (for WinRT and
/// most COM work on background threads). Safe to call repeatedly.
pub fn com_init_mta() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

/// Initializes COM as single-threaded (shell icon extraction prefers STA).
pub fn com_init_sta() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn hstr(s: &str) -> HSTRING {
    HSTRING::from(s)
}

pub(crate) fn pcwstr(v: &[u16]) -> PCWSTR {
    PCWSTR(v.as_ptr())
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Expands `%VAR%` references using the process environment.
pub fn expand_env(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(v) if !name.is_empty() => out.push_str(&v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Encodes RGBA pixels as PNG.
pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Res<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().ctx("png header")?;
        wr.write_image_data(rgba).ctx("png data")?;
    }
    Ok(out)
}

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    use base64::Engine;
    format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn expands_env() {
        std::env::set_var("GW_TEST_X", "abc");
        assert_eq!(super::expand_env("%GW_TEST_X%\\d"), "abc\\d");
        assert_eq!(super::expand_env("50% off"), "50% off");
        assert_eq!(super::expand_env("%NOPE_NOT_SET%"), "%NOPE_NOT_SET%");
    }
}
