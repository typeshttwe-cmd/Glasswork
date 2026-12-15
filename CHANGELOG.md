# Changelog

All notable changes to Glasswork. Versions follow [Semantic Versioning](https://semver.org).

## 3.1.3 — 2026-12-15

### Fixed
- The workspace can be changed from a fullscreen game with Win+1…0 or Win+wheel. All shortcuts used to pause there; the others still do.
- The bar no longer stays hidden on another workspace because of a fullscreen game on the one just left.

## 3.1.2 — 2026-12-15

### Fixed
- Caelestia's launcher, clipboard and wallpaper panels, dashboard, sidebar and bar pop-outs slide open. Their opening animation jumped from closed to open in a single frame.
- Panels that take typing start their opening animation when they are on screen, not before.

## 3.1.1 — 2026-12-15

### Fixed
- Spotlight no longer opens by itself when Glasswork starts.
- Desktop widgets stay below every app window. A program that opened while another one had the focus could end up behind them.
- Spotlight, Control Center, Notification Center, Launchpad and Stage Manager close when the desktop mode or the workspace changes, and when they are left open without the focus.
- A workspace change is no longer missed now and then by tiling and by "remember the last workspace".

## 3.1.0 — 2026-12-15

The Windows key belongs to the desktop in front, and desktops switch cleanly.

### Windows (Super) key
- In Caelestia and Serpantinum, tapping the Windows key opens and closes the launcher, and Start stays closed. Before, Glasswork only handled combinations, so Explorer still opened Start and brought the taskbar back.
- Keyboard events also reach Glasswork while one of its own windows has the focus. They did not before, so a tap there opened Start.
- One tap is one action, however long the key is held. Typing in apps is not touched, and Win+R, Win+E, Win+L, Win+Space, Alt+Tab and every other combination that is not in the shortcut table stay Windows' own.
- The tap is a normal entry in the shortcut table ("Win"): the launcher, the overview, the dashboard, the Start menu or any other action, per desktop. Classic keeps Start by default.
- Mouse and wheel shortcuts with Win held: drag moves a window, right-drag resizes it, the wheel changes workspace.

### Desktop modes
- **Windows mode**: the plain Windows desktop, with Glasswork waiting in the tray. Switch between Windows, Classic, Caelestia and Serpantinum in Dashboard › Desktop Environments, from the tray, from the launcher, with `glasswork.exe --mode <name>`, or with Ctrl+Alt+Shift+W (Windows mode and back).
- Leaving a tiling desktop, or quitting from one, puts windows back where they were before it.
- Glasswork notices when Explorer restarts and sets up the taskbar and the reserved edges again.

### Caelestia
- Its real key bindings (see docs/ENVIRONMENTS.md). Shortcut tables you did not change are updated; your own changes are kept.
- The launcher opens with all apps, the most used first. Closing it gives the keyboard back to the app you came from.
- New actions: picture-in-picture, ungroup, bring back from the special workspace, media keys, open the terminal, browser or editor.

### Fixed
- Window animations wait for each app. Before, a slow app got more moves than it could handle and went on replaying old ones for seconds, even after the desktop had changed or Glasswork had quit.
- Tiled windows no longer tremble at the end of a move, and tiling no longer raises every window above the floating ones.
- A window made fullscreen with the shortcut is no longer taken for a game, which made the bar flicker and paused the shortcuts.

### Diagnostics
- Dashboard › Desktop Environments shows the state of the keyboard hook, its speed, the taskbar, the reserved edges and the last key actions. Mode changes and hook problems are written to `glasswork.log`.

## 3.0.0 — 2026-12-14

Desktop Environments: Glasswork becomes three complete desktop shells, with real Windows virtual desktops and a tiling window manager.

### Desktop Environments
- **Dashboard › Desktop Environments** switches between **Glasswork Classic**, **Caelestia** and **Serpantinum**. Each keeps its own widgets, wallpaper, theme, Dock and bars, workspaces, window manager settings, window rules and shortcuts; switching saves the one you leave and never closes apps. Reset any environment to its defaults.
- **Caelestia**: a vertical bar on the left that flows into a rounded screen frame (reserved as screen space), workspace pills with Caelestia's stretching indicator, the active window, clock, status icons and power. Hover pop-outs for the window (live preview and actions), audio, network, Bluetooth, battery and clock. Drawers grow out of the frame with concave corners: a dashboard with Dashboard, Media, Performance and Weather tabs, a notification sidebar with quick toggles, a power menu, a volume OSD, and a launcher at the bottom with `>` commands. Material 3 colours generated from the wallpaper, or a preset.
- **Serpantinum**: a top bar of separate modules (modular, fill or solid): launcher, morphing workspace pills, now playing with a 16-bar visualizer fed by the real audio, time and date, CPU and RAM, weather, layout, keyboard, Wi-Fi, Bluetooth, volume (scroll to change), battery and notifications. A system panel (quick actions, volume and brightness, media, notifications), an info panel (calendar, weather, resources), a power menu, a launcher card, toasts and Catppuccin-style schemes. The Glasswork Dock stays.
- Both: overview, clipboard history, wallpaper picker (everywhere or per workspace), lock transition, group tabs above grouped windows and right-click menus on workspaces.

### Real workspaces
- Workspaces are Windows virtual desktops, driven through Explorer's virtual desktop service on Windows 11 24H2+ (with a fallback to Windows' own shortcuts): switch, create, remove, rename, per-desktop wallpaper, move windows, pin windows to every desktop.
- **Win+1…0** go to desktops 1–10 (created when missing), **Win+Shift+1…0** move the active window and follow it, **Win+Alt+1…0** move it and stay. Glasswork's keyboard hook takes these from Explorer without opening Start, and pauses in fullscreen games.
- **Overview** (Win+Tab in Caelestia and Serpantinum): every desktop with live window thumbnails; click to focus, drag a window to another desktop, rename, set a wallpaper, add or remove desktops, right-click for more.
- Widgets can be shown on one workspace only. The last workspace comes back after a restart.

