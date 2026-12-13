//! Audio capture for the visualizers (WASAPI, shared mode). "System" listens
//! to what the default playback device plays (loopback, no extra device or
//! permission needed); "Mic" records the default microphone, which shows
//! Windows' microphone-in-use indicator while it runs. Samples are mixed to
//! mono floats and never stored.

use crate::{Ctx, Res};
use windows::core::GUID;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    System,
    Mic,
}

impl Source {
    pub fn parse(s: &str) -> Self {
        if s == "mic" {
            Source::Mic
        } else {
            Source::System
        }
    }
}

#[derive(Clone, Copy)]
enum Fmt {
    F32,
    I16,
    I24,
    I32,
}

pub struct Capture {
    client: IAudioClient,
    cap: IAudioCaptureClient,
    enumerator: IMMDeviceEnumerator,
    source: Source,
    device: String,
    channels: usize,
    block: usize,
    fmt: Fmt,
    pub rate: u32,
}

const FLOAT_GUID: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
const PCM_GUID: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);

fn default_id(e: &IMMDeviceEnumerator, source: Source) -> Option<String> {
    unsafe {
        let flow = if source == Source::Mic {
            eCapture
        } else {
            eRender
        };
        let dev = e.GetDefaultAudioEndpoint(flow, eConsole).ok()?;
        let id = dev.GetId().ok()?;
        let s = id.to_string().ok();
        CoTaskMemFree(Some(id.0 as _));
        s
    }
}

impl Capture {
    /// Opens the default device for `source`. COM must be initialized on
    /// the calling thread.
    pub fn open(source: Source) -> Res<Self> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ctx("audio enumerator")?;
            let flow = if source == Source::Mic {
                eCapture
            } else {
                eRender
            };
            let dev = enumerator.GetDefaultAudioEndpoint(flow, eConsole).ctx(
                if source == Source::Mic {
                    "no microphone"
                } else {
                    "no playback device"
                },
            )?;
            let device = default_id(&enumerator, source).unwrap_or_default();
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).ctx("audio client")?;
            let mix = client.GetMixFormat().ctx("mix format")?;
            let wf: WAVEFORMATEX = *mix;
            let fmt = match (wf.wFormatTag, wf.wBitsPerSample) {
                (3, 32) => Some(Fmt::F32),
                (1, 16) => Some(Fmt::I16),
                (1, 24) => Some(Fmt::I24),
                (1, 32) => Some(Fmt::I32),
                (0xFFFE, bits) => {
                    let ext: WAVEFORMATEXTENSIBLE = *(mix as *const WAVEFORMATEXTENSIBLE);
                    let sub = ext.SubFormat;
                    match bits {
                        32 if sub == FLOAT_GUID => Some(Fmt::F32),
                        16 if sub == PCM_GUID => Some(Fmt::I16),
                        24 if sub == PCM_GUID => Some(Fmt::I24),
                        32 if sub == PCM_GUID => Some(Fmt::I32),
                        _ => None,
                    }
                }
                _ => None,
            };
            let Some(fmt) = fmt else {
                CoTaskMemFree(Some(mix as _));
                return Err("unsupported audio format".into());
            };
            let flags = if source == Source::System {
                AUDCLNT_STREAMFLAGS_LOOPBACK
            } else {
                0
            };
            // 100 ms buffer, polled every ~15 ms.
            let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 1_000_000, 0, mix, None);
            CoTaskMemFree(Some(mix as _));
            init.ctx("start audio capture")?;
            let cap: IAudioCaptureClient = client.GetService().ctx("capture service")?;
            client.Start().ctx("start audio capture")?;
            Ok(Self {
                client,
                cap,
                enumerator,
                source,
                device,
                channels: wf.nChannels.max(1) as usize,
                block: wf.nBlockAlign.max(1) as usize,
                fmt,
                rate: wf.nSamplesPerSec,
            })
        }
    }

    pub fn source(&self) -> Source {
        self.source
    }

    /// True when the user switched the default device (reopen to follow).
    pub fn device_changed(&self) -> bool {
        default_id(&self.enumerator, self.source).is_some_and(|id| id != self.device)
    }

    /// Appends every waiting sample (mono, -1..1) to `out`. Loopback
    /// delivers nothing while nothing plays; callers treat that as silence.
    pub fn read(&mut self, out: &mut Vec<f32>) -> Res<()> {
        unsafe {
            loop {
                let n = self.cap.GetNextPacketSize().ctx("audio packet")?;
                if n == 0 {
                    return Ok(());
                }
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                self.cap
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                    .ctx("audio buffer")?;
                let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                if silent || data.is_null() {
                    out.extend(std::iter::repeat_n(0.0, frames as usize));
                } else {
                    let bytes = std::slice::from_raw_parts(data, frames as usize * self.block);
                    let ch = self.channels;
                    let width = self.block / ch;
                    for f in 0..frames as usize {
                        let mut sum = 0.0f32;
                        for c in 0..ch {
                            let o = f * self.block + c * width;
                            let b = &bytes[o..o + width];
                            sum += match self.fmt {
                                Fmt::F32 => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                                Fmt::I16 => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
                                Fmt::I24 => {
                                    (((b[2] as i32) << 24
                                        | (b[1] as i32) << 16
                                        | (b[0] as i32) << 8)
                                        >> 8) as f32
                                        / 8_388_608.0
                                }
                                Fmt::I32 => {
                                    i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32
                                        / 2_147_483_648.0
                                }
                            };
                        }
                        let v = sum / ch as f32;
                        out.push(if v.is_finite() { v } else { 0.0 });
                    }
                }
                self.cap.ReleaseBuffer(frames).ctx("audio buffer")?;
            }
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
