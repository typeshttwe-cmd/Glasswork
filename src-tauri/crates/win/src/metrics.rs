//! System metrics with deltas computed between samples:
//! CPU (GetSystemTimes), memory (GlobalMemoryStatusEx), GPU (PDH "GPU Engine"
//! counters, the same source Task Manager uses), network (GetIfTable2 over
//! hardware interfaces) and the system drive.

use crate::{from_wide, pcwstr, reg, wide};
use serde::Serialize;
use std::time::Instant;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Performance::*;
use windows::Win32::System::SystemInformation::{
    GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::GetSystemTimes;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub cpu: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub gpu: Option<f32>,
    pub gpu_mem_used: Option<u64>,
    pub net_down: f64,
    pub net_up: f64,
    pub net_kind: String,
    pub disk_used: u64,
    pub disk_total: u64,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SystemNames {
    pub cpu: String,
    pub gpu: String,
    pub cores: usize,
}

fn ft(f: FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

struct Pdh {
    query: PDH_HQUERY,
    gpu: PDH_HCOUNTER,
    gpu_mem: PDH_HCOUNTER,
}

unsafe impl Send for Pdh {}

impl Pdh {
    fn new() -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut gpu = PDH_HCOUNTER::default();
            let mut gpu_mem = PDH_HCOUNTER::default();
            let c1 = wide("\\GPU Engine(*engtype_3D)\\Utilization Percentage");
            let c2 = wide("\\GPU Adapter Memory(*)\\Dedicated Usage");
            if PdhAddEnglishCounterW(query, pcwstr(&c1), 0, &mut gpu) != 0 {
                PdhCloseQuery(query);
                return None;
            }
            let _ = PdhAddEnglishCounterW(query, pcwstr(&c2), 0, &mut gpu_mem);
            PdhCollectQueryData(query);
            Some(Self {
                query,
                gpu,
                gpu_mem,
            })
        }
    }

    fn array(counter: PDH_HCOUNTER, fmt: PDH_FMT) -> Option<Vec<(String, f64)>> {
        unsafe {
            let mut size = 0u32;
            let mut count = 0u32;
            let r = PdhGetFormattedCounterArrayW(counter, fmt, &mut size, &mut count, None);
            if r != PDH_MORE_DATA || size == 0 {
                return Some(Vec::new());
            }
            let mut buf = vec![0u8; size as usize];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(counter, fmt, &mut size, &mut count, Some(items)) != 0 {
                return None;
            }
            let slice = std::slice::from_raw_parts(items, count as usize);
            Some(
                slice
                    .iter()
                    .map(|it| {
                        let name = it.szName.to_string().unwrap_or_default();
                        let v = if fmt == PDH_FMT_LARGE {
                            it.FmtValue.Anonymous.largeValue as f64
                        } else {
                            it.FmtValue.Anonymous.doubleValue
                        };
                        (name, v)
                    })
                    .collect(),
            )
        }
    }

    fn sample(&self) -> (Option<f32>, Option<u64>) {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return (None, None);
            }
        }
        let gpu = Self::array(self.gpu, PDH_FMT_DOUBLE).map(|v| {
            // Sum per adapter (instance names carry "luid_0x..._phys_N"), take the busiest.
            let mut per: std::collections::HashMap<String, f64> = Default::default();
            for (name, val) in v {
                let key = name
                    .split("_eng_")
                    .next()
                    .and_then(|s| s.split("luid_").nth(1))
                    .unwrap_or("")
                    .to_string();
                *per.entry(key).or_default() += val;
            }
            per.values().cloned().fold(0.0, f64::max).min(100.0) as f32
        });
        let mem = Self::array(self.gpu_mem, PDH_FMT_LARGE)
            .map(|v| v.iter().map(|(_, x)| *x as u64).max().unwrap_or(0));
        (gpu, mem)
    }
}

