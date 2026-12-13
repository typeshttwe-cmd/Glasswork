# Glasswork — research and roadmap

This document records what Glasswork learned from comparable products and from the Windows platform, which decisions followed, and what is planned next. It is written for contributors; user documentation lives in the README.

## 1. Reference products

| Product | What it does best | What Glasswork takes from it | What Glasswork avoids |
| --- | --- | --- | --- |
| **macOS Tahoe / Sequoia** | One coherent material (Liquid Glass) across menu bar, Dock, Control Center, widgets and Spotlight; restrained motion; spring physics; content-first layouts. | A single theme engine every surface reads from; springy but short animations; translucent surfaces whose tint follows the content behind them. | Imitating Apple artwork, icons or trademarks. Glasswork draws its own icons and uses its own names. |
| **Familiar (@familiar.app.mx)** | The reference video shows a full macOS-style Windows desktop: island, dock, widgets and menu bar that read as one system rather than separate gadgets. | Treat the desktop as one experience: shared theme, shared state, consistent hover and press behaviour. The video itself could not be fetched for analysis (TikTok blocks automated access), so details follow macOS conventions instead. | — |
| **Raycast** | Speed. Keyboard-first command palette, extensions with a typed manifest, clipboard history, calculator and unit conversion inline. | Spotlight 2.0: grouped results, inline answers (math, units, time), clipboard history, actions per result, manifest-based extensions. | Running arbitrary third-party code inside the launcher process. |
| **Flow Launcher / PowerToys Run** | Plugin keywords (`gh query`), Windows Settings search, program indexing including Store apps. | Keyword commands, Settings deep links (`ms-settings:`), AppsFolder enumeration for packaged apps. | .NET/Python plugin hosts (out of scope: Rust only). |
| **MyDockFinder** | The most complete macOS imitation on Windows: dock + menu bar + Launchpad, hides the taskbar. | Menu bar as a real AppBar, Launchpad as a fullscreen overlay, taskbar hiding with restore. | Patching Explorer, injecting into other processes. |
| **Nexus Dock** | Mature dock: stacks, docklets, running indicators, multiple docks. | Folder stacks and a Downloads stack, recent apps. | Skin formats that require bitmap art per state. |
| **Rainmeter** | Endless widget flexibility through text skins. | Widgets as data-driven cards with a manifest for custom widgets (declarative, no scripting). | A scripting language with file and shell access. |
| **RoundedTB** | Reshapes the taskbar using only window regions; everything reversible. | Principle: only reversible, documented Win32 calls; restore on exit and after crashes. | — |
| **Stage Manager (macOS)** | Groups of windows, one group on stage at a time, recent groups on the side. | Window groups: save a set of windows and their positions, switch between groups (minimize the rest, restore the group). | Hooking window creation in other processes. |

Other open-source projects consulted for technique: `tauri-apps/window-vibrancy` (acrylic and mica on transparent Tauri windows), community Dynamic Island clones for Windows (pill morphing, media sessions), and the Win32 AppBar samples.

## 2. Platform facts verified

