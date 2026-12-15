# Testing Glasswork

Glasswork changes the desktop a person is using, so it is tested in layers, from pure logic to the real app on an isolated desktop, without touching the tester's own session.

## 1. Automated

```powershell
cd src-tauri
cargo test --workspace    # core logic, Win32 helpers, Stage Manager geometry, notification history
cargo clippy --workspace
cd ..
npm run check             # Svelte + TypeScript
```

Covered by unit tests: settings defaults, migration (v1 → v3 taskbar default, v2 → v3 Launchpad tile) and sanitizing; the atomic store and backups; presets; themes and theme files (look-only whitelist, export round trip); calculator; unit conversion; duration parsing; fuzzy matching; extension manifests, program detection and approval fingerprints; Stage Manager snap rectangles (halves, quarters, thirds, center, DWM frame compensation); notification history.

## 2. UI in a browser

`npm run dev` serves every page at `http://localhost:5288/<page>.html` with a mock backend (`src/lib/dev/mock.ts`). `window.__mock.emit(event, payload)` pushes events (media, volume, timers, privacy) and `window.__mock.settings()` edits settings live. Used for layout, theming and interaction checks of the menu bar, island, Dock, widgets, Launchpad, Notification Center, Stage Manager, Spotlight and dashboard.

## 3. The real app, isolated

Run the debug build on a **separate, never-shown Win32 desktop** with a throwaway profile and sandbox mode:

- `GLASSWORK_DATA_DIR` points at an empty scratch folder, so the real settings and journal are untouched.
- `GLASSWORK_SANDBOX=1` turns off every change outside Glasswork's own windows: taskbar, AppBar reservation, startup entry, wallpaper, cursors, global shortcuts and the watchdog.
- The process starts on its own desktop (`CreateDesktop("GWTest")` + `CreateProcess` with `lpDesktop = "WinSta0\GWTest"`), so its windows never cover the tester's screen and the mouse and keyboard are never used.
- Pages are driven through the WebView2 DevTools protocol (debug builds listen on port 9333): call commands with `window.__TAURI_INTERNALS__.invoke`, read the DOM, take screenshots.
- Window state is read with `EnumDesktopWindows` on the test desktop: visibility, rectangles, extended styles.
- The run ends with `glasswork.exe --quit`, sent on the same desktop.

### Super key, modes and tiling (3.1)

These need the real keyboard, taskbar and work area, so they run on the tester's own desktop with a throwaway profile: `GLASSWORK_DATA_DIR` and `GLASSWORK_SIDE_BY_SIDE=1` (runs next to an installed copy and leaves the startup entry alone). Keys are sent with `keybd_event`; `desktop_diagnostics`, the window in front and window rectangles are read back. Always check that each mode change really happened before comparing anything.

| Area | Result (debug build, one monitor) |
| --- | --- |
| Super key | Open and close, 10 fast taps = 10 actions, a long hold is one action, Win+R and Alt+Tab unchanged, typing unchanged, no stuck modifier, also with another Tauri app's window in front. |
| Modes | 15 switches through every mode, three at once, the hotkey, 25 quick switches: one bar, hook, taskbar and edges as expected, every window back in its place. |
| Windows | Focus, swap, split, fullscreen, float, Win+drag and right-drag, special workspace, workspaces, picture-in-picture, close. |
| Ending | Quit from Caelestia: windows back, journal empty. Process killed: the watchdog brings hidden windows back. |
| Cost | Hook about 0.09 ms per key on average, 0.27 ms at most; under 1 % of one core when idle. |

Not covered: a program running as administrator in front, an Explorer restart, several monitors.

### Checked this way for 2.2
| Area | Result |
| --- | --- |
| Original | On a fresh profile, the first `profile_apply` (Caelestia) saved the old desktop as Original; switching back restored the classic style and its widgets. |
| Spotlight | "serpantinum" found the ready-made profile; running it switched style, widgets and the 3-color visualizer palette. |
| Bars | The menu bar window became 44 px (Caelestia) and 36 px (Serpantinum); the frosted wallpaper copy loaded; JetBrains Mono applied to the telemetry; live CPU/RAM/GPU readings and the equalizer followed the music playing. |
| Workspaces | `desktops_get` reads one desktop on the test desktop; switching is refused in sandbox mode. Registry GUID decoding is unit tested. |

