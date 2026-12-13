//! Master volume of the default playback device (Core Audio).

use crate::{Ctx, Res};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

pub struct Audio {
    enumerator: IMMDeviceEnumerator,
    endpoint: Option<(String, IAudioEndpointVolume)>,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct VolumeState {
    pub level: f32,
    pub muted: bool,
}

impl Audio {
    /// The calling thread must have COM initialized.
    pub fn new() -> Res<Self> {
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                .ctx("audio enumerator")?;
        Ok(Self {
            enumerator,
            endpoint: None,
        })
    }

    /// Returns the endpoint of the current default device, re-binding when
    /// the user switches output (headphones, HDMI, ...).
    fn endpoint(&mut self) -> Res<&IAudioEndpointVolume> {
        unsafe {
            let dev = self
                .enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .ctx("no playback device")?;
            let id = dev.GetId().ctx("device id")?;
            let id_s = id.to_string().unwrap_or_default();
            windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
            let stale = self
                .endpoint
                .as_ref()
                .map(|(i, _)| i != &id_s)
                .unwrap_or(true);
            if stale {
                let ep: IAudioEndpointVolume =
                    dev.Activate(CLSCTX_ALL, None).ctx("endpoint volume")?;
                self.endpoint = Some((id_s, ep));
            }
        }
        Ok(&self.endpoint.as_ref().unwrap().1)
    }

    /// Drops the cached endpoint so the next call re-binds to the current
    /// default device. Call every few seconds from a polling loop.
    pub fn refresh(&mut self) {
        let _ = self.endpoint();
    }

    /// Reads the volume from the cached endpoint (fast path for polling).
    pub fn get_cached(&mut self) -> Res<VolumeState> {
        if self.endpoint.is_none() {
            self.endpoint()?;
        }
        let ep = &self.endpoint.as_ref().unwrap().1;
        unsafe {
            Ok(VolumeState {
                level: ep.GetMasterVolumeLevelScalar().ctx("volume")?,
                muted: ep.GetMute().ctx("mute")?.as_bool(),
            })
        }
    }

    pub fn get(&mut self) -> Res<VolumeState> {
        let ep = self.endpoint()?;
        unsafe {
            Ok(VolumeState {
                level: ep.GetMasterVolumeLevelScalar().ctx("volume")?,
                muted: ep.GetMute().ctx("mute")?.as_bool(),
            })
        }
    }

    pub fn set_level(&mut self, level: f32) -> Res<()> {
        let ep = self.endpoint()?;
        unsafe {
            ep.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0), std::ptr::null())
                .ctx("set volume")?;
            if level > 0.0 && ep.GetMute().map(|m| m.as_bool()).unwrap_or(false) {
                let _ = ep.SetMute(false, std::ptr::null());
            }
        }
        Ok(())
    }

    pub fn set_muted(&mut self, muted: bool) -> Res<()> {
        let ep = self.endpoint()?;
        unsafe { ep.SetMute(muted, std::ptr::null()).ctx("set mute") }
    }
}
