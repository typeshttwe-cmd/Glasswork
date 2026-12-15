# Glasswork architecture

Glasswork is a Rust application on Tauri 2. Rust owns every system integration, all state and all decisions; the Svelte pages only draw what Rust sends them and call typed commands back. There is no Node, Python or Electron runtime.

## Processes

| Process | Purpose |
| --- | --- |
| `glasswork.exe` | The app: event loop, services, windows. Single instance: starting it again forwards the arguments (`--quit`, `--spotlight`, or open the dashboard). |
| `glasswork.exe --watchdog <pid>` | Started by the app at launch, without a window. Waits for the app's process to end; if the restore journal shows the taskbar still changed, it puts the taskbar back and clears that entry. Does nothing after a clean exit. Not started in sandbox mode. |
| `msedgewebview2.exe` (several) | The shared WebView2 browser process for all pages. |

## Crates

```
src-tauri/crates/core   No Windows dependencies. Settings model, schema migration and sanitizing; atomic
                        store with backup; presets; themes and theme files (whitelisted keys); calculator;
                        unit conversion; duration parser; fuzzy matching; extension manifests and
                        approval fingerprints. All unit tested.
src-tauri/crates/win    Thin, safe wrappers over Win32/WinRT: media sessions, Core Audio, brightness, power,
                        metrics, windows and placement, icons, app list, radios, Wi-Fi, wallpaper/WorkerW,
                        taskbar, AppBar, cursors, DWM glass and native blur plates, fullscreen detection,
                        clipboard listener, privacy (mic/camera), drives, process wait.
src-tauri/src           The app.
```

### App modules

| Module | Responsibility |
| --- | --- |
| `main.rs` | Builder, plugins, tray, single instance, `--watchdog`/`--quit` handling, setup and crash recovery, global shortcut dispatch, focus-loss handling for panels. |
| `winmgr.rs` | **Window lifecycle manager.** Adopts overlay windows after Tauri creates them and from then on is the only code that shows, hides, orders or changes click-through for them, directly through Win32. Holds the desired state, and `reconcile` (about once a second) compares it with what Windows reports: hidden when it should be shown, lost topmost, lost overlay styles, taskbar visible while the Dock hides it. Also the hit-test thread that makes overlays click-through except over the regions their pages report, and the watchdog. |
| `overlay.rs` | Creates windows (`ensure`/`build`), lays out overlays per monitor and DPI, and presents panels (Spotlight, Control Center, Launchpad, Notification Center, Stage Manager, dashboard). Windows are never built on the event-loop thread: building waits for the loop, so `ensure` hands that case to a worker thread and finishes the request there. |
| `services.rs` | Background loops: media, volume, brightness, battery, metrics, downloads, radios, Recycle Bin, privacy, foreground app; pushes events to pages only when values change. Records activity into the notification history. |
| `apply.rs` | Applies settings: geometry, glass, global shortcuts (one table, `hotkey_table`, used for registration and dispatch), and the Windows-side changes (taskbar, startup entry, wallpaper, cursors) with the restore journal. `restore_on_exit`. |
| `modes.rs` | Desktop modes (Windows, Classic, Caelestia, Serpantinum): one switch at a time, tray entries, `--mode`, the guard that closes Start after a Win tap the hook could not see, window places before a shell and their return, Explorer restarts, diagnostics. |
| `glide.rs` | Moves tiled windows. One short-lived thread per moving window, which waits for the app to handle each step, so a slow app never builds up a queue of old moves. |
| `dock.rs`, `spotlight.rs`, `stage.rs`, `notices.rs` | Feature logic for the Dock, Spotlight, Stage Manager (snap geometry, window groups) and the notification history. |
| `extensions_rt.rs` | Loads extension manifests, checks approval fingerprints, runs approved island modules without a window. |
| `audio.rs` | Owns the WASAPI capture thread (`win::capture`) and turns samples into spectrum frames (`core::spectrum`). Runs only while at least one visible page listens. |
| `widgetdata.rs` | Data for widgets that is read on request: games (Steam/Epic manifests), photos, lyrics (opt-in), reminders delivery, gaming sessions. |
| `commands.rs` | The typed command surface the pages call. |
| `state.rs` | `AppState`: settings, store, journal, runtime state. |

## Windows

