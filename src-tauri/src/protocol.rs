//! The `gw://` protocol (served at `http://gw.localhost/` on Windows):
//!
//! * `/icon?t=<target>&s=<px>`: shell icon of a file, shortcut or app,
//!   rendered on a dedicated STA thread, cached in memory and on disk.
//! * `/img?p=<path>`: a user-chosen image (custom dock icons). Only image
//!   file types are served.
//! * `/wall?m=<monitor>`: the current wallpaper of a monitor, used by the
//!   widget glass to blur what is really behind it.

use crate::state::AppState;
use glasswork_win as win;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, LazyLock};
use tauri::http::{Request, Response};
use tauri::{AppHandle, Manager, UriSchemeResponder};

type Job = Box<dyn FnOnce() + Send>;

static ICON_THREAD: LazyLock<Mutex<Sender<Job>>> = LazyLock::new(|| {
    let (tx, rx) = channel::<Job>();
    std::thread::Builder::new()
        .name("icons".into())
        .spawn(move || {
            win::com_init_sta();
            for job in rx {
                job();
            }
        })
        .expect("icon thread");
    Mutex::new(tx)
});

static MEM: LazyLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> = LazyLock::new(Default::default);

fn query(uri: &str) -> HashMap<String, String> {
    let q = uri.split_once('?').map(|(_, q)| q).unwrap_or("");
    q.split('&')
        .filter_map(|kv| {
            let (k, v) = kv.split_once('=')?;
            Some((k.to_string(), url_decode(v)))
        })
        .collect()
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(b'%');
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn respond(responder: UriSchemeResponder, status: u16, mime: &str, body: Vec<u8>) {
    let r = Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("Cache-Control", "max-age=86400")
        .header("Access-Control-Allow-Origin", "*")
        .body(body)
        .unwrap();
    responder.respond(r);
}

fn mime_for(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?.to_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        _ => return None,
    })
}

fn cache_file(dir: &PathBuf, key: &str) -> PathBuf {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    dir.join(format!("{:016x}.png", h.finish()))
}

pub fn handle(app: &AppHandle, req: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let uri = req.uri().to_string();
    let path = req.uri().path().to_string();
    let q = query(&uri);
    match path.as_str() {
        "/icon" => {
            let target = q.get("t").cloned().unwrap_or_default();
            let size: i32 = q
                .get("s")
                .and_then(|s| s.parse().ok())
                .unwrap_or(128)
                .clamp(16, 256);
            // Key includes the file's modification time so updated apps refresh.
            let expanded = win::expand_env(&target);
            let mtime = std::fs::metadata(&expanded)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let variant = q.get("v").cloned().unwrap_or_default();
            let key = format!("{}|{size}|{mtime}|{variant}", target.to_lowercase());
            if let Some(b) = MEM.lock().get(&key).cloned() {
                return respond(responder, 200, "image/png", (*b).clone());
            }
            let dir = app.state::<AppState>().cache_dir.join("icons");
            let file = cache_file(&dir, &key);
            if let Ok(b) = std::fs::read(&file) {
                MEM.lock().insert(key, Arc::new(b.clone()));
                return respond(responder, 200, "image/png", b);
            }
            let job: Job = Box::new(move || match win::icons::icon_png(&target, size) {
                Ok(png) => {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&file, &png);
                    let mut mem = MEM.lock();
                    if mem.len() > 600 {
                        mem.clear();
                    }
                    mem.insert(key, Arc::new(png.clone()));
                    respond(responder, 200, "image/png", png);
                }
                Err(_) => respond(responder, 404, "text/plain", Vec::new()),
            });
            let _ = ICON_THREAD.lock().send(job);
        }
        "/img" => {
            let p = q.get("p").cloned().unwrap_or_default();
            match mime_for(&p) {
                Some(mime) => {
                    std::thread::spawn(move || match std::fs::read(win::expand_env(&p)) {
                        Ok(b) => respond(responder, 200, mime, b),
                        Err(_) => respond(responder, 404, "text/plain", Vec::new()),
                    });
                }
                None => respond(responder, 403, "text/plain", Vec::new()),
            }
        }
        "/wall" => {
            // The wallpaper of the monitor the widgets window is on.
            let g = crate::overlay::GEOM
                .lock()
                .get("widgets")
                .copied()
                .unwrap_or_default();
            std::thread::spawn(move || {
                win::com_init_mta();
                let walls = win::desktop::wallpapers().unwrap_or_default();
                let (px, py) = (g.x + g.w / 2, g.y + g.h / 2);
                let w = walls
                    .iter()
                    .find(|w| px >= w.left && px < w.right && py >= w.top && py < w.bottom)
                    .or_else(|| walls.first());
                match w.and_then(|w| {
                    std::fs::read(&w.path)
                        .ok()
                        .map(|b| (b, mime_for(&w.path).unwrap_or("image/jpeg")))
                }) {
                    Some((b, mime)) => respond(responder, 200, mime, b),
                    None => respond(responder, 404, "text/plain", Vec::new()),
                }
            });
        }
        _ => respond(responder, 404, "text/plain", Vec::new()),
    }
}