### Checked this way for 2.1
| Area | Result |
| --- | --- |
| Sensors | `gpu_sensors` read the real GPU (temperature, limit, power, VRAM); `disks_info` both NVMe drives' model and temperature; `ping_host` 4–5 ms. No admin rights. |
| Games | `games_list` found the installed Steam games with their covers. |
| Stacks | `widget_add` ×2 → `widget_stack` → member styled with `widget_style` → `widget_unstack` returns it to the desktop. Drag-onto-stack, face switching and the inspector were also checked in the browser preview. |
| Profiles | `profile_save` → `profile_apply` Gaming template → back to the saved profile restores all widgets. Every kind the templates use exists in the registry. |
| Studio | Saving a valid widget works; remote images, `..` paths, non-image files and bad colors are refused. |
| Audio | With a visualizer on screen, spectrum frames arrive every 33 ms from the loopback capture; no error. |

### Checked this way for 2.0
| Area | Result |
| --- | --- |
| Startup | Menu bar, island, Dock, Dock plate, widgets and dashboard created; overlays topmost, no-activate, layered. |
| Menu bar | Renders front app, status items, date and time at 30 px. |
| Launchpad | Built on first open (this found and fixed the first-open freeze), full app grid paged with dots, tool window while visible. |
| Notification Center | Date, now playing (live from the system), calendar; Focus on → timer finish recorded in history → Focus off. |
| Stage Manager | Opens; window list empty on the test desktop (no other apps run there). Snap geometry is covered by unit tests. |
| Dock › Spotlight button | Opens Spotlight focused, with recent files. |
| Spotlight | Units (`5 km to mi` = 3.1069 mi, `100 f in c` = 37.7778 °C), math (`2^10` = 1,024). |
| Settings apply | Menu bar off/on round trip; windows return. |
| Quit | `--quit` exits, no processes left, journal empty. |
| Desktop Environments (3.0) | Classic → Caelestia → Serpantinum → Classic → Caelestia: Caelestia's own bar size and gaps come back, Classic's Dock, menu bar, island and widgets come back, `shell.saved` holds the others. Both bars render with live media, metrics and wallpaper colours. |
| Tiling (3.0) | Three test windows on the test desktop: dwindle, master, columns and grid placements checked; float centres a window; special workspace minimizes and restores it centred. |
| Crash recovery (3.0) | Window sent to the special workspace, app ended with `taskkill /F`, `glasswork --watchdog <pid>` restored the window and emptied `hiddenWindows`. A clean quit does the same. |
| Workspaces (3.0) | Native virtual desktop service found on build 26200 (read-only test `vdesk::native_read`). In sandbox mode switching and moving between desktops are refused, so the user's desktops are never touched. |

## 4. Manual checks before a release (on a test account)

These change the real desktop, so they belong on a separate Windows user account or a virtual machine:

1. Dock with "Hide the Windows taskbar": the taskbar hides; Quit brings it back with the original auto-hide choice.
2. End `glasswork.exe` in Task Manager: the watchdog shows the taskbar within a second.
3. Menu bar "Reserve space": maximized windows stop below it; Quit releases the space.
4. Fullscreen game or video: overlays step aside and come back.
5. Two monitors with different scaling: Dock, island and menu bar on the chosen display at the right size.
6. Install over 1.0.4, then uninstall: settings migrate, the taskbar is restored, the startup entry is removed.
7. Caelestia and Serpantinum: Win+1…4 switch desktops, Win+Shift+2 moves the active window and follows, Win+Tab opens the overview and dragging a window there moves it. Win+arrows move the focus between tiles.
8. A fullscreen game with an environment active: shortcuts pause except changing workspace (Win+2 leaves the game, Win+1 returns to it), the bar steps aside and is there on the other workspace, nothing is re-tiled.
9. Two monitors: each monitor tiles on its own; the bar sits on the chosen display.
10. Switch back to Classic, then quit: the taskbar returns, the reserved edges are released, window borders and corners are back to Windows' defaults.
