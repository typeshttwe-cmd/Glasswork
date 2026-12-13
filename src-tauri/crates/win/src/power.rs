//! Battery and power source.

use serde::Serialize;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryState {
    pub present: bool,
    /// 0..100, or -1 when unknown.
    pub percent: i32,
    pub charging: bool,
    pub plugged_in: bool,
    pub saver: bool,
    /// Seconds of battery left, when Windows knows.
    pub seconds_left: Option<u32>,
}

pub fn battery() -> BatteryState {
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() {
        return BatteryState {
            present: false,
            percent: -1,
            charging: false,
            plugged_in: true,
            saver: false,
            seconds_left: None,
        };
    }
    let present = s.BatteryFlag != 128 && s.BatteryFlag != 255;
    BatteryState {
        present,
        percent: if s.BatteryLifePercent == 255 {
            -1
        } else {
            s.BatteryLifePercent as i32
        },
        charging: s.BatteryFlag & 8 != 0,
        plugged_in: s.ACLineStatus == 1,
        saver: s.SystemStatusFlag == 1,
        seconds_left: (s.BatteryLifeTime != u32::MAX).then_some(s.BatteryLifeTime),
    }
}
