//! Shared audio analysis for every visualizer. One capture thread serves
//! all windows; it runs only while some page that asked for audio is on
//! screen, and releases the device otherwise (fullscreen game, widgets
//! hidden, last visualizer removed).

use crate::winmgr;
use glasswork_core::spectrum::{Analyzer, FFT_SIZE};
use glasswork_win as win;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Window label → requested source ("system" or "mic").
static LISTENERS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// Last capture error, for the UI.
static ERROR: LazyLock<Mutex<Option<String>>> = LazyLock::new(Default::default);

/// A page starts or stops needing audio frames.
pub fn listen(app: &AppHandle, label: &str, on: bool, source: &str) {
    {
        let mut l = LISTENERS.lock();
        if on {
            l.insert(label.to_string(), source.to_string());
        } else {
            l.remove(label);
        }
    }
    if on && !RUNNING.swap(true, Ordering::SeqCst) {
        let app = app.clone();
        std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || run(app))
            .ok();
    }
}

pub fn last_error() -> Option<String> {
    ERROR.lock().clone()
}

fn on_screen(app: &AppHandle, label: &str) -> bool {
    match label {
        "widgets" | "island" | "dock" | "menubar" | "wallpaper" => winmgr::is_visible(label),
        _ => app
            .get_webview_window(label)
            .map(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false))
            .unwrap_or(false),
    }
}

/// The source to capture: the microphone only if every active listener
/// asked for it (system audio wins otherwise), and None when nobody
/// listening is on screen.
fn wanted(app: &AppHandle) -> Option<win::capture::Source> {
    let l = LISTENERS.lock().clone();
    let active: Vec<&String> = l
        .iter()
        .filter(|(k, _)| on_screen(app, k))
        .map(|(_, v)| v)
        .collect();
    if active.is_empty() {
        return None;
    }
    Some(if active.iter().all(|s| s.as_str() == "mic") {
        win::capture::Source::Mic
    } else {
        win::capture::Source::System
    })
}

fn run(app: AppHandle) {
    win::com_init_mta();
    let mut cap: Option<win::capture::Capture> = None;
    let mut analyzer: Option<Analyzer> = None;
    let mut buf: Vec<f32> = Vec::with_capacity(FFT_SIZE * 4);
    let mut last_check = Instant::now();
    let mut idle_since: Option<Instant> = None;
    let mut retry_at = Instant::now();
    loop {
        let want = wanted(&app);
        let Some(source) = want else {
            // Nobody visible is listening: let the device go, and end the
            // thread after a while with no listeners at all.
            cap = None;
            buf.clear();
            if LISTENERS.lock().is_empty() {
                let since = *idle_since.get_or_insert_with(Instant::now);
                if since.elapsed() > Duration::from_secs(10) {
                    RUNNING.store(false, Ordering::SeqCst);
                    // A listener may have arrived while we were deciding.
                    if !LISTENERS.lock().is_empty() && !RUNNING.swap(true, Ordering::SeqCst) {
                        continue;
                    }
                    return;
                }
            } else {
                idle_since = None;
            }
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        idle_since = None;

        let stale = cap.as_ref().is_some_and(|c| {
            c.source() != source
                || (last_check.elapsed() > Duration::from_secs(2) && {
                    last_check = Instant::now();
                    c.device_changed()
                })
        });
        if stale {
            cap = None;
        }
        if cap.is_none() {
            if Instant::now() < retry_at {
                std::thread::sleep(Duration::from_millis(200));
                continue;
            }
            match win::capture::Capture::open(source) {
                Ok(c) => {
                    if analyzer.as_ref().map(|a| a.rate()) != Some(c.rate) {
                        analyzer = Some(Analyzer::new(c.rate));
                    }
                    *ERROR.lock() = None;
                    cap = Some(c);
                }
                Err(e) => {
                    log::warn!("audio capture: {e}");
                    *ERROR.lock() = Some(e.to_string());
                    let _ = app.emit("audio-error", e.to_string());
                    retry_at = Instant::now() + Duration::from_secs(5);
                    continue;
                }
            }
        }

        let frame_start = Instant::now();
        let before = buf.len();
        if let Some(c) = cap.as_mut() {
            if let Err(e) = c.read(&mut buf) {
                // Device went away (unplugged, format change): reopen.
                log::info!("audio capture: {e}");
                cap = None;
                continue;
            }
        }
        // Loopback delivers no packets during silence: feed silence so the
        // bars fall instead of freezing on the last sound.
        if buf.len() == before {
            let fresh = (analyzer.as_ref().map(|a| a.rate()).unwrap_or(48000) / 30) as usize;
            buf.extend(std::iter::repeat_n(0.0, fresh));
        }
        if buf.len() > FFT_SIZE * 2 {
            let cut = buf.len() - FFT_SIZE * 2;
            buf.drain(..cut);
        }
        if let Some(a) = analyzer.as_mut() {
            let f = a.frame(&buf, 0.55, 1.0);
            let _ = app.emit("audio-frame", f);
        }
        let spent = frame_start.elapsed();
        std::thread::sleep(Duration::from_millis(33).saturating_sub(spent));
    }
}
