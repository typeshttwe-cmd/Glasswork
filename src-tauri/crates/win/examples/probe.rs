//! Read-only probe of every integration on the current machine. Changes
//! nothing. Run with `cargo run -p glasswork-win --example probe`.

use glasswork_win::*;
use std::time::Instant;

fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let r = f();
    println!("  [{name}: {:.1} ms]", t.elapsed().as_secs_f64() * 1000.0);
    r
}

fn main() {
    com_init_mta();
    println!("battery: {:?}", power::battery());
    let mut a = audio::Audio::new().expect("audio");
    println!("volume: {:?}", timed("volume", || a.get()));
    println!("brightness: {:?}", timed("brightness", brightness::get));
    let mut s = metrics::Sampler::new();
    s.sample(true);
    std::thread::sleep(std::time::Duration::from_millis(800));
    println!("metrics: {:?}", timed("metrics", || s.sample(true)));
    println!("names: {:?}", metrics::names());
    match timed("media", media::Media::new) {
        Ok(mut m) => match m.snapshot() {
            Some((info, art)) => println!(
                "media: {info:?} art={}",
                art.flatten().map(|a| a.len()).unwrap_or(0)
            ),
            None => println!("media: nothing playing"),
        },
        Err(e) => println!("media error: {e}"),
    }
    println!("radios: {:?}", timed("radios", radios::list));
    println!("wifi: {:?}", timed("wifi", radios::wifi));
    println!(
        "dark apps: {} system: {} transparency: {}",
        theme::apps_dark(),
        theme::system_dark(),
        theme::transparency_enabled()
    );
    println!("accent: {:?}", theme::accent());
    println!("taskbar autohide: {}", taskbar::autohide());
    println!("recycle items: {}", recycle::item_count());
    println!("launch at login: {}", session::launch_at_login());
    println!("wallpapers: {:?}", timed("wallpapers", desktop::wallpapers));
    println!("workerw: {:?}", desktop::worker_w());
    println!(
        "fullscreen: {:?}",
        fullscreen::fullscreen_monitor().map(|r| (r.left, r.top, r.right, r.bottom))
    );
    let wins = timed("windows", winlist::list);
    for w in wins.iter().take(12) {
        println!(
            "  win {:?} | {} | {:?} | fg={}",
            w.title.chars().take(40).collect::<String>(),
            w.exe,
            w.aumid,
            w.foreground
        );
    }
    com_init_sta();
    let apps = timed("apps", || apps::list().unwrap_or_default());
    println!("apps: {}", apps.len());
    for x in apps.iter().filter(|a| {
        let n = a.name.to_lowercase();
        n.contains("edge")
            || n.contains("terminal")
            || n.contains("notepad")
            || n == "settings"
            || n.contains("file explorer")
    }) {
        println!("  app {} | {} | {:?}", x.name, x.id, x.exe);
    }
    for t in [
        "C:\\Windows\\explorer.exe",
        "shell:AppsFolder\\MSEdge",
        "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
    ] {
        let r = timed("icon", || icons::icon_png(t, 256));
        println!("icon {t}: {:?}", r.map(|b| b.len()));
        println!("  identity: {:?}", apps::identity(t, &apps));
    }
    println!("cursor: {:?}", glass::cursor());
}
