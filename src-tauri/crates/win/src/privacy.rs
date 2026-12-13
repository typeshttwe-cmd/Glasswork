//! Which apps are using the microphone or camera right now.
//!
//! Windows records per-app capability use under
//! HKCU\...\CapabilityAccessManager\ConsentStore\<capability>: each app key
//! has LastUsedTimeStart/LastUsedTimeStop (FILETIME). While an app is using
//! the device, LastUsedTimeStop is 0. This is the data behind the Settings
//! "Recent activity" page; it is not a documented API, so the result is
//! best-effort and only ever read, never written.

use crate::reg;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

const BASE: &str =
    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";

fn in_use(capability: &str) -> Vec<String> {
    let root = format!(r"{BASE}\{capability}");
    let mut out = Vec::new();
    let mut check = |path: &str, name: String| {
        let start = reg::get_qword(HKEY_CURRENT_USER, path, "LastUsedTimeStart").unwrap_or(0);
        let stop = reg::get_qword(HKEY_CURRENT_USER, path, "LastUsedTimeStop");
        if start != 0 && stop == Some(0) {
            out.push(name);
        }
    };
    for k in reg::subkeys(HKEY_CURRENT_USER, &root) {
        if k == "NonPackaged" {
            let np = format!(r"{root}\NonPackaged");
            for app in reg::subkeys(HKEY_CURRENT_USER, &np) {
                // "C:#Program Files#App#app.exe" -> "app"
                let name = app
                    .rsplit('#')
                    .next()
                    .unwrap_or(&app)
                    .trim_end_matches(".exe")
                    .trim_end_matches(".EXE")
                    .to_string();
                check(&format!(r"{np}\{app}"), name);
            }
        } else {
            // Packaged: "Microsoft.WindowsCamera_8wekyb3d8bbwe" -> "WindowsCamera"
            let name = k
                .split('_')
                .next()
                .unwrap_or(&k)
                .rsplit('.')
                .next()
                .unwrap_or(&k)
                .to_string();
            check(&format!(r"{root}\{k}"), name);
        }
    }
    out.sort();
    out.dedup();
    out
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Privacy {
    pub mic: Vec<String>,
    pub camera: Vec<String>,
}

pub fn read() -> Privacy {
    Privacy {
        mic: in_use("microphone"),
        camera: in_use("webcam"),
    }
}
