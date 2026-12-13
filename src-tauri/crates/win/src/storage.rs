//! Physical disks: model and temperature, read with storage property
//! queries on a handle opened without read or write access (no admin
//! rights needed). Drives whose controller does not report a temperature
//! give None.

use serde::Serialize;
use windows::core::PCWSTR;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;

const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
const STORAGE_DEVICE_PROPERTY: u32 = 0;
const STORAGE_DEVICE_TEMPERATURE_PROPERTY: u32 = 52;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub index: u32,
    pub model: String,
    /// °C
    pub temperature: Option<f32>,
    pub warning: Option<f32>,
    pub critical: Option<f32>,
}

fn query(h: windows::Win32::Foundation::HANDLE, property: u32, out: &mut [u8]) -> Option<usize> {
    // STORAGE_PROPERTY_QUERY { PropertyId, QueryType = PropertyStandardQuery, AdditionalParameters[1] }
    let mut q = [0u8; 12];
    q[0..4].copy_from_slice(&property.to_le_bytes());
    let mut got = 0u32;
    unsafe {
        DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(q.as_ptr() as *const _),
            q.len() as u32,
            Some(out.as_mut_ptr() as *mut _),
            out.len() as u32,
            Some(&mut got),
            None,
        )
        .ok()?;
    }
    Some(got as usize)
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn i16_at(b: &[u8], o: usize) -> i16 {
    b.get(o..o + 2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
fn u16_at(b: &[u8], o: usize) -> u16 {
    i16_at(b, o) as u16
}

fn cstr(b: &[u8], off: u32) -> String {
    if off == 0 || off as usize >= b.len() {
        return String::new();
    }
    let s = &b[off as usize..];
    let end = s.iter().position(|c| *c == 0).unwrap_or(s.len());
    String::from_utf8_lossy(&s[..end]).trim().to_string()
}

/// Every physical disk that can be opened (PhysicalDrive0..15).
pub fn disks() -> Vec<DiskInfo> {
    let mut out = Vec::new();
    for i in 0..16u32 {
        let path: Vec<u16> = format!("\\\\.\\PhysicalDrive{i}")
            .encode_utf16()
            .chain([0])
            .collect();
        let h = unsafe {
            CreateFileW(
                PCWSTR(path.as_ptr()),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        };
        let Ok(h) = h else {
            continue;
        };
        let mut buf = [0u8; 1024];
        let model = query(h, STORAGE_DEVICE_PROPERTY, &mut buf)
            .map(|_| {
                // STORAGE_DEVICE_DESCRIPTOR: VendorIdOffset @12, ProductIdOffset @16
                let vendor = cstr(&buf, u32_at(&buf, 12));
                let product = cstr(&buf, u32_at(&buf, 16));
                if vendor.is_empty() || product.starts_with(&vendor) {
                    product
                } else {
                    format!("{vendor} {product}")
                }
            })
            .unwrap_or_default();
        let mut t = [0u8; 512];
        let (mut temperature, mut warning, mut critical) = (None, None, None);
        if query(h, STORAGE_DEVICE_TEMPERATURE_PROPERTY, &mut t).is_some() {
            // STORAGE_TEMPERATURE_DATA_DESCRIPTOR:
            // Version u32, Size u32, Critical i16 @8, Warning i16 @10,
            // InfoCount u16 @12, then TemperatureInfo[] @24 (16 bytes each:
            // Index u16, Temperature i16 @2, ...).
            let c = i16_at(&t, 8);
            let w = i16_at(&t, 10);
            let count = u16_at(&t, 12);
            critical = (c > 0).then_some(c as f32);
            warning = (w > 0).then_some(w as f32);
            if count > 0 {
                let v = i16_at(&t, 24 + 2);
                // Unreported values come back as 0 or large sentinels.
                if v > 0 && v < 150 {
                    temperature = Some(v as f32);
                }
            }
        }
        unsafe {
            let _ = CloseHandle(h);
        }
        out.push(DiskInfo {
            index: i,
            model,
            temperature,
            warning,
            critical,
        });
    }
    out
}
