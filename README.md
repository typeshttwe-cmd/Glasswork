# Glasswork

A macOS-inspired desktop for Windows 11: a Dynamic Island, a magnifying Dock, Liquid Glass desktop widgets, a Control Center, Spotlight search and animated wallpapers, all configured from one dashboard.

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
| **Dashboard** | Click the tray icon, or start Glasswork again while it is running. |
| **Quit** | Tray menu › Quit Glasswork, or Dashboard › Startup › Quit. |

### Dynamic Island
A black (or glass) pill at the top center of the screen that shows live activity:

- **Now playing** for any app that uses Windows media controls (Spotify, browsers, Media Player…), with album art, a live equalizer in the accent color of the art, and play/pause/next/previous/seek.
- **Volume and brightness** HUDs when the level changes (from keys, Windows or Glasswork). Scroll over the island to change the volume.
- **Timer** countdown; start one from Spotlight (`timer 25m`, `timer 5:30`, `timer 1h 30m`) or from the expanded island.
- **Download** progress for files arriving in your Downloads folder.
- **Battery**: plugged in, unplugged and low-battery alerts (on devices with a battery).
- **System** gauges (CPU, GPU, memory) and **extension modules** in the expanded view.

Hover (or click) to expand it; tabs in the expanded island switch between media, timer, system, battery, downloads, recent alerts and modules.

### Dock
- Magnification with a smooth falloff, bounce or pulse launch animations, labels, and dots for running apps.
- Click a pinned app to open it, or to focus or minimize its window; with several windows it cycles through them. Apps that are open but not pinned appear after the separator.
- **Right-click** an icon for its window list, New Window, Show in Explorer, Keep in Dock, Remove, and Quit.
- **Drag** to reorder, drag an icon out to remove it, and drop files, folders or shortcuts onto the Dock to pin them.
- Bottom, left or right; icon size, transparency, five styles and auto-hide. While the Dock is on, the Windows taskbar is hidden (turn off "Hide the Windows taskbar" in Dashboard › Dock to keep it).
- Folders, a Recycle Bin that shows when it is full (right-click › Empty), a Spotlight button, and separators.

### Desktop widgets
Clock (analog or digital), Calendar, Weather, System, CPU, GPU, Memory, Network, Now Playing, Battery, Notes, Reminders and a custom Shortcuts widget. Each sits on the desktop as frosted glass over your actual wallpaper. Drag to move (with grid snapping), drag the corner to resize, right-click for options. Add or remove them from Dashboard › Widgets.

Weather comes from [Open-Meteo](https://open-meteo.com) (no account or key); pick your city in Dashboard › Widgets.

### Control Center
Wi-Fi and Bluetooth on/off (with the network name), Dark Mode, display brightness, volume and mute, now playing, battery, and shortcuts (Lock, Snip, Project, Settings). Choose and order its modules in the dashboard.

### Spotlight
Search apps (including Store apps), files and folders, Windows Settings pages and Glasswork actions (Lock, Sleep, Restart, Dark Mode, Empty Recycle Bin…). It also does:

- **Math**: `12% of 340`, `2^10`, `sqrt(2)*3`; `Enter` copies the result.
- **Timers**: `timer 5m`.
- **Custom commands**: define `gh` → `https://github.com/search?q={query}` and type `gh glasswork`.
- **Web search** with the engine of your choice.

Results learn from what you open. Destructive actions (Restart, Shut Down, Sign Out) ask for a second `Enter`.

### Wallpapers
Leave the wallpaper to Windows, set a picture for every display, or play a video (MP4, WebM, MOV) or animated GIF/WebP behind the desktop icons. Animated wallpapers pause while a fullscreen app or game is in front, and optionally while a maximized window covers them.

### Customization dashboard
Appearance, Dynamic Island, Dock, Widgets, Wallpapers, Control Center, Spotlight, Animations, Themes & Presets, Extensions, Performance and Startup. Changes are previewed live in the dashboard and only reach the desktop when you press **Apply** (`Ctrl+S`). **Revert** discards them.

- **Liquid Glass**: glass opacity, blur (off / light / strong acrylic), refraction highlights, dynamic lighting that follows the pointer, corner radius, accent color (or the Windows accent), light/dark/auto.
- **Themes**: Tahoe, Sequoia, Graphite, Daylight, Aurora, Minimal.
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

Extensions cannot run code inside Glasswork.

## What Glasswork changes in Windows, and how it is undone

| Setting | When | Undo |
| --- | --- | --- |
| Taskbar | Dock › "Hide the Windows taskbar" (on by default) | Turns on the taskbar's own auto-hide (original state recorded first) and hides the taskbar window. Both come back when you turn it off, turn the Dock off, or quit; after a crash, the next start (or `glasswork.exe --quit`) restores them. Restarting Explorer or signing out also shows the taskbar. |
| Desktop wallpaper | Wallpapers › Picture | Original path recorded; restored when you switch back to Windows mode. |
| Animated wallpaper | Wallpapers › Animated | A window inside the desktop layer; removed when you quit. Nothing on disk changes. |
| Cursors | Appearance › Cursors | Original cursor scheme recorded; restored when you clear it or quit. |
| Dark mode | Control Center, Spotlight | The normal Windows setting; toggle it back any time. |
| Startup entry | Startup › "Open Glasswork when you sign in" | `HKCU\…\Run\Glasswork`; removed when you turn it off. |

The record (`restore.json`) is written before each change, so if Glasswork crashes or is killed, the next start puts everything back.

## Known limits

Glasswork only shows controls it can really drive. These are Windows restrictions:

- **Other apps' notifications** are only available to packaged (MSIX) apps the user approves, so the island shows media, timers, downloads, power and Glasswork's own alerts instead.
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
| `%APPDATA%\Glasswork` | `settings.json` (+ `.bak`), `presets\`, `extensions\`, `restore.json`, `usage.json` |
| `%LOCALAPPDATA%\Glasswork` | icon cache, WebView2 data, `glasswork.log` |

Settings are written atomically with a backup; a damaged file is set aside and the last good copy is used. Set `GLASSWORK_DATA_DIR` to run with a separate profile.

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
                   themes, calculator, duration parser, fuzzy matching, extension manifests (unit tested)
  crates/win/      Windows integrations: media (GSMTC), Core Audio, brightness (WMI + DDC/CI), power,
                   metrics (PDH, IP helper), windows and icons, app list, radios, Wi-Fi, wallpaper and
                   WorkerW, taskbar, cursors, DWM glass and native blur plates, fullscreen detection
  src/             the app: windows and layout, click-through hit testing, background services, Dock
                   logic, Spotlight, settings apply/restore, the gw:// icon protocol, commands
src/               Svelte 5 UI: island, dock, widgets, spotlight, control, dashboard, wallpaper
```

## License

[MIT](LICENSE)