impl Drop for Pdh {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

pub struct Sampler {
    last_cpu: Option<(u64, u64)>,
    last_net: Option<(u64, u64, Instant)>,
    pdh: Option<Pdh>,
    pdh_tried: bool,
    disk_checked: Option<(Instant, u64, u64)>,
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            last_cpu: None,
            last_net: None,
            pdh: None,
            pdh_tried: false,
            disk_checked: None,
        }
    }

    fn cpu(&mut self) -> f32 {
        let (mut idle, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        if unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.is_err() {
            return 0.0;
        }
        let idle = ft(idle);
        let total = ft(kernel) + ft(user); // kernel includes idle
        let out = match self.last_cpu {
            Some((li, lt)) if total > lt => {
                let dt = (total - lt) as f64;
                let di = idle.saturating_sub(li) as f64;
                ((1.0 - di / dt) * 100.0).clamp(0.0, 100.0) as f32
            }
            _ => 0.0,
        };
        self.last_cpu = Some((idle, total));
        out
    }

    fn net(&mut self) -> (f64, f64, String) {
        let mut down_total = 0u64;
        let mut up_total = 0u64;
        let mut kind = String::new();
        unsafe {
            let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
            if GetIfTable2(&mut table).is_ok() && !table.is_null() {
                let t = &*table;
                let rows = std::slice::from_raw_parts(t.Table.as_ptr(), t.NumEntries as usize);
                for r in rows {
                    let hardware = r.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
                    if !hardware || r.OperStatus != IfOperStatusUp {
                        continue;
                    }
                    down_total += r.InOctets;
                    up_total += r.OutOctets;
                    if r.Type == 71 {
                        kind = "wifi".into();
                    } else if r.Type == 6 && kind.is_empty() {
                        kind = "ethernet".into();
                    }
                }
                FreeMibTable(table as _);
            }
        }
        let now = Instant::now();
        let out = match self.last_net {
            Some((d, u, t)) => {
                let secs = now.duration_since(t).as_secs_f64().max(0.001);
                (
                    down_total.saturating_sub(d) as f64 / secs,
                    up_total.saturating_sub(u) as f64 / secs,
                )
            }
            None => (0.0, 0.0),
        };
        self.last_net = Some((down_total, up_total, now));
        (
            out.0,
            out.1,
            if kind.is_empty() {
                "offline".into()
            } else {
                kind
            },
        )
    }

    fn disk(&mut self) -> (u64, u64) {
        if let Some((t, used, total)) = self.disk_checked {
            if t.elapsed().as_secs() < 60 {
                return (used, total);
            }
        }
        let root = wide("C:\\");
        let (mut free, mut total) = (0u64, 0u64);
        unsafe {
            let _ = GetDiskFreeSpaceExW(pcwstr(&root), None, Some(&mut total), Some(&mut free));
        }
        let used = total.saturating_sub(free);
        self.disk_checked = Some((Instant::now(), used, total));
        (used, total)
    }

    /// Takes one sample. `with_gpu` enables the PDH query (opened lazily,
    /// because PDH costs a few MB and a few ms; skip it when unused).
    pub fn sample(&mut self, with_gpu: bool) -> Metrics {
        let mut m = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut m);
        }
        if with_gpu && !self.pdh_tried {
            self.pdh_tried = true;
            self.pdh = Pdh::new();
        }
        if !with_gpu && self.pdh.is_some() {
            self.pdh = None;
            self.pdh_tried = false;
        }
        let (gpu, gpu_mem_used) = self
            .pdh
            .as_ref()
            .map(|p| p.sample())
            .unwrap_or((None, None));
        let (net_down, net_up, net_kind) = self.net();
        let (disk_used, disk_total) = self.disk();
        Metrics {
            cpu: self.cpu(),
            mem_used: m.ullTotalPhys - m.ullAvailPhys,
            mem_total: m.ullTotalPhys,
            gpu,
            gpu_mem_used,
            net_down,
            net_up,
            net_kind,
            disk_used,
            disk_total,
            uptime_secs: unsafe { GetTickCount64() } / 1000,
        }
    }
}

pub fn names() -> SystemNames {
    use windows::Win32::Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW};
    let cpu = reg::get_string(
        reg::HKLM,
        "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0",
        "ProcessorNameString",
    )
    .unwrap_or_default()
    .trim()
    .to_string();
    let mut gpu = String::new();
    unsafe {
        let mut i = 0;
        loop {
            let mut dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            if !EnumDisplayDevicesW(None, i, &mut dd, 0).as_bool() {
                break;
            }
            let name = from_wide(&dd.DeviceString);
            if !name.is_empty() && !name.contains("Basic") && !name.contains("Virtual") {
                gpu = name;
                break;
            }
            i += 1;
        }
    }
    SystemNames {
        cpu,
        gpu,
        cores: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
    }
}

/// A fixed or removable drive with its space.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub root: String,
    pub label: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
}

/// Every local drive (fixed and removable; network and optical drives are
/// skipped because querying them can block).
pub fn drives() -> Vec<Drive> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let root = format!("{}:\\", (b'A' + i as u8) as char);
        let w: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
        let ty = unsafe { GetDriveTypeW(PCWSTR(w.as_ptr())) };
        if ty != DRIVE_FIXED && ty != DRIVE_REMOVABLE {
            continue;
        }
        let (mut free, mut total) = (0u64, 0u64);
        if unsafe {
            GetDiskFreeSpaceExW(PCWSTR(w.as_ptr()), None, Some(&mut total), Some(&mut free))
        }
        .is_err()
        {
            continue;
        }
        let mut name = [0u16; 128];
        let _ = unsafe {
            GetVolumeInformationW(PCWSTR(w.as_ptr()), Some(&mut name), None, None, None, None)
        };
        out.push(Drive {
            root: root.clone(),
            label: from_wide(&name),
            total,
            free,
            removable: ty == DRIVE_REMOVABLE,
        });
    }
    out
}

/// Windows edition, version and build, e.g. ("Windows 11 Pro", "24H2", "26100").
pub fn os_version() -> (String, String, String) {
    let k = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let build = reg::get_string(reg::HKLM, k, "CurrentBuild").unwrap_or_default();
    let mut product =
        reg::get_string(reg::HKLM, k, "ProductName").unwrap_or_else(|| "Windows".into());
    // ProductName still says "Windows 10" on Windows 11; the build tells.
    if build.parse::<u32>().unwrap_or(0) >= 22000 {
        product = product.replace("Windows 10", "Windows 11");
    }
    let display = reg::get_string(reg::HKLM, k, "DisplayVersion").unwrap_or_default();
    (product, display, build)
}
