//! Wi-Fi and Bluetooth radios through Windows.Devices.Radios (the API the
//! quick settings toggles use), plus the connected Wi-Fi network name from
//! the WLAN API.
//!
//! Limitations Windows imposes: the radio API turns radios on and off but
//! cannot join networks or pair devices (Glasswork opens the Settings page
//! for that), and since Windows 11 24H2 reading the Wi-Fi network name
//! requires location access for desktop apps; without it only "Connected"
//! is shown.

use crate::{Ctx, Res};
use serde::Serialize;
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RadioInfo {
    /// "wifi" or "bluetooth"
    pub kind: String,
    pub name: String,
    pub on: bool,
    /// False when the radio is disabled in hardware or by policy.
    pub controllable: bool,
}

fn kind_name(k: RadioKind) -> Option<&'static str> {
    if k == RadioKind::WiFi {
        Some("wifi")
    } else if k == RadioKind::Bluetooth {
        Some("bluetooth")
    } else {
        None
    }
}

pub fn list() -> Res<Vec<RadioInfo>> {
    let access = Radio::RequestAccessAsync()
        .ctx("radio access")?
        .join()
        .ctx("radio access")?;
    let radios = Radio::GetRadiosAsync()
        .ctx("radios")?
        .join()
        .ctx("radios")?;
    let mut out = Vec::new();
    for r in radios {
        let Some(kind) = r.Kind().ok().and_then(kind_name) else {
            continue;
        };
        let state = r.State().unwrap_or(RadioState::Unknown);
        out.push(RadioInfo {
            kind: kind.into(),
            name: r.Name().map(|n| n.to_string()).unwrap_or_default(),
            on: state == RadioState::On,
            controllable: access == RadioAccessStatus::Allowed && state != RadioState::Disabled,
        });
    }
    Ok(out)
}

pub fn set(kind: &str, on: bool) -> Res<()> {
    let radios = Radio::GetRadiosAsync()
        .ctx("radios")?
        .join()
        .ctx("radios")?;
    let mut found = false;
    for r in radios {
        if r.Kind().ok().and_then(kind_name) != Some(kind) {
            continue;
        }
        found = true;
        let st = r
            .SetStateAsync(if on { RadioState::On } else { RadioState::Off })
            .ctx("set radio")?
            .join()
            .ctx("set radio")?;
        if st != RadioAccessStatus::Allowed {
            return Err(
                "Windows denied access to the radio (check Settings > Privacy > Radios)".into(),
            );
        }
    }
    if found {
        Ok(())
    } else {
        Err(format!("No {kind} adapter found"))
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WifiInfo {
    pub connected: bool,
    pub ssid: Option<String>,
    /// 0..100
    pub signal: u32,
}

pub fn wifi() -> Option<WifiInfo> {
    unsafe {
        let mut ver = 0u32;
        let mut h = HANDLE::default();
        if WlanOpenHandle(2, None, &mut ver, &mut h) != 0 {
            return None;
        }
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        let mut result = None;
        if WlanEnumInterfaces(h, None, &mut list) == 0 && !list.is_null() {
            let l = &*list;
            let items =
                std::slice::from_raw_parts(l.InterfaceInfo.as_ptr(), l.dwNumberOfItems as usize);
            for it in items {
                if it.isState != wlan_interface_state_connected {
                    continue;
                }
                let mut size = 0u32;
                let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
                let r = WlanQueryInterface(
                    h,
                    &it.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    None,
                    &mut size,
                    &mut data,
                    None,
                );
                if r == 0 && !data.is_null() {
                    let a = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
                    let s = &a.wlanAssociationAttributes.dot11Ssid;
                    let len = (s.uSSIDLength as usize).min(32);
                    let ssid = String::from_utf8_lossy(&s.ucSSID[..len]).to_string();
                    result = Some(WifiInfo {
                        connected: true,
                        ssid: (!ssid.is_empty()).then_some(ssid),
                        signal: a.wlanAssociationAttributes.wlanSignalQuality,
                    });
                    WlanFreeMemory(data);
                } else {
                    result = Some(WifiInfo {
                        connected: true,
                        ssid: None,
                        signal: 0,
                    });
                }
                break;
            }
            WlanFreeMemory(list as _);
        }
        WlanCloseHandle(h, None);
        result.or(Some(WifiInfo {
            connected: false,
            ssid: None,
            signal: 0,
        }))
    }
}
