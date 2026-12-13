//! Audio analysis for the music visualizers: a windowed FFT, log-spaced
//! frequency bands in 0..1, a downsampled waveform, loudness and a simple
//! beat detector. Pure math, so it is unit tested here; the Windows side
//! only feeds it samples.

use serde::Serialize;
use std::f32::consts::PI;

/// Samples analyzed per frame (power of two).
pub const FFT_SIZE: usize = 2048;
/// Frequency bands sent to the visualizers.
pub const BANDS: usize = 64;
/// Waveform points sent to the visualizers.
pub const WAVE_POINTS: usize = 128;

/// One analyzed frame, quantized to bytes so 30 frames a second stay cheap
/// to send to the pages.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct Frame {
    /// Band levels 0..255, low to high frequency.
    pub b: Vec<u8>,
    /// Waveform 0..255 (128 is silence).
    pub w: Vec<u8>,
    /// Overall loudness 0..255.
    pub l: u8,
    /// Bass, mid and treble energy 0..255.
    pub lo: u8,
    pub mid: u8,
    pub hi: u8,
    /// True on a detected beat.
    pub beat: bool,
}

/// In-place iterative radix-2 FFT. `re` and `im` must have the same
/// power-of-two length.
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let a = start + k;
                let b = a + len / 2;
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
        }
        len <<= 1;
    }
}

/// Edges (in FFT bins) of `BANDS` log-spaced bands from 30 Hz to 16 kHz.
fn band_edges(rate: u32) -> Vec<usize> {
    let bin_hz = rate as f32 / FFT_SIZE as f32;
    let (lo, hi) = (30.0f32, 16000.0f32.min(rate as f32 / 2.0 - bin_hz));
    let mut edges: Vec<usize> = (0..=BANDS)
        .map(|i| {
            let f = lo * (hi / lo).powf(i as f32 / BANDS as f32);
            ((f / bin_hz).round() as usize).clamp(1, FFT_SIZE / 2 - 1)
        })
        .collect();
    // Every band spans at least one bin.
    for i in 1..edges.len() {
        if edges[i] <= edges[i - 1] {
            edges[i] = (edges[i - 1] + 1).min(FFT_SIZE / 2);
        }
    }
    edges
}

