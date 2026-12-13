//! Display brightness. Two real mechanisms exist on Windows:
//!
//! * Internal laptop panels: WMI `root\WMI` `WmiMonitorBrightness` (read) and
//!   `WmiMonitorBrightnessMethods.WmiSetBrightness` (write).
//! * External monitors: DDC/CI through the Monitor Configuration API
//!   (`GetMonitorBrightness`/`SetMonitorBrightness`). The monitor must have
//!   DDC/CI turned on in its own menu; many do by default.
//!
//! If neither is available, brightness is reported as unsupported and the UI
//! says so instead of showing a slider that does nothing.

use crate::{Ctx, Res};
use serde::Serialize;
use windows::core::BSTR;
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::*;

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum BrightnessSource {
    Internal,
    Ddc,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BrightnessState {
    /// 0..1
    pub level: f32,
    pub source: BrightnessSource,
}

fn monitors() -> Vec<HMONITOR> {
    unsafe extern "system" fn cb(
        m: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> windows::core::BOOL {
        let v = &mut *(data.0 as *mut Vec<HMONITOR>);
        v.push(m);
        true.into()
    }
    let mut v: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

fn with_physical<T>(f: impl Fn(&PHYSICAL_MONITOR) -> Option<T>) -> Option<T> {
    for m in monitors() {
        unsafe {
            let mut n = 0u32;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).is_err() || n == 0 {
                continue;
            }
            let mut arr = vec![PHYSICAL_MONITOR::default(); n as usize];
            if GetPhysicalMonitorsFromHMONITOR(m, &mut arr).is_err() {
                continue;
            }
            let mut result = None;
            for pm in &arr {
                if let Some(r) = f(pm) {
                    result = Some(r);
                    break;
                }
            }
            let _ = DestroyPhysicalMonitors(&arr);
            if result.is_some() {
                return result;
            }
        }
    }
    None
}

fn ddc_get() -> Option<f32> {
    with_physical(|pm| unsafe {
        let (mut min, mut cur, mut max) = (0u32, 0u32, 0u32);
        if GetMonitorBrightness(pm.hPhysicalMonitor, &mut min, &mut cur, &mut max) != 0 && max > min
        {
            Some((cur - min) as f32 / (max - min) as f32)
        } else {
            None
        }
    })
}

fn ddc_set(level: f32) -> bool {
    // Set every DDC-capable monitor so multi-monitor setups move together.
    let mut any = false;
    for m in monitors() {
        unsafe {
            let mut n = 0u32;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).is_err() || n == 0 {
                continue;
            }
            let mut arr = vec![PHYSICAL_MONITOR::default(); n as usize];
            if GetPhysicalMonitorsFromHMONITOR(m, &mut arr).is_err() {
                continue;
            }
            for pm in &arr {
                let (mut min, mut cur, mut max) = (0u32, 0u32, 0u32);
                if GetMonitorBrightness(pm.hPhysicalMonitor, &mut min, &mut cur, &mut max) != 0
                    && max > min
                {
                    let v = min + ((max - min) as f32 * level).round() as u32;
                    if SetMonitorBrightness(pm.hPhysicalMonitor, v) != 0 {
                        any = true;
                    }
                }
            }
            let _ = DestroyPhysicalMonitors(&arr);
        }
    }
    any
}

fn wmi() -> Res<IWbemServices> {
    unsafe {
        let loc: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ctx("wmi locator")?;
        loc.ConnectServer(
            &BSTR::from("ROOT\\WMI"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        )
        .ctx("wmi connect")
    }
}

fn wmi_first(svc: &IWbemServices, query: &str) -> Res<IWbemClassObject> {
    unsafe {
        let en = svc
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(query),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ctx("wmi query")?;
        let mut objs = [None];
        let mut n = 0u32;
        let _ = en.Next(WBEM_INFINITE, &mut objs, &mut n);
        objs[0]
            .take()
            .filter(|_| n > 0)
            .ok_or_else(|| "no instance".into())
    }
}

fn wmi_get() -> Option<f32> {
    let svc = wmi().ok()?;
    let obj = wmi_first(&svc, "SELECT CurrentBrightness FROM WmiMonitorBrightness").ok()?;
    let mut v = VARIANT::default();
    unsafe {
        obj.Get(
            windows::core::w!("CurrentBrightness"),
            0,
            &mut v,
            None,
            None,
        )
        .ok()?;
    }
    let n = i32::try_from(&v).ok()?;
    Some(n as f32 / 100.0)
}

fn wmi_set(level: f32) -> Res<()> {
    let svc = wmi()?;
    let inst = wmi_first(&svc, "SELECT * FROM WmiMonitorBrightnessMethods")?;
    unsafe {
        let mut path = VARIANT::default();
        inst.Get(windows::core::w!("__PATH"), 0, &mut path, None, None)
            .ctx("path")?;
        let path = BSTR::try_from(&path).ctx("path")?;
        let mut class = None;
        svc.GetObject(
            &BSTR::from("WmiMonitorBrightnessMethods"),
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            Some(&mut class),
            None,
        )
        .ctx("class")?;
        let class = class.ok_or("class")?;
        let mut in_sig = None;
        class
            .GetMethod(
                windows::core::w!("WmiSetBrightness"),
                0,
                &mut in_sig,
                std::ptr::null_mut(),
            )
            .ctx("method")?;
        let params = in_sig.ok_or("method")?.SpawnInstance(0).ctx("params")?;
        params
            .Put(windows::core::w!("Timeout"), 0, &VARIANT::from(1i32), 0)
            .ctx("timeout")?;
        params
            .Put(
                windows::core::w!("Brightness"),
                0,
                &VARIANT::from((level * 100.0).round() as i32),
                0,
            )
            .ctx("brightness")?;
        svc.ExecMethod(
            &path,
            &BSTR::from("WmiSetBrightness"),
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            &params,
            None,
            None,
        )
        .ctx("set brightness")?;
    }
    Ok(())
}

/// Reads brightness (slow for DDC/CI: call off the UI thread).
pub fn get() -> Option<BrightnessState> {
    if let Some(level) = wmi_get() {
        return Some(BrightnessState {
            level,
            source: BrightnessSource::Internal,
        });
    }
    ddc_get().map(|level| BrightnessState {
        level,
        source: BrightnessSource::Ddc,
    })
}

pub fn set(level: f32, source: BrightnessSource) -> Res<()> {
    let level = level.clamp(0.0, 1.0);
    match source {
        BrightnessSource::Internal => wmi_set(level),
        BrightnessSource::Ddc => {
            if ddc_set(level) {
                Ok(())
            } else {
                Err("The monitor did not accept the DDC/CI command".into())
            }
        }
    }
}
