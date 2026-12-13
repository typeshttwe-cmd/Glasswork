//! Background sampling. Two threads:
//!
//! * `fast` (every 150 ms): volume, timer, fullscreen guard, media (every
//!   second), running windows for the dock (every second), downloads.
//! * `slow`: metrics at the user's interval, battery, brightness, radios
//!   while the Control Center is open, recycle bin, extension modules.
//!
//! Everything is emitted as events only when it changes, so idle cost is a
//! handful of cheap Win32 calls per second.

use crate::overlay::{self, GEOM};
use crate::state::AppState;
use crate::{dock, downloads, extensions_rt};
use glasswork_win as win;
use serde_json::json;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Sends a transient "activity" to the island (volume HUD, track change...).
pub fn activity(app: &AppHandle, value: serde_json::Value) {
    *app.state::<AppState>().last_activity.lock() = Some(value.clone());
    let _ = app.emit_to("island", "activity", value);
}

pub fn spawn(app: AppHandle) {
    let a = app.clone();
    std::thread::Builder::new().name("svc-fast".into()).spawn(move || fast_loop(a)).ok();
    std::thread::Builder::new().name("svc-slow".into()).spawn(move || slow_loop(app)).ok();
}

fn fast_loop(app: AppHandle) {
    win::com_init_mta();
    let mut audio = win::audio::Audio::new().ok();
    let mut media = win::media::Media::new().ok();
    let mut last_volume: Option<win::audio::VolumeState> = None;
    let mut last_media: Option<win::media::MediaInfo> = None;
    let mut last_track = String::new();
    let mut last_dock = serde_json::Value::Null;
    let mut last_timer_emit = Instant::now() - Duration::from_secs(10);
    let mut dl = downloads::Watcher::new();
    let mut tick: u64 = 0;
    loop {
        let state = app.state::<AppState>();
        if state.quitting.load(Ordering::Relaxed) {
            break;
        }
        let s = state.settings.read().clone();

        // Volume: cheap read every tick, device re-bind every 3 s.
        if let Some(a) = audio.as_mut() {
            if tick % 20 == 0 {
                a.refresh();
            }
            if let Ok(v) = a.get_cached() {
                if let Some(prev) = last_volume {
                    if (prev.level - v.level).abs() > 0.004 || prev.muted != v.muted {
                        let _ = app.emit("volume", v);
                        if s.island.show_volume {
                            activity(&app, json!({"kind": "volume", "level": v.level, "muted": v.muted}));
                        }
                    }
                } else {
                    let _ = app.emit("volume", v);
                }
                last_volume = Some(v);
            }
        } else if tick % 40 == 0 {
            audio = win::audio::Audio::new().ok();
        }

        // Timer.
        {
            let mut t = state.timer.lock();
            let st = t.state();
            if st.running && !st.paused && st.remaining == 0 {
                let label = t.label.clone();
                t.ends = None;
                t.paused_left = None;
                drop(t);
                let _ = app.emit("timer", app.state::<AppState>().timer.lock().state());
                activity(&app, json!({"kind": "timer-done", "label": label}));
                win::session::beep();
            } else if st.running && last_timer_emit.elapsed() >= Duration::from_millis(500) {
                last_timer_emit = Instant::now();
                drop(t);
                let _ = app.emit("timer", st);
            }
        }

        // Every second: media, dock, fullscreen, downloads.
        if tick % 6 == 0 {
            if media.is_none() && tick % 60 == 0 {
                media = win::media::Media::new().ok();
            }
            if let Some(m) = media.as_mut() {
                let snap = m.snapshot();
                match snap {
                    Some((info, art)) => {
                        if let Some(art) = art {
                            let _ = app.emit("media-art", art);
                        }
                        let changed = last_media.as_ref() != Some(&info);
                        if changed {
                            let _ = app.emit("media", Some(&info));
                        }
                        if info.track_key != last_track {
                            if !last_track.is_empty() && info.playing && s.island.show_media {
                                activity(&app, json!({"kind": "track", "title": info.title, "artist": info.artist}));
                            }
                            last_track = info.track_key.clone();
                        }
                        last_media = Some(info);
                    }
                    None => {
                        if last_media.is_some() {
                            let _ = app.emit("media", Option::<win::media::MediaInfo>::None);
                            last_media = None;
                            last_track.clear();
                        }
                    }
                }
            }

            if s.dock.enabled {
                let poke = state.poke_windows.swap(false, Ordering::Relaxed);
                let d = dock::state(&app, &s);
                if d != last_dock || poke {
                    let _ = app.emit_to("dock", "dock-state", &d);
                    last_dock = d;
                }
            }

            fullscreen_guard(&app, &s);

            if s.island.show_downloads {
                for ev in dl.poll() {
                    activity(&app, ev);
                }
                let _ = app.emit_to("island", "downloads", dl.active());
            }
        } else if state.poke_windows.load(Ordering::Relaxed) && s.dock.enabled {
            state.poke_windows.store(false, Ordering::Relaxed);
            let d = dock::state(&app, &s);
            let _ = app.emit_to("dock", "dock-state", &d);
            last_dock = d;
        }

        tick = tick.wrapping_add(1);
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// Hides the island and dock while a fullscreen app is in front on their
/// monitor, and brings them back afterwards.
static WALL_PAUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn fullscreen_guard(app: &AppHandle, s: &glasswork_core::Settings) {
    let any_fs = win::fullscreen::fullscreen_monitor();
    let fs = if s.performance.hide_on_fullscreen { any_fs } else { None };
    // A maximized window hides the desktop (widgets, wallpaper) on its monitor.
    let maxed = win::fullscreen::foreground_maximized();
    // The animated wallpaper stops decoding while it cannot be seen: a
    // fullscreen app or game anywhere, or (if asked) a maximized window.
    if s.wallpaper.mode == glasswork_core::settings::WallpaperMode::Animated {
        let pause = any_fs.is_some() || (s.wallpaper.pause_when_covered && maxed.is_some());
        if WALL_PAUSED.swap(pause, Ordering::Relaxed) != pause {
            let _ = app.emit_to("wallpaper", "wallpaper-pause", pause);
        }
    }
    // Each overlay should be shown exactly when it is enabled and nothing
    // covers it. Compare with what Windows actually shows and correct it, so
    // an overlay can never stay stuck hidden (or shown) by an earlier race.
    let mut changes: Vec<(&str, bool)> = Vec::new();
    for label in ["island", "dock", "widgets"] {
        let enabled = match label {
            "island" => s.island.enabled,
            "dock" => s.dock.enabled,
            _ => s.widgets.enabled,
        };
        let g = GEOM.lock().get(label).copied();
        let Some(g) = g else { continue };
        let Some(h) = app.get_webview_window(label).and_then(|w| overlay::hwnd(&w)) else { continue };
        let (cx, cy) = (g.x + g.w / 2, g.y + g.h / 2);
        let within = |r: windows::Win32::Foundation::RECT| cx >= r.left && cx < r.right && cy >= r.top && cy < r.bottom;
        let mut cover = fs.map(within).unwrap_or(false);
        if label == "widgets" {
            // Desktop widgets cannot be seen under a maximized window, and
            // need not render.
            cover = cover || maxed.map(within).unwrap_or(false);
        }
        let want = enabled && !cover;
        if win::glass::is_shown(h) != want || g.visible != want {
            changes.push((label, want));
        }
    }
    // No lock is held here: showing a window waits on the main thread.
    for (label, want) in changes {
        overlay::set_visible(app, label, want);
    }
    if s.dock.enabled {
        overlay::repair_plate(app);
    }
    // Explorer re-shows the taskbar now and then (Start, display changes);
    // hide it again while the Dock replaces it.
    if s.dock.enabled && s.dock.hide_taskbar && win::taskbar::bar_shown() && !win::fullscreen::shell_ui_in_front() {
        win::taskbar::set_bar_hidden(true);
    }
}

fn slow_loop(app: AppHandle) {
    win::com_init_mta();
    let mut sampler = win::metrics::Sampler::new();
    let mut last_metrics = Instant::now() - Duration::from_secs(60);
    let mut last_battery: Option<win::power::BatteryState> = None;
    let mut last_brightness_check = Instant::now() - Duration::from_secs(60);
    let mut last_radios = Instant::now() - Duration::from_secs(60);
    let mut last_bin = Instant::now() - Duration::from_secs(60);
    let mut last_bin_count = -1i64;
    let mut modules = extensions_rt::Modules::default();
    let mut last_screens = String::new();
    let mut last_screen_check = Instant::now();
    loop {
        let state = app.state::<AppState>();
        if state.quitting.load(Ordering::Relaxed) {
            break;
        }
        let s = state.settings.read().clone();
        let control_open = state.control_visible.load(Ordering::Relaxed);

        // Displays and work areas: re-place overlays when the taskbar auto-hides
        // or shows, or a display is added, removed or rescaled.
        if last_screen_check.elapsed() >= Duration::from_secs(2) {
            last_screen_check = Instant::now();
            let key = screens_key(&app);
            if !last_screens.is_empty() && key != last_screens {
                let a = app.clone();
                let _ = app.run_on_main_thread(move || overlay::layout(&a));
            }
            last_screens = key;
        }

        let ms = s.performance.metrics_interval_ms as u64;
        let interval = Duration::from_millis(if s.performance.low_power { ms.max(3000) } else { ms });
        if last_metrics.elapsed() >= interval {
            last_metrics = Instant::now();
            let m = sampler.sample(true);
            let _ = app.emit("metrics", m);

            // Battery: on change, with plug/low activities.
            let b = win::power::battery();
            if last_battery.as_ref() != Some(&b) {
                if let Some(prev) = &last_battery {
                    if b.present && s.island.show_battery {
                        if prev.plugged_in != b.plugged_in {
                            activity(&app, json!({"kind": "power", "plugged": b.plugged_in, "percent": b.percent}));
                        } else if !b.plugged_in && b.percent <= 20 && prev.percent > 20 {
                            activity(&app, json!({"kind": "battery-low", "percent": b.percent}));
                        }
                    }
                }
                let _ = app.emit("battery", &b);
                last_battery = Some(b);
            }
        }

        // Brightness: laptop panels are cheap to read; DDC/CI is slow, so
        // read it rarely unless the Control Center is open.
        let bright_every = if control_open { 2 } else { 6 };
        if last_brightness_check.elapsed() >= Duration::from_secs(bright_every) {
            last_brightness_check = Instant::now();
            let b = win::brightness::get();
            let mut cur = state.brightness.lock();
            let changed = match (&*cur, &b) {
                (Some(p), Some(n)) => (p.level - n.level).abs() > 0.009,
                (None, None) => false,
                _ => true,
            };
            if changed {
                if cur.is_some() && s.island.show_brightness {
                    if let Some(n) = &b {
                        activity(&app, json!({"kind": "brightness", "level": n.level}));
                    }
                }
                *cur = b.clone();
                drop(cur);
                let _ = app.emit("brightness", b);
            }
        }

        if control_open && last_radios.elapsed() >= Duration::from_secs(3) {
            last_radios = Instant::now();
            let radios = win::radios::list().unwrap_or_default();
            let wifi = win::radios::wifi();
            let _ = app.emit_to("control", "radios", json!({"radios": radios, "wifi": wifi}));
        }

        if s.dock.enabled && last_bin.elapsed() >= Duration::from_secs(4) {
            last_bin = Instant::now();
            let n = win::recycle::item_count();
            if n != last_bin_count {
                last_bin_count = n;
                state.poke_windows.store(true, Ordering::Relaxed);
                *crate::dock::TRASH_FULL.lock() = n > 0;
            }
        }

        if s.island.enabled {
            for update in modules.poll(&app, &s) {
                let _ = app.emit_to("island", "module", update);
            }
        }

        std::thread::sleep(Duration::from_millis(250));
    }
}

fn screens_key(app: &AppHandle) -> String {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let wa = m.work_area();
            format!(
                "{},{},{},{},{},{},{}",
                m.position().x,
                m.position().y,
                m.size().width,
                m.size().height,
                m.scale_factor(),
                wa.size.width,
                wa.size.height
            ) + &format!(",{},{}", wa.position.x, wa.position.y)
        })
        .collect::<Vec<_>>()
        .join(";")
}