| Label | Kind | Notes |
| --- | --- | --- |
| `menubar`, `island`, `dock`, `widgets` | Overlays | Transparent, no focus, owned by `winmgr`. Click-through toggles `WS_EX_LAYERED | WS_EX_TRANSPARENT` together (a layered WebView2 window has an empty redirection surface and would never receive clicks otherwise). |
| `wallpaper` | Desktop layer | Parented into WorkerW behind the icons. Pauses while a fullscreen or maximized window covers it. |
| Dock plate | Native GDI window | Carries the DWM blur under the Dock, because DWM tint is invisible under a WebView2 page. |
| `spotlight`, `control`, `launchpad`, `notifications`, `stage` | Panels | Tool windows (never in Alt+Tab); hidden when they lose focus. Built on first use. |
| `dashboard` | Normal window | The settings app. |
| `shellbar` | Overlay | The Caelestia or Serpantinum bar, frame, pop-outs, dashboard/sidebar drawers and toasts. Full-monitor, no focus, click-through except where it draws (`data-hit` regions). Edges reserved with hidden AppBar helper windows. |
| `shellpanel` | Panel | The drawers that take typing: launcher, overview, clipboard, wallpapers, lock transition. Built on first use. |

Desktop environments (`core::environments`) save and restore whole environments inside `settings.json`. Four app modules drive them: `shellwin.rs` (bar placement, reserved edges, drawers, switching), `workspaces.rs` (virtual desktops through `win::vdesk`, the overview), `tiler.rs` (the tiling window manager on its own thread, layouts from `core::tiling`, window events from `win::wm`) and `shortcuts.rs` (the `win::keyhook` low-level keyboard hook and the key table from `core::keys`).

What a key press means is decided by `core::superkey`, a state machine without any Windows calls (so it is unit tested): the hook feeds it keys, buttons and wheel steps, and it answers whether to swallow the event, whether to keep Start closed, and which action to run. The hook thread only queues actions, so it returns in well under a millisecond; it is reinstalled if Windows drops it. `AppState::live()` gives the effective settings (everything off in Windows mode), while the stored settings keep the user's choices. tao's raw keyboard input is turned off (`DeviceEventFilter::Always`) because low-level hooks get no events while a window of the same process that asked for raw input has the focus. See [ENVIRONMENTS.md](ENVIRONMENTS.md).

## Rules that keep the desktop safe

1. **Record first, then change.** Every change to Windows (taskbar auto-hide, wallpaper, cursors) is written to `restore.json` before it is made. The taskbar, reserved screen space and animated wallpaper are temporary: they are undone on quit, by the watchdog after a crash, at the next start, by `--quit` and by the uninstaller. A picture wallpaper and a cursor scheme are the user's choices and stay after quitting; the recorded originals come back when the user switches the setting back.
2. **Never patch or inject.** Only documented, reversible APIs: AppBar registration, `ABM_SETSTATE`, `ShowWindow` on the taskbar, `SetWindowPos` on other apps' windows (only when the user asks), registry values under HKCU.
3. **Step aside for games.** Overlays hide for exclusive or borderless fullscreen apps and come back afterwards.
4. **Consent for programs.** Extensions that can start a program need explicit approval, pinned to the file's contents. Theme files can only change look-related keys.
5. **Private by default.** Clipboard history is off by default, memory only, and skips content marked private. Nothing is sent anywhere except the weather and air-quality lookups (Open-Meteo, city coordinates only), the Ping widget's echo to the host you choose, and lyrics lookups (LRCLIB, artist and title) when you turn them on.
6. **Widgets are data.** Studio and shared widgets are declarative JSON validated in Rust (`core::studio`): no scripts, no network, local images only.

## Widgets

One transparent window (`widgets.html`) hosts every desktop widget; there is no process or window per widget. `src/widgets/registry.ts` describes each kind (sizes, options, variants, data access, limits) and lazily loads its component, so only kinds on the desktop are loaded. Widgets that show the same data share one store (`shared.svelte.ts`: clock tick, weather, GPU, ping, album color, studio list; `lib/audio.svelte.ts` for audio frames), and the Rust services push changes as events. Stacks, styles, favorites, profiles and visibility are stored in `settings.json` and changed through commands (`widget_stack`, `widget_style`, `profile_apply`, …), so every change is validated and saved by Rust.

## Pages

Svelte 5 pages, one per window (`*.html` + `src/entries/*.ts`). Shared code in `src/lib`: `api.ts` (typed commands and settings), `live.svelte.ts` (settings and theme variables, including the glass engine's `glassVars`), `glass.css`. `npm run dev` serves them in a normal browser with a mock backend (`src/lib/dev/mock.ts`) for design work.

## Data

| Path | Contents |
| --- | --- |
| `%APPDATA%\Glasswork` (or `GLASSWORK_DATA_DIR`) | `settings.json` + `.bak`, `presets\`, `themes\`, `extensions\`, `restore.json`, `usage.json` |
| `%LOCALAPPDATA%\Glasswork` | icon cache, WebView2 data, `glasswork.log` |