### Tiling window manager
- Dwindle, master-stack, columns, grid and monocle layouts per monitor, with gaps, split ratio, eased window moves, a focus border and corner style.
- Focus and swap with Win+arrows, float, fullscreen, maximize, center, resize, grouping with tabs, a special (scratchpad) workspace, pin and close, all with editable shortcuts.
- Window rules (program, class or title with wildcards): float, tile, ignore, pin, or open on a given workspace.
- Drag a tiled window onto another to swap them.

### Safety
- The taskbar, reserved screen space and special-workspace windows are recorded before they change and restored on quit, on switching to Classic, by the crash watchdog and on the next start.
- Sandbox mode never switches desktops, moves windows between desktops or locks the PC.

## 2.2.0 — 2026-12-14

Two complete desktop styles, inspired by the Caelestia and Serpantinum Linux shells and rebuilt for Glasswork's glass.

### Caelestia — frosted pastel Material glass
- A **floating pill menu bar**: launcher, workspaces whose active dot stretches into a pill, the front app, a centered clock and date, compact CPU / memory / GPU chips and status icons.
- Pastel tonal colors derived from the accent. Turn on "Use the Windows accent" and set Windows to pick its accent from the wallpaper for dynamic colors.
- Heavy frosted glass (the bar paints a pre-blurred copy of your wallpaper under its glass), 16px corners and pill shapes, delicate 1px translucent borders.
- Control Center with tonal toggles, the media card and a new **mini calendar** tile. Pill Dock with a stretching indicator.
- Desktop profile with a clock/world-clock stack, calendar, media card, system and weather.

### Serpantinum — dark smoked-glass cyber minimalism
- A **segmented top bar** of separate smoked-glass modules: numbered workspaces (active in amber), the active window with a sharp violet marker, a mono clock, now playing with a **live equalizer** fed by the real audio, and mono CPU / RAM / GPU pills.
- Obsidian glass around 75 % opacity, amber, violet and olive accents, 8px modular corners, crisp 1px edges, numbers in JetBrains Mono.
- Floating translucent Dock with an 8px plate and sharp indicator bars; square toggles and gradient sliders in Control Center; a squared-off island.
- Desktop profile with the gaming monitor, a Dot Matrix equalizer in amber / violet / olive, media, clock, network traffic and drive health.

