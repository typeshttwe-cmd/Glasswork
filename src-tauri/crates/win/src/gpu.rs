//! GPU sensors through the Windows display kernel (D3DKMT), the same source
//! Task Manager uses: temperature, fan speed, power and dedicated video
//! memory, for any vendor whose driver reports them (WDDM 2.4+). Values the
//! driver does not report are None.

use serde::Serialize;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMTCloseAdapter, D3DKMTEnumAdapters2, D3DKMTQueryAdapterInfo, D3DKMT_ADAPTERINFO,
    D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTER_PERFDATACAPS, D3DKMT_CLOSEADAPTER,
    D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO, D3DKMT_SEGMENTSIZEINFO,
    KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERPERFDATA_CAPS, KMTQAITYPE_GETSEGMENTSIZE,
    KMTQUERYADAPTERINFOTYPE,
};

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuSensors {
    /// °C
    pub temperature: Option<f32>,
    /// Highest safe temperature the driver reports, °C.
    pub temperature_max: Option<f32>,
    pub fan_rpm: Option<u32>,
    pub fan_max_rpm: Option<u32>,
    /// Percent of the power limit (driver dependent).
    pub power: Option<f32>,
    /// Dedicated video memory, bytes.
    pub vram_total: Option<u64>,
}

fn query<T: Default>(adapter: u32, kind: KMTQUERYADAPTERINFOTYPE, mut data: T) -> Option<T> {
    let mut q = D3DKMT_QUERYADAPTERINFO {
        hAdapter: adapter,
        Type: kind,
        pPrivateDriverData: &mut data as *mut T as *mut _,
        PrivateDriverDataSize: std::mem::size_of::<T>() as u32,
    };
    let st = unsafe { D3DKMTQueryAdapterInfo(&mut q) };
    (st.0 >= 0).then_some(data)
}

/// Reads the sensors of the GPU with the most dedicated memory (the
/// discrete card on hybrid systems).
pub fn read() -> GpuSensors {
    unsafe {
        let mut e = D3DKMT_ENUMADAPTERS2::default();
        if D3DKMTEnumAdapters2(&mut e).0 < 0 || e.NumAdapters == 0 {
            return GpuSensors::default();
        }
        let mut list = vec![D3DKMT_ADAPTERINFO::default(); e.NumAdapters as usize];
        e.pAdapters = list.as_mut_ptr();
        if D3DKMTEnumAdapters2(&mut e).0 < 0 {
            return GpuSensors::default();
        }
        list.truncate(e.NumAdapters as usize);
        let mut best: Option<(u64, GpuSensors)> = None;
        for a in &list {
            let h = a.hAdapter;
            let vram = query(
                h,
                KMTQAITYPE_GETSEGMENTSIZE,
                D3DKMT_SEGMENTSIZEINFO::default(),
            )
            .map(|s| s.DedicatedVideoMemorySize)
            .unwrap_or(0);
            let perf = query(
                h,
                KMTQAITYPE_ADAPTERPERFDATA,
                D3DKMT_ADAPTER_PERFDATA::default(),
            );
            let caps = query(
                h,
                KMTQAITYPE_ADAPTERPERFDATA_CAPS,
                D3DKMT_ADAPTER_PERFDATACAPS::default(),
            );
            let s = GpuSensors {
                temperature: perf
                    .and_then(|p| (p.Temperature > 0).then(|| p.Temperature as f32 / 10.0)),
                temperature_max: caps
                    .and_then(|c| (c.TemperatureMax > 0).then(|| c.TemperatureMax as f32 / 10.0)),
                fan_rpm: perf.and_then(|p| (p.FanRPM > 0).then_some(p.FanRPM)),
                fan_max_rpm: caps.and_then(|c| (c.MaxFanRPM > 0).then_some(c.MaxFanRPM)),
                power: perf.and_then(|p| (p.Power > 0).then(|| p.Power as f32 / 10.0)),
                vram_total: (vram > 0).then_some(vram),
            };
            if best.as_ref().is_none_or(|(v, _)| vram > *v) {
                best = Some((vram, s));
            }
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: h });
        }
        best.map(|(_, s)| s).unwrap_or_default()
    }
}
