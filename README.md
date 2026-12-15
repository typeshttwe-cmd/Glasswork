# Glasswork

A macOS-inspired desktop for Windows 11: a menu bar, a Dynamic Island, a magnifying Dock with stacks, Launchpad, a Notification Center, Stage Manager window groups, about 60 Liquid Glass desktop widgets with stacks, a music visualizer, desktop profiles, a Control Center, Spotlight search and animated wallpapers, all configured from one dashboard.

**What's new in 3.1:** the Windows key opens the launcher in Caelestia and Serpantinum instead of Start, a Windows mode, and clean switching between desktops. **3.0:** three complete desktop environments (Glasswork Classic, Caelestia and Serpantinum) with real Windows virtual desktops, a tiling window manager, an overview and Win+number shortcuts; see [docs/ENVIRONMENTS.md](docs/ENVIRONMENTS.md) and [CHANGELOG.md](CHANGELOG.md). Making your own widgets: [docs/WIDGET_SDK.md](docs/WIDGET_SDK.md). Architecture: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Installing and troubleshooting: [docs/INSTALL.md](docs/INSTALL.md). How it is tested: [docs/TESTING.md](docs/TESTING.md).

Glasswork is written in Rust on [Tauri 2](https://tauri.app). Every system feature (media, volume, brightness, Wi-Fi, windows, icons, wallpaper, metrics) is read and controlled through Windows APIs in Rust; the web layer only draws. It does not patch Explorer or replace system files, and every change it makes to Windows is recorded first and undone when it quits.

> Glasswork is built for Windows 11. It runs per user and needs no administrator rights.

## Install

1. Download `Glasswork_<version>_x64-setup.exe` from the [Releases](../../releases) page.
2. Run it. It installs for your user only (no admin prompt) and adds a Start menu entry. If the Microsoft Edge WebView2 Runtime is missing (it ships with Windows 11), the installer downloads it.
3. Glasswork starts, puts an icon in the notification area and opens the dashboard on first run.

Windows SmartScreen may warn that the installer is from an unknown publisher, because it is not code-signed. Choose **More info › Run anyway** if you trust the download.

**Uninstall:** Settings › Apps › Installed apps › Glasswork › Uninstall. The uninstaller first closes Glasswork cleanly, which brings the taskbar back and restores what it changed. Your settings stay in `%APPDATA%\Glasswork` unless you delete that folder.

## Using it

| | |
| --- | --- |
| **Spotlight** | `Alt+Space` (changeable). Type to search; `↑`/`↓` to move, `Enter` to open, `Ctrl+Enter` to show a file in its folder, `Esc` to close. |
| **Control Center** | `Alt+Shift+C` (changeable), double-click the Dynamic Island, or the tray menu. |
| **Launchpad** | `Alt+Shift+L` (changeable), the Launchpad tile in the Dock, or the grid icon in the menu bar. |
| **Notification Center** | `Alt+Shift+N` (changeable), or click the clock in the menu bar. |
| **Stage Manager** | `Alt+Shift+S` (changeable). |
| **Dashboard** | Click the tray icon, or start Glasswork again while it is running. |
| **Desktop environment** | Dashboard › Desktop Environments: Glasswork Classic, Caelestia or Serpantinum. Each keeps its own settings; switching never closes apps. **Windows mode** is the plain Windows desktop; `Ctrl+Alt+Shift+W` goes there and back. See [docs/ENVIRONMENTS.md](docs/ENVIRONMENTS.md). |
| **Windows key** | In Caelestia and Serpantinum a tap opens the launcher, not Start. Change it per desktop in Dashboard › Desktop Environments. |
| **Workspaces** | `Win+1`…`Win+0` go to virtual desktop 1–10, `Win+Shift+1`…`0` move the window there, `Win+Tab` opens the overview in Caelestia and Serpantinum. |
| **Quit** | Tray menu › Quit Glasswork, or Dashboard › Startup › Quit. |

### Menu bar
A thin glass bar across the top of the screen with the name of the app in front, a Launchpad button, and status items (Wi-Fi, volume, battery, Bluetooth, CPU), Spotlight and the date and time. It reserves its space like the taskbar does, so maximized windows stop below it (turn off "Reserve space" to let it float instead). It steps aside for fullscreen games and video.

### Launchpad
A fullscreen grid of every installed app, including Store apps, paged with dots. Type to filter; arrow keys and `Enter` work too. Drag icons to rearrange them, drag one onto another to make a folder, right-click to keep an app in the Dock, hide it from Launchpad, or ungroup a folder. Optional automatic grouping by category.

### Notification Center
A panel at the right edge with the date, now playing, a history of what Glasswork has seen (timers, downloads, power, media, extension changes), a calendar and the weather. **Focus** mutes island alerts and keeps them in the list instead. Other apps' notifications are not readable by unpackaged Windows apps (see Known limits).

### Stage Manager
Save the windows you have open and where they are as a group ("Writing", "Coding"), then bring a whole group back with one click: its windows return to their places and the others are minimized. It also snaps the front window to halves, quarters, thirds, center or full; with "Snap shortcuts" on, `Ctrl+Alt+arrows`, `Ctrl+Alt+Enter`, `Ctrl+Alt+C`, `U`/`I`/`J`/`K` (quarters) and `D`/`F`/`G` (thirds) do the same. Snap shortcuts are off by default so they don't take key combinations from games and other apps.

### Dynamic Island
A black (or glass) pill at the top center of the screen that shows live activity:

- **Now playing** for any app that uses Windows media controls (Spotify, browsers, Media Player…), with album art, a live equalizer in the accent color of the art, and play/pause/next/previous/seek.
- **Volume and brightness** HUDs when the level changes (from keys, Windows or Glasswork). Scroll over the island to change the volume.
- **Timer** countdown; start one from Spotlight (`timer 25m`, `timer 5:30`, `timer 1h 30m`) or from the expanded island.
- **Download** progress for files arriving in your Downloads folder.
- **Battery**: plugged in, unplugged and low-battery alerts (on devices with a battery).
- **Stopwatch** with laps next to the timer.
- **Network** speeds, and dots for **microphone and camera in use** (best effort, read-only) and for **Focus**.
- **System** gauges (CPU, GPU, memory) and **extension modules** in the expanded view.

Its color, opacity, expanded width and animation style (spring, smooth, snappy) are adjustable.

Hover (or click) to expand it; tabs in the expanded island switch between media, timer, system, battery, downloads, recent alerts and modules.

### Dock
- Magnification with a smooth falloff, bounce or pulse launch animations, labels, and dots for running apps.
- Click a pinned app to open it, or to focus or minimize its window; with several windows it cycles through them. Apps that are open but not pinned appear after the separator.
- **Right-click** an icon for its window list, New Window, Show in Explorer, Keep in Dock, Remove, and Quit.
- **Drag** to reorder, drag an icon out to remove it, and drop files, folders or shortcuts onto the Dock to pin them.
- Bottom, left or right; icon size, transparency, five styles, auto-hide, and **smart hide** (on by default: the Dock steps aside only while the window in front overlaps it). While the Dock is on, the Windows taskbar is hidden, and hidden again the moment Windows tries to show it for an opening or flashing app; it still appears for the Start menu (turn off "Hide the Windows taskbar" in Dashboard › Dock to keep it).
- Folders, **stacks** (a folder such as Downloads that opens as a grid of its newest files), a Launchpad tile, a Recycle Bin that shows when it is full (right-click › Empty), a Spotlight button, and separators.
- **Icon packs**: a folder of PNG/ICO files named after apps replaces their icons. **Layouts**: save the Dock's items as a named layout and switch between layouts.

### Desktop widgets
About 60 widgets in eight groups, all fed by real data:

| Group | Widgets |
| --- | --- |
| Time & Date | Clock (classic, minimal, numerals, orbit, neon), Flip Clock, World Clock, Calendar, Month, Agenda, Countdown, Stopwatch, Focus Timer (Pomodoro, turns on Focus) |
| Music | Now Playing, Music Player, Album Art, Lyrics (opt-in), Visualizer and its scenes, Music Scene, Pulse Art |
| System | System, CPU, GPU, GPU Sensors, Memory, Storage, Drive Health, Network Speed, Network Traffic, Battery, Uptime, About This PC |
| Weather | Weather, Temperature, Hourly Forecast, Week Forecast, Air Quality, Sunrise & Sunset |
| Productivity | Notes, Sticky Note, To-Do, Reminders, Daily Goals, Habit Tracker, Task Progress, Shortcuts, Snippets |
| Personalization | Photo Frame, Quote, Text, Wallpaper, Glass Panel, Color, Glance |
| Gaming | Game Launcher (Steam and Epic), Gaming Monitor, Ping, Session Timer |
| Creative | Snow Globe, Liquid, Particles, Watch Face, and your own Studio widgets |

- **Gallery** (Dashboard › Widgets): search, categories, Favorites, Recent, On Desktop and Custom & Shared, each with a live preview. Pick a size (Small, Medium, Large, Extra Large) and add.
- **Edit any widget** (right-click › Edit): size, options, face variant, material (Liquid, Frosted, Tinted, Solid, Clear), opacity, blur, corners, accent, tint, font, light/dark and animations.
- **Stacks**: drop a widget onto the middle of another to stack them. Switch with the dots or the scroll wheel; reorder or take widgets out from the right-click menu.
- Drag to move (with grid snapping), drag the corner to resize. Each sits on the desktop as frosted glass over your actual wallpaper.

Weather, air quality and sunrise/sunset come from [Open-Meteo](https://open-meteo.com) (no account or key); pick your city in Dashboard › Widgets. GPU and drive temperatures are read without administrator rights. In-game FPS is not shown, because it needs administrator-level tracing.

### Desktop styles
Two complete styles reshape the menu bar, Control Center, Dock, Dynamic Island and widget cards:

- **Caelestia**: frosted pastel glass, a floating pill bar with workspaces, clock and CPU/memory/GPU chips, pill corners, a mini calendar in Control Center.
- **Serpantinum**: dark smoked glass, a segmented bar with numbered workspaces, the active window, a mono clock, a live equalizer and mono telemetry; amber, violet and olive accents with 8px corners.

Pick one in **Themes & Presets** (look only) or **Desktop Profiles** (look and widget layout), or type its name in Spotlight. Your setup before the first switch is kept as the **Original** profile. Menu Bar settings has the style picker and the Workspaces and Telemetry toggles. Clicking a workspace uses Windows' own Ctrl+Win+arrow shortcut, since Windows has no public API for switching desktops.

### Music Visualizer
Dashboard › Visualizer: 11 original scenes (Spectrum, Halo, Orbit, Waveform, Aurora, Nebula, Crystal, Dot Matrix, Phosphor, Liquid, Geometry) drawn from what Windows is playing, or from a microphone. Colors follow the album art, the accent or a palette of your own; sensitivity, speed, smoothing, glow, mirroring and background are adjustable. Add any scene to the desktop as a widget. Audio is captured only while a visualizer is on screen.

### Desktop profiles
Dashboard › Desktop Profiles saves the whole desktop (widgets and stacks, wallpaper, theme and glass, Dynamic Island, Dock and visualizer) under a name. Start from Minimal, Productivity, Gaming, Music, Night or Work, and switch from the dashboard or by typing the profile name in Spotlight. Switching never changes the taskbar setting.

### Widget Studio
Dashboard › Widget Studio builds your own widgets from text, live values, bars, rings, graphs, images, album art, shapes and icons. Share them as `.gwidget` files. A custom widget is data, never code; Glasswork checks every file and shows what it reads before installing it. Format and rules: [docs/WIDGET_SDK.md](docs/WIDGET_SDK.md).

### Control Center
Wi-Fi and Bluetooth on/off (with the network name), Dark Mode, display brightness, volume and mute, now playing, battery, and shortcuts (Lock, Snip, Project, Settings). Choose and order its modules in the dashboard.

### Spotlight
Search apps (including Store apps), files and folders, Windows Settings pages and Glasswork actions (Lock, Sleep, Restart, Dark Mode, Empty Recycle Bin…). It also does:

- **Math**: `12% of 340`, `2^10`, `sqrt(2)*3`; `Enter` copies the result.
- **Units**: `5 km to mi`, `100 f in c`, `2 GB in MB`, `60 mph to km/h`.
- **Recent files** before you type anything.
- **Clipboard history** (off by default): type `clip` and a word. Kept in memory only, never on disk, and content that password managers mark as private is skipped.
- **Timers**: `timer 5m`.
- **Custom commands**: define `gh` → `https://github.com/search?q={query}` and type `gh glasswork`.
- **Web search** with the engine of your choice.

Results learn from what you open. Destructive actions (Restart, Shut Down, Sign Out) ask for a second `Enter`.

### Wallpapers
Leave the wallpaper to Windows, set a picture for every display, or play a video (MP4, WebM, MOV) or animated GIF/WebP behind the desktop icons. Animated wallpapers pause while a fullscreen app or game is in front, and optionally while a maximized window covers them.

### Customization dashboard
Appearance, Dynamic Island, Dock, Menu Bar, Widgets, Widget Studio, Visualizer, Desktop Profiles, Wallpapers, Control Center, Spotlight, Animations, Themes & Presets, Extensions, Performance and Startup. Changes are previewed live in the dashboard and only reach the desktop when you press **Apply** (`Ctrl+S`). **Revert** discards them.

- **Liquid Glass**: material (Liquid, Acrylic, Mica, Solid), tint and tint strength, edge highlight, shadow depth, glass opacity, blur (off / light / strong acrylic), refraction highlights, dynamic lighting that follows the pointer, corner radius, accent color (or the Windows accent), light/dark/auto.
- **Themes**: Tahoe, Sequoia, Graphite, Daylight, Aurora, Minimal. **Community themes** are JSON files you install, export and share; a theme file can only change how things look (colors, glass, sizes), never what Glasswork runs or where.
- **Presets**: save and restore complete setups; export and import them as JSON.
- **Cursors**: point it at a folder of `.cur`/`.ani` files.

### Extensions
Drop a JSON file into the extensions folder (Dashboard › Extensions › Open Folder) to add Spotlight commands and island modules. Modules run a program on an interval (no window) and show the first line of its output:

```json
{
  "name": "My commands",
  "version": "1.0",
  "commands": [
    { "keyword": "gh", "title": "Search GitHub", "target": "https://github.com/search?q={query}" }
  ],
  "islandModules": [
    { "id": "ip", "title": "Public IP", "glyph": "globe",
      "program": "curl.exe", "args": "-s https://ifconfig.me", "intervalSecs": 600 }
  ]
}
```

Extensions cannot run code inside Glasswork. An extension that starts a program (an island module, or a command whose target is not a web address) stays off until you review it in Dashboard › Extensions and press **Allow**; the approval is tied to the file's exact contents, so any change to it needs approval again.

## What Glasswork changes in Windows, and how it is undone

| Setting | When | Undo |
| --- | --- | --- |
| Taskbar | Dock › "Hide the Windows taskbar" (on by default) | Turns on the taskbar's own auto-hide (original state recorded first) and hides the taskbar window. Both come back when you turn it off, turn the Dock off, or quit; after a crash, the next start (or `glasswork.exe --quit`) restores them. Restarting Explorer or signing out also shows the taskbar. |
| Desktop wallpaper | Wallpapers › Picture | Original path recorded; restored when you switch back to Windows mode. |
| Animated wallpaper | Wallpapers › Animated | A window inside the desktop layer; removed when you quit. Nothing on disk changes. |
| Cursors | Appearance › Cursors | Original cursor scheme recorded; restored when you clear the setting. It stays after quitting, like a wallpaper you picked. |
| Dark mode | Control Center, Spotlight | The normal Windows setting; toggle it back any time. |
| Window frames | Caelestia / Serpantinum tiling | Focus border colour and corner style set through DWM; put back when tiling stops or you switch to Classic. Windows on the special workspace are minimized and recorded; quitting, the watchdog or the next start shows them again. |
| Reserved screen space | Menu bar › "Reserve space" (on by default), Caelestia and Serpantinum bars | A standard AppBar registration; removed when the menu bar is turned off or Glasswork quits. Windows also drops it if Glasswork's process ends. |
| Startup entry | Startup › "Open Glasswork when you sign in" | `HKCU\…\Run\Glasswork`; removed when you turn it off. |

The record (`restore.json`) is written before each change. A small watchdog process (`glasswork.exe --watchdog`) waits for Glasswork to exit; if it ends without cleaning up (crash, Task Manager), the watchdog shows the taskbar again right away. The next start, or `glasswork.exe --quit`, also puts everything back.

## Known limits

Glasswork only shows controls it can really drive. These are Windows restrictions:

- **Other apps' notifications** are only available to packaged (MSIX) apps the user approves, so the island and Notification Center show media, timers, downloads, power and Glasswork's own alerts instead.
- **Microphone and camera dots** read Windows' own privacy records; they are a best-effort hint, not a guarantee.
- **Virtual desktops** have no public API for switching or moving windows. Glasswork uses Explorer's internal virtual desktop service on Windows 11 24H2 and later and falls back to Windows' own shortcuts elsewhere; a desktop always spans every monitor. Details in [docs/ENVIRONMENTS.md](docs/ENVIRONMENTS.md).
- **Focus / Do not disturb, Night light, Airplane mode, Cast** have no public API; their buttons open the matching Settings page.
- **Brightness** works for laptop panels and for external monitors with DDC/CI enabled in the monitor's own menu.
- **Download progress** is read from partial files in the Downloads folder. Browsers do not publish the final size, so it shows activity and size so far rather than a percentage.
- **Wi-Fi network name** requires location access for desktop apps on Windows 11 24H2 and later.
- **The Dock floats above windows**: maximized windows extend under it, as they do under any floating dock. Turn on auto-hide if that is in the way.
- If **transparency effects** are off in Windows (Personalization › Colors), some builds draw glass surfaces flat.

## Performance

Overlays are separate small WebView2 windows that share one browser process. System data is gathered in Rust on two background threads and pushed to the windows only when it changes. Overlays never take focus, the island, Dock and widgets step aside for fullscreen apps and games, widgets stop rendering while a maximized window covers them, and animations pause in hidden windows. Low power mode swaps blur for a flat tint and slows sampling.

## Files

| Folder | Contents |
| --- | --- |
| `%APPDATA%\Glasswork` | `settings.json` (+ `.bak`), `presets\`, `extensions\`, `widgets\` (Studio widgets), `restore.json`, `usage.json` |
| `%LOCALAPPDATA%\Glasswork` | icon cache, WebView2 data, `glasswork.log` |

Settings are written atomically with a backup; a damaged file is set aside and the last good copy is used. Set `GLASSWORK_DATA_DIR` to run with a separate profile, and `GLASSWORK_SANDBOX=1` to run without touching anything outside Glasswork's own windows (no taskbar, startup entry, wallpaper, cursor, reserved space or global shortcut changes), as the test setup does.

## Building from source

Requirements: Windows 10/11, [Rust](https://rustup.rs) (stable, MSVC), [Node.js](https://nodejs.org) 20+, and the WebView2 runtime.

```powershell
npm install
npm run tauri dev      # run with hot reload
npm run tauri build    # release build + NSIS installer in src-tauri/target/release/bundle/nsis
```

Tests: `cargo test --workspace` in `src-tauri`, and `npm run check` for the frontend. `npm run dev` alone serves the UI in a browser with a mock backend, for design work.

### Layout

```
src-tauri/
  crates/core/     platform-independent logic: settings model and sanitizing, atomic store and presets,
                   themes and theme files, calculator, unit conversion, duration parser, fuzzy matching,
                   extension manifests and approval fingerprints (unit tested)
  crates/win/      Windows integrations: media (GSMTC), Core Audio, brightness (WMI + DDC/CI), power,
                   metrics (PDH, IP helper), windows and icons, app list, radios, Wi-Fi, wallpaper and
                   WorkerW, taskbar, AppBar, cursors, DWM glass and native blur plates, fullscreen detection,
                   window placement, clipboard listener, privacy (mic/camera), drives, process watch
  src/             the app: window lifecycle manager (winmgr) and watchdog, layout, background services,
                   Dock, Spotlight, Stage Manager, notification history, settings apply/restore,
                   the gw:// icon protocol, commands
src/               Svelte 5 UI: menubar, island, dock, widgets, launchpad, notifications, stage,
                   spotlight, control, dashboard, wallpaper
```

## License

[MIT](LICENSE)