### Switching
- **Themes & Presets › Caelestia / Serpantinum** changes the look only. **Desktop Profiles › Caelestia / Serpantinum** changes the look and the widget layout.
- Typing a style's name in **Spotlight** switches to it, including ready-made profiles you have not used yet.
- The first switch away from an unsaved desktop saves it as **Original**, so you can always switch back.
- Menu Bar settings: a Desktop style picker (keeps your colors), and Workspaces and Telemetry toggles.

### Fonts and workspaces
- Inter and JetBrains Mono are bundled with Glasswork (SIL Open Font License), so nothing is installed into Windows. Glasswork draws its own icons, so no Nerd Font is needed.
- Workspaces are read from Explorer's own state. Windows has no public API to switch desktops, so clicking a workspace sends Windows' own Ctrl+Win+arrow shortcut.

## 2.1.0 — 2026-12-14

The widget platform: a library of about 60 widgets, stacks, a music visualizer, desktop profiles and a studio for your own widgets.

### Widgets
- **About 60 widgets in eight groups**: Time & Date, Music, System, Weather, Productivity, Personalization, Gaming and Creative. New ones include Flip Clock, World Clock, Month, Agenda, Countdown, Stopwatch, Focus Timer, Music Player, Album Art, Lyrics, GPU Sensors, Drive Health, Network Traffic, Uptime, Temperature, Hourly and Week Forecast, Air Quality, Sunrise & Sunset, Sticky Note, Daily Goals, Habit Tracker, Task Progress, Snippets, Photo Frame, Quote, Text, Wallpaper, Glass Panel, Color, Glance, Game Launcher, Gaming Monitor, Ping, Session Timer, Snow Globe, Liquid, Particles and Watch Face.
- **Real data only.** GPU temperature, power and VRAM (D3DKMT) and drive model and temperature are read without admin rights; ping uses the system ICMP API; games come from the Steam and Epic libraries on disk; weather adds hourly and 7-day forecasts, sunrise, UV, rain chance, air quality and pollen from Open-Meteo. Lyrics (LRCLIB) are off until you turn them on for the widget.
- **Sizes and styles per widget**: Small, Medium, Large and Extra Large, with layouts that adapt to the size; face variants (the Clock has five); material, opacity, blur, corners, accent, tint, font, light/dark and animations, all from right-click › Edit.
- **Stacks**: drop a widget onto another to stack them, switch with the dots or the scroll wheel, reorder, take widgets out. Stacks are saved.
- **Gallery** with search, categories, Favorites, Recent, On Desktop and Custom & Shared, live previews and a detail sheet with size choice.
- Hide a widget without removing it.

### Music Visualizer Studio
- 11 original scenes (Spectrum, Halo, Orbit, Waveform, Aurora, Nebula, Crystal, Dot Matrix, Phosphor, Liquid, Geometry), driven by a real-time spectrum of what Windows plays (WASAPI loopback, FFT in Rust) or a microphone.
- Album-color, accent, preset and custom palettes; sensitivity, speed, smoothing, glow, mirror, background and opacity; snapshots; add any scene to the desktop.
- Audio is captured only while a visualizer is visible, and stops when none is.

### Desktop profiles
- Save the whole desktop (widgets and stacks, wallpaper, theme and glass, Dynamic Island, Dock, visualizer) as a profile and switch instantly. Templates: Minimal, Productivity, Gaming, Music, Night, Work.
- Type a profile's name in Spotlight to switch to it.

### Widget Studio
- Build widgets from text with live tokens, values, bars, rings, graphs, images, album art, shapes and icons; drag, resize, snap and nudge on a canvas.
- Share as `.gwidget` files. Shared widgets are declarative data, checked in Rust (no scripts, no network, local images only), and the install sheet lists the data they read. See docs/WIDGET_SDK.md.

### Fixed
- The metric history behind the widget sparklines no longer triggers an update loop.

## 2.0.1 — 2026-12-13

### Fixed
- **Launchpad pages no longer go blank** when you switch pages. All pages now stay loaded side by side and slide, instead of being rebuilt and faded in each time.
- **The taskbar stays gone while the Dock replaces it.** Windows brings the taskbar back when an app opens or flashes for attention; Glasswork now hides it again the instant that happens (on every monitor) instead of up to a second later. It still appears for the Start menu and search, and comes back as before when you quit.

### New
- **Dock smart hide** (on by default): the Dock stays on screen until the window in front overlaps it, then slides away; it returns when that window moves away or when you touch the screen edge. Dashboard › Dock › Hiding.