/// Turns raw samples into frames. Keeps per-band smoothing and the beat
/// detector's history between calls.
pub struct Analyzer {
    rate: u32,
    edges: Vec<usize>,
    window: Vec<f32>,
    smooth: Vec<f32>,
    /// Slowly adapting loudness reference, so quiet and loud music both fill
    /// the visualizer.
    reference: f32,
    bass_avg: f32,
    since_beat: u32,
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Analyzer {
    pub fn new(rate: u32) -> Self {
        let rate = rate.clamp(8000, 384_000);
        Self {
            rate,
            edges: band_edges(rate),
            window: (0..FFT_SIZE)
                .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos())
                .collect(),
            smooth: vec![0.0; BANDS],
            reference: 0.02,
            bass_avg: 0.0,
            since_beat: 0,
            re: vec![0.0; FFT_SIZE],
            im: vec![0.0; FFT_SIZE],
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Analyzes the last `FFT_SIZE` mono samples (-1..1). `smoothing` 0..0.95
    /// blends with the previous frame; `gain` scales the result.
    pub fn frame(&mut self, samples: &[f32], smoothing: f32, gain: f32) -> Frame {
        let n = samples.len().min(FFT_SIZE);
        let tail = &samples[samples.len() - n..];
        for i in 0..FFT_SIZE {
            let s = if i >= FFT_SIZE - n {
                tail[i - (FFT_SIZE - n)]
            } else {
                0.0
            };
            self.re[i] = s * self.window[i];
            self.im[i] = 0.0;
        }
        fft(&mut self.re, &mut self.im);

        let rms = (tail.iter().map(|s| s * s).sum::<f32>() / n.max(1) as f32).sqrt();
        // Follow the music's loudness quickly up, slowly down.
        let target = rms.max(0.004);
        self.reference +=
            (target - self.reference) * if target > self.reference { 0.2 } else { 0.01 };

        let smoothing = smoothing.clamp(0.0, 0.95);
        let mut bands = [0.0f32; BANDS];
        for (i, band) in bands.iter_mut().enumerate() {
            let (a, b) = (self.edges[i], self.edges[i + 1].max(self.edges[i] + 1));
            let mut peak = 0.0f32;
            for k in a..b.min(FFT_SIZE / 2) {
                let m = (self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt();
                peak = peak.max(m);
            }
            // Magnitude relative to the loudness reference, in dB, mapped
            // so -48 dB..0 dB fills 0..1. Higher bands get a gentle tilt up,
            // since music has less energy there.
            let tilt = 1.0 + i as f32 / BANDS as f32 * 1.5;
            let mag = peak / (FFT_SIZE as f32 / 4.0) * tilt / (self.reference * 4.0);
            let db = 20.0 * mag.max(1e-6).log10();
            let v = ((db + 48.0) / 48.0 * gain).clamp(0.0, 1.0);
            let v = if rms < 1e-4 { 0.0 } else { v };
            let s = &mut self.smooth[i];
            // Rise immediately, fall with smoothing.
            *s = if v > *s {
                v
            } else {
                *s * smoothing + v * (1.0 - smoothing)
            };
            *band = *s;
        }

        let avg =
            |r: std::ops::Range<usize>| r.clone().map(|i| bands[i]).sum::<f32>() / r.len() as f32;
        // Bass bands are single FFT bins, so a kick lights only a few of
        // them: use the strongest, blended with the average.
        let bass_peak = bands[0..10].iter().cloned().fold(0.0f32, f32::max);
        let lo = bass_peak * 0.7 + avg(0..10) * 0.3;
        let (mid, hi) = (avg(10..40), avg(40..BANDS));

        // Beat: bass well above its running average, at most ~4 per second.
        self.since_beat = self.since_beat.saturating_add(1);
        let beat = lo > 0.35 && lo > self.bass_avg * 1.35 && self.since_beat > 7;
        if beat {
            self.since_beat = 0;
        }
        self.bass_avg = self.bass_avg * 0.92 + lo * 0.08;

        let step = n as f32 / WAVE_POINTS as f32;
        let norm = 1.0 / (self.reference * 3.0).max(0.05);
        let w = (0..WAVE_POINTS)
            .map(|i| {
                let s = tail.get((i as f32 * step) as usize).copied().unwrap_or(0.0);
                ((s * norm * gain).clamp(-1.0, 1.0) * 127.0 + 128.0) as u8
            })
            .collect();

        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Frame {
            b: bands.iter().map(|v| q(*v)).collect(),
            w,
            l: q((rms * norm).min(1.0)),
            lo: q(lo),
            mid: q(mid),
            hi: q(hi),
            beat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, rate: u32, n: usize, amp: f32) -> Vec<f32> {
        (0..n)
            .map(|i| amp * (2.0 * PI * freq * i as f32 / rate as f32).sin())
            .collect()
    }

    #[test]
    fn fft_finds_a_pure_tone() {
        let rate = 48000;
        let mut re = sine(3000.0, rate, 1024, 1.0);
        let mut im = vec![0.0; 1024];
        fft(&mut re, &mut im);
        let (k, _) = (1..512)
            .map(|k| (k, re[k].hypot(im[k])))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        assert_eq!(k, (3000.0 * 1024.0 / rate as f32).round() as usize);
    }

    #[test]
    fn tone_lights_its_band_and_silence_is_dark() {
        let mut a = Analyzer::new(48000);
        let s = sine(1000.0, 48000, FFT_SIZE, 0.5);
        let mut f = Frame::default();
        for _ in 0..30 {
            f = a.frame(&s, 0.5, 1.0);
        }
        let loudest = (0..BANDS).max_by_key(|i| f.b[*i]).unwrap();
        let hz = |i: usize| 30.0 * (16000.0f32 / 30.0).powf(i as f32 / BANDS as f32);
        assert!(
            hz(loudest) <= 1000.0 && hz(loudest + 1) >= 1000.0,
            "band {loudest}"
        );
        assert!(f.l > 0);
        let silent = a.frame(&vec![0.0; FFT_SIZE], 0.0, 1.0);
        assert!(silent.b.iter().all(|v| *v == 0));
        assert!(silent.w.iter().all(|v| *v == 128));
    }

    #[test]
    fn bands_cover_increasing_bins() {
        let e = band_edges(44100);
        assert_eq!(e.len(), BANDS + 1);
        assert!(e.windows(2).all(|p| p[1] > p[0]));
    }

    #[test]
    fn beats_are_found_in_a_kick_pattern() {
        let mut a = Analyzer::new(48000);
        let mut beats = 0;
        for i in 0..120 {
            // A 60 Hz kick every 15 frames, quiet otherwise.
            let amp = if i % 15 < 2 { 0.9 } else { 0.02 };
            if a.frame(&sine(60.0, 48000, FFT_SIZE, amp), 0.3, 1.0).beat {
                beats += 1;
            }
        }
        assert!((4..=9).contains(&beats), "{beats} beats");
    }
}
