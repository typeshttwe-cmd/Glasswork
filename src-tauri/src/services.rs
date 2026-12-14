//! Background sampling. Two threads:
//!
//! * `fast` (every 150 ms): volume, timer, fullscreen guard, media (every
//!   second), running windows for the dock (every second), downloads.
//! * `slow`: metrics at the user's interval, battery, brightness, radios
//!   while the Control Center is open, recycle bin, extension modules.
//!
//! Everything is emitted as events only when it changes, so idle cost is a
//! handful of cheap Win32 calls per second.

use crate::overlay;
use crate::state::AppState;
use crate::{dock, downloads, extensions_rt};
use glasswork_win as win;
use serde_json::json;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Sends a transient "activity" to the island (volume HUD, track change...).
pub fn activity(app: &AppHandle, value: serde_json::Value) {
    crate::notices::record(app, &value);
    let state = app.state::<AppState>();
    // In Focus only finished timers reach the island.
    let kind = value.get("kind").and_then(|k| k.as_str()).unwrap_or("");
    if state.focus.load(Ordering::Relaxed) && kind != "timer-done" && kind != "focus" {
        return;
    }
    *state.last_activity.lock() = Some(value.clone());
    let _ = app.emit_to("island", "activity", value);
}

pub fn spawn(app: AppHandle) {
    let a = app.clone();
    std::thread::Builder::new()
        .name("svc-fast".into())
        .spawn(move || fast_loop(a))
        .ok();
    std::thread::Builder::new()
        .name("svc-slow".into())
        .spawn(move || slow_loop(app))
        .ok();
}