| Need | API | Verified | Notes |
| --- | --- | --- | --- |
| Now playing, media control | `GlobalSystemMediaTransportControlsSessionManager` (WinRT) | Yes, in use since 1.0 | Works unpackaged. |
| Volume, mute | Core Audio `IAudioEndpointVolume` | Yes | Also notifications on change. |
| Brightness | WMI `WmiMonitorBrightnessMethods` (laptop panels), DDC/CI via `dxva2` (external monitors) | Yes | DDC/CI needs the monitor's setting enabled. |
| Wi-Fi / Bluetooth on/off | `Windows.Devices.Radios` | Yes | Requires user consent once. |
| Battery | `GetSystemPowerStatus` | Yes | |
| CPU, GPU, memory, network | PDH counters, `GlobalMemoryStatusEx`, `GetIfTable2` | Yes | GPU via PDH "GPU Engine" counters. |
| Disk usage | `GetDiskFreeSpaceExW` | Yes | No polling needed beyond a slow interval. |
| Fullscreen detection | `SHQueryUserNotificationState` + foreground window bounds | Yes | Exclusive fullscreen reports `QUNS_RUNNING_D3D_FULL_SCREEN`. |
| Reserve screen space for a menu bar | `SHAppBarMessage(ABM_NEW / ABM_SETPOS)` | Documented | Maximized windows stop below it. Must `ABM_REMOVE` on exit; Explorer cleans up after a crashed AppBar owner. |
| Hide taskbar | `ABM_SETSTATE` auto-hide + hiding `Shell_TrayWnd` | Yes | Restored on exit, by the watchdog after a crash, and by the uninstaller. |
| Acrylic behind WebView2 | `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)` (Win 11 22H2+), Tauri `set_effects` | Documented by window-vibrancy | The older `SetWindowCompositionAttribute` tint does **not** render under a WebView2 page (seen in 1.0.x: Spotlight was see-through). Surfaces therefore paint their own tint and use the system backdrop only for blur. |
| Blur for non-WebView surfaces | `SetWindowCompositionAttribute` accent on a plain GDI window ("plate") | Yes | Used for the Dock plate. |
| Other apps' notifications | `UserNotificationListener` | **Not available** | Requires package identity (MSIX or sparse package) and user consent. Glasswork is installed unpackaged, so the Notification Center shows Glasswork's own activity (media, timers, downloads, power, system) instead. A sparse package is on the roadmap. |
| Microphone / camera in use | `HKCU\...\CapabilityAccessManager\ConsentStore\{microphone,webcam}` — an entry whose `LastUsedTimeStop` is 0 is in use | Community-documented; not verifiable on the development machine (it has no recorded use) | Read-only, polled every 2 s; shown as best-effort and can be turned off. |
| Clipboard history | `AddClipboardFormatListener` + own history | Standard Win32 | Off by default. Skips content marked `ExcludeClipboardContentFromMonitorProcessing` (password managers) and never writes it to disk. |
| Window layouts | `EnumWindows`, `SetWindowPlacement`, `SetWindowPos` | Yes | Only top-level, visible, non-tool windows; never elevated windows (UIPI blocks it anyway). |
| Virtual desktops | `IVirtualDesktopManager` | Partial | The public interface can only query and move own windows; switching desktops is undocumented, so "workspaces" are window groups instead. |

## 3. Root causes found in 1.0.x and the architecture that follows

1. **Two sources of truth for visibility.** Tao tracks a `VISIBLE` flag; Glasswork showed windows with `ShowWindow(SW_SHOWNOACTIVATE)`. Any later Tao call that re-applies window flags (click-through, always-on-top) hid the window again. *Rule:* overlay windows are shown, hidden, made click-through and z-ordered only through `winmgr`, which calls Win32 directly and never Tao's flag setters after creation.
2. **Queued versus immediate operations.** A queued hide could run after an immediate show. *Rule:* all overlay state changes are immediate Win32 calls; the manager holds the desired state and a reconciler compares it with what Windows reports, correcting drift.
3. **Layered + transparent click-through.** A layered WebView2 window has an empty redirection surface, so it never receives clicks. *Rule:* click-through toggles `WS_EX_LAYERED | WS_EX_TRANSPARENT` together.
4. **DWM tint under WebView2.** Accent tint is invisible under a WebView2 page. *Rule:* pages paint their own glass; DWM provides only blur.
5. **Crash safety.** A crash left the taskbar hidden until the next start. *Rule:* a watchdog process restores the taskbar the moment Glasswork exits without cleaning up.

## 4. Roadmap

**2.0 (this release)** — stability first. Shipped:
- Window manager with desired-state reconciliation, z-order bands and focus rules; crash watchdog; sandbox mode for isolated testing.
- Liquid Glass engine (materials, tint, edge, shadow) shared by every surface.
- Menu bar (AppBar), Launchpad, Notification Center with Focus, Stage Manager window groups and snapping.
- Island 2.0 (stopwatch, network, mic/camera, Focus, color, width, animation), Dock 2.0 (stacks, Launchpad tile, icon packs, layouts), Widgets 2.0 (Storage, About This PC, layouts, opacity), Spotlight 2.0 (units, clipboard history, recent files).
- Extension approval pinned to file contents; community theme files limited to look-related settings.

Planned in the 2.0 research but moved to later, to keep this release stable:
- Recent apps in the Dock (the setting exists but is not shown yet).
- Extension manifest v2 (widgets, Dock items, menu bar items from extensions). 2.0 extensions provide Spotlight commands and island modules.
- Per-widget tint.

**Later:**
- The items moved from 2.0 above.
- Sparse package identity to read other apps' notifications (with consent).
- Per-monitor Docks and menu bars.
- Signed community theme gallery.
- Optional WebAssembly sandbox for extension logic.