### Testing
- A sandboxed test copy (`GLASSWORK_SANDBOX=1`) now runs alongside an installed Glasswork instead of handing over to it.

## 2.0.0 — 2026-12-13

A stability-first overhaul: one window manager owns every overlay, a watchdog protects the taskbar, and six new surfaces join the desktop.

### Reliability
- **Window lifecycle manager** (`winmgr`). Overlays (menu bar, island, Dock, widgets, wallpaper) are shown, hidden, ordered and made click-through in one place, directly through Win32, and a reconciler compares the wanted state with what Windows reports every second and repairs drift. This removes the 1.x class of bugs where an overlay vanished or stayed hidden after a hover, a fullscreen game or a settings change.
- **Crash watchdog.** A small companion process waits for Glasswork to exit. If Glasswork ends without cleaning up (crash, Task Manager), the watchdog brings the taskbar back immediately instead of at the next start.
- **No more freeze when a panel opens for the first time.** Launchpad, Notification Center, Stage Manager and the other panels are now built off the event loop when they are first opened from a shortcut or the tray; before, the first open could hang the whole app.
- Panels keep the tool-window style after they are shown, so they never appear in Alt+Tab or the taskbar.
- **Sandbox mode** (`GLASSWORK_SANDBOX=1`) for testing: Glasswork changes nothing outside its own windows and data folder.
- Settings schema v3 with migration from 1.x (adds the Launchpad tile to existing Docks). Every new value is range-checked on load.
- The installer closes a running Glasswork before upgrading and before uninstalling.

### New
- **Menu bar**: front app name, Launchpad, status items (Wi-Fi, volume, battery, Bluetooth, CPU), Spotlight, date and time. Reserves screen space as a standard AppBar (optional), removed on exit.
- **Launchpad**: every installed app in a paged grid with search, keyboard navigation, drag to arrange, folders, optional category grouping, Keep in Dock and Hide.
- **Notification Center**: date, now playing, history of Glasswork's activity, calendar, weather, and **Focus** (mutes island alerts, keeps them in the list).
- **Stage Manager**: save open windows and their positions as named groups and restore a group in one click; snap the front window to halves, quarters, thirds, center or full, with optional `Ctrl+Alt` shortcuts (off by default).
- **Liquid Glass engine**: materials (Liquid, Acrylic with grain, Mica, Solid), tint and tint strength, edge highlight and shadow depth, applied to every surface from one place.
- **Community themes**: install, export and delete theme files. A theme file can only change look-related settings.

### Improved
- **Dynamic Island**: stopwatch with laps, network page, microphone/camera-in-use and Focus dots, color, opacity, expanded width and animation style (spring, smooth, snappy).
- **Dock**: stacks (Downloads opens as a grid of its newest files), Launchpad tile, icon packs, magnification range, saved layouts.
- **Widgets**: Storage and About This PC widgets, saved layouts, card opacity.
- **Spotlight**: unit conversion (`5 km to mi`, `100 f in c`), recent files before you type, clipboard history (off by default, memory only, skips content marked private), a switch for system commands. Launchpad and recent-file results no longer list documentation links, uninstallers or settings-page URIs.
- **Extensions**: an extension that can start a program stays off until you review and allow it; the approval is tied to the file's exact contents.
- Windows 11 is reported as Windows 11 (Windows still reports itself as 10 to older APIs).

### Known limits
- Other apps' notifications need package identity; the Notification Center shows Glasswork's own activity.
- Microphone and camera dots are best effort.
- Virtual desktops cannot be switched through a public API, so Stage Manager groups work on the current desktop.

## 1.0.4
- Panels paint their own glass (Spotlight was see-through on some systems); the Dock's blur plate repairs itself; `--spotlight` opens Spotlight from the command line; the Dock's Spotlight button works.

## 1.0.3
- The Dock is clickable again; a transparent Dock no longer turns black.

## 1.0.2
- Overlays no longer vanish when the pointer hovers over widgets or the island.

## 1.0.1
- Overlays no longer get stuck hidden; the Dock hides the Windows taskbar (restored on exit).

## 1.0.0
- First release: Dynamic Island, Dock, desktop widgets, Control Center, Spotlight, animated wallpapers, themes, presets and extensions.