fn fast_loop(app: AppHandle) {
    win::com_init_mta();
    let mut audio = win::audio::Audio::new().ok();
    let mut media = win::media::Media::new().ok();
    let mut last_volume: Option<win::audio::VolumeState> = None;
    let mut last_media: Option<win::media::MediaInfo> = None;
    let mut last_track = String::new();
    let mut last_dock = serde_json::Value::Null;
    let mut last_covered = false;
    let mut last_timer_emit = Instant::now() - Duration::from_secs(10);
    let mut dl = downloads::Watcher::new();
    let mut tick: u64 = 0;
    let mut last_fg = String::new();
    loop {
        let state = app.state::<AppState>();
        if state.quitting.load(Ordering::Relaxed) {
            break;
        }
        let s = state.settings.read().clone();

        // Volume: cheap read every tick, device re-bind every 3 s.
        if let Some(a) = audio.as_mut() {
            if tick.is_multiple_of(20) {
                a.refresh();
            }
            if let Ok(v) = a.get_cached() {
                if let Some(prev) = last_volume {
                    if (prev.level - v.level).abs() > 0.004 || prev.muted != v.muted {
                        let _ = app.emit("volume", v);
                        if s.island.show_volume {
                            activity(
                                &app,
                                json!({"kind": "volume", "level": v.level, "muted": v.muted}),
                            );
                        }
                    }
                } else {
                    let _ = app.emit("volume", v);
                }
                last_volume = Some(v);
            }
        } else if tick.is_multiple_of(40) {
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
        if tick.is_multiple_of(6) {
            if media.is_none() && tick.is_multiple_of(60) {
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
                                activity(
                                    &app,
                                    json!({"kind": "track", "title": info.title, "artist": info.artist}),
                                );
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

            // The menu bar names the app in front.
            if (s.menubar.enabled || !s.shell.environment.is_empty()) && tick.is_multiple_of(3) {
                let info = win::winlist::foreground_info();
                let key = info
                    .as_ref()
                    .map(|(h, _, _, t)| format!("{h}:{t}"))
                    .unwrap_or_default();
                if key != last_fg {
                    last_fg = key;
                    let v = match info {
                        Some((hwnd, exe, aumid, title)) => {
                            let apps = state.apps.read().clone();
                            let lower = exe.to_lowercase();
                            let name = apps
                                .iter()
                                .find(|a| a.exe.as_deref() == Some(lower.as_str()))
                                .or_else(|| {
                                    aumid.as_ref().and_then(|id| {
                                        apps.iter().find(|a| a.id.eq_ignore_ascii_case(id))
                                    })
                                })
                                .map(|a| a.name.clone())
                                .unwrap_or_else(|| crate::dock::pretty_exe_name(&exe));
                            json!({"name": name, "exe": exe, "title": title, "hwnd": hwnd})
                        }
                        None => json!({"name": "Desktop", "exe": "", "title": ""}),
                    };
                    let _ = app.emit_to("menubar", "foreground", v.clone());
                    let _ = app.emit_to("shellbar", "foreground", v);
                }
            }

            // Smart hide: tell the Dock whether the front window overlaps it.
            let covered = s.dock.enabled && s.dock.smart_hide && dock_covered();
            if covered != last_covered {
                last_covered = covered;
                DOCK_COVERED.store(covered, Ordering::Relaxed);
                let _ = app.emit_to("dock", "dock-covered", covered);
            }

            if s.dock.enabled {
                let poke = state.poke_windows.swap(false, Ordering::Relaxed);
                let d = dock::state(&app, &s);
                if d != last_dock || poke {
                    let _ = app.emit_to("dock", "dock-state", &d);
                    last_dock = d;
                }
            }

            crate::winmgr::reconcile(&app, &s);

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
    let mut last_privacy_check = Instant::now() - Duration::from_secs(60);
    let mut last_privacy = win::privacy::Privacy::default();
    let mut last_session = Instant::now();
    let mut last_reminders = Instant::now() - Duration::from_secs(60);
    let mut last_desks = win::vdesk::Desktops::default();
    let mut last_desk_check = Instant::now() - Duration::from_secs(60);
    loop {
        let state = app.state::<AppState>();
        if state.quitting.load(Ordering::Relaxed) {
            break;
        }
        let s = state.settings.read().clone();
        let control_open = state.control_visible.load(Ordering::Relaxed);

        // Fullscreen (gaming) session time, for the session widget.
        if last_session.elapsed() >= Duration::from_secs(2) {
            last_session = Instant::now();
            crate::widgetdata::track_session();
        }
        // Virtual desktops, for the workspace indicator of the styled bars.
        if s.menubar.enabled
            && s.menubar.show_workspaces
            && !s.appearance.style.is_empty()
            && last_desk_check.elapsed() >= Duration::from_millis(700)
        {
            last_desk_check = Instant::now();
            let d = win::vdesk::read();
            if d != last_desks {
                let _ = app.emit("desktops", &d);
                last_desks = d;
            }
        }
        // Reminders that came due.
        if last_reminders.elapsed() >= Duration::from_secs(20) {
            last_reminders = Instant::now();
            crate::widgetdata::deliver_reminders(&app);
        }

        // Microphone and camera in use (island indicator).
        if s.island.enabled
            && s.island.show_privacy
            && last_privacy_check.elapsed() >= Duration::from_secs(2)
        {
            last_privacy_check = Instant::now();
            let p = win::privacy::read();
            if p != last_privacy {
                let _ = app.emit("privacy", &p);
                last_privacy = p;
            }
        }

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
        let interval = Duration::from_millis(if s.performance.low_power {
            ms.max(3000)
        } else {
            ms
        });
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
                            activity(
                                &app,
                                json!({"kind": "power", "plugged": b.plugged_in, "percent": b.percent}),
                            );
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

static CLIP_WATCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Starts or stops the clipboard history to match the settings. History is
/// memory-only and is wiped when it is turned off.
pub fn sync_clipboard_history(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings.read().clone();
    if !s.spotlight.clipboard_history {
        state.clipboard.lock().clear();
        return; // the watcher notices and exits within a second
    }
    if CLIP_WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    let on_change = {
        let app = app.clone();
        move || {
            let Some(text) = win::clipboard::read_text_if_shareable() else {
                return;
            };
            if text.trim().is_empty() || text.len() > 100_000 {
                return;
            }
            let state = app.state::<AppState>();
            let limit = state.settings.read().spotlight.clipboard_limit as usize;
            let mut list = state.clipboard.lock();
            list.retain(|t| *t != text);
            list.push_front(text);
            list.truncate(limit);
        }
    };
    let keep = {
        let app = app.clone();
        move || {
            let state = app.state::<AppState>();
            let on = state.settings.read().spotlight.clipboard_history
                && !state.quitting.load(Ordering::Relaxed);
            if !on {
                CLIP_WATCHING.store(false, Ordering::SeqCst);
            }
            on
        }
    };
    win::clipboard::watch(on_change, keep);
}

/// Last smart-hide answer, for a Dock page that just loaded.
pub static DOCK_COVERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True when the front app window overlaps where the Dock sits.
fn dock_covered() -> bool {
    let Some(zone) = *crate::overlay::DOCK_ZONE.lock() else {
        return false;
    };
    let Some(h) = win::winlist::foreground_app() else {
        return false;
    };
    let Some((l, t, r, b)) = win::winlist::frame_rect(h) else {
        return false;
    };
    l < zone.2 && r > zone.0 && t < zone.3 && b > zone.1
}
