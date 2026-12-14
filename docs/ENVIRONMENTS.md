# Desktop Environments

Glasswork 3 has three complete desktop shells. Pick one in **Dashboard › Desktop Environments**. From inside Caelestia or Serpantinum, the launcher's `>` commands also switch back to Glasswork Classic.

| | Glasswork Classic | Caelestia | Serpantinum |
| --- | --- | --- | --- |
| Bar | Menu bar on top, Dynamic Island | Vertical bar on the left inside a rounded screen frame | Top bar of separate modules (modular, fill or solid) |
| Launcher | Spotlight, Launchpad | Launcher grows up out of the bottom of the frame, 57 px rows, `>` commands | Launcher card under the bar, 6 rows, mono type |
| Dashboard | Dashboard window, Control Center | Drawer that slides down from the top edge: Dashboard, Media, Performance, Weather tabs | Info panel under the clock (calendar, weather, resources) and system panel (quick actions, sliders, media, notifications) |
| Notifications | Notification Center | Sidebar with quick toggles, grouped by app; toasts top right | System panel list; toasts under the bar |
| Dock | Glasswork Dock | Off | Glasswork Dock |
| Window manager | Windows' own | Tiling on, dwindle, gaps 10, focus border, round corners | Tiling on, master-stack 55 %, gaps 8, small corners |
| Colours | Glasswork themes | Material 3 palette generated from the wallpaper (or a preset) | Catppuccin-style roles (Mocha, Amethyst, Tokyo Night, Gruvbox, Nord, Rosé Pine…) |
| Win+Tab, Win+arrows | Windows' own | Glasswork overview, focus and move | Glasswork overview, focus and move |

## What each environment keeps

Switching saves the environment you leave and restores the one you open, each with its own:

- widgets (positions, sizes, stacks), wallpaper, theme and glass;
- Dock, menu bar, Dynamic Island and Control Center settings, and whether the taskbar is hidden;
- bar size and style, frame, corner radius, opacity and colour scheme;
- window manager (tiling on or off, layout, gaps, ratio, borders, corners, rules);
- workspace names, indicator count and behaviour;
- the complete shortcut table.

The settings file keeps the saved environments under `shell.saved`; the active one lives in the normal settings. **Reset this environment** returns one to its built-in defaults.

Switching never closes or moves apps. When an environment with tiling is left, its windows stay where they are, the focus border and corner style are removed, and windows parked on the special workspace come back.

## Workspaces

Workspaces are real Windows virtual desktops, so Task View, Alt+Tab and Windows' own shortcuts see the same ones.

- Glasswork talks to Explorer's virtual desktop service (`IVirtualDesktopManagerInternal`, the interface Task View uses) from a dedicated COM thread. It switches, creates, removes, renames, sets per-desktop wallpapers, moves windows and pins them to every desktop. The interface IDs are those of Windows 11 24H2 and later (build 26100+).
- If that service is not available (older or future builds, Explorer restarting), Glasswork falls back to the public `IVirtualDesktopManager` and to sending Windows' own Ctrl+Win+arrow shortcut for switching. Moving windows between desktops and creating desktops are then unavailable, and the overview says so.
- Win+1…0 go to desktops 1–10 (created when missing, if "Create missing workspaces" is on). Win+Shift+n moves the active window there and follows it, Win+Alt+n moves it and stays. Win+Ctrl+Left/Right stay Windows' own previous/next desktop, and work in every environment.
- The overview (Win+Tab in Caelestia and Serpantinum) shows every desktop with its windows, live thumbnails where the app paints off-screen (`PrintWindow`), drag and drop between desktops, rename, per-desktop wallpaper, add and remove.
- Widgets can be pinned to one workspace (right-click a widget › Edit › Style › Show on workspace).
- The last workspace is remembered and restored on the next start.

### Differences from Linux workspaces

| Hyprland / Linux shells | Glasswork on Windows |
| --- | --- |
| Each monitor has its own workspaces | A Windows virtual desktop spans every monitor; tiling is still per monitor |
| Special workspace is a hidden workspace | The special workspace minimizes its windows and shows them centred on top when toggled; they come back when Glasswork quits or crashes |
| The compositor animates windows | Glasswork moves windows with `SetWindowPos` in short eased steps; the desktop switch itself is Explorer's slide animation |
| Fullscreen hides the bar | Glasswork's fullscreen covers the monitor but keeps the window's own caption; real fullscreen apps and games make every Glasswork overlay step aside |
| Tray icons in the bar | Windows does not let other programs host tray icons; the bars show Glasswork's own status icons |
| Lock screen drawn by the shell | Only Windows may check your password, so the shells play their lock animation and then call `LockWorkStation` |
| All notifications | Windows gives other apps' notifications only to approved packaged apps; the shells show media, downloads, timers, power and Glasswork's own notifications |

## Window manager

- Layouts: **dwindle** (alternating splits), **master** (one master column and a stack), **columns**, **grid** and **monocle** (all windows full size). Inner and outer gaps, split ratio.
- Only normal, resizable top-level windows are tiled. Dialogs, tool windows, minimized and maximized windows, real fullscreen apps and windows that match a "float" rule are left alone. Default rules float `#32770` dialogs, picture-in-picture windows, Calculator and Steam's web helper.
- Rules match a program, class or title with `*` and `?` wildcards and can float, tile, ignore, pin to every workspace or send a window to workspace n when it first appears.
- Dragging a tiled window onto another swaps them; dropping it elsewhere snaps it back.
- Grouping (Win+Alt+G) stacks the active window with its neighbour in one tile; tabs above the tile switch between them (Win+Alt+Tab cycles).
- Focus border: `DWMWA_BORDER_COLOR`, corner style: `DWMWA_WINDOW_CORNER_PREFERENCE`. Both are put back when tiling stops. After a crash a window keeps its coloured border until it closes; nothing else stays changed.

## Shortcuts

Shortcuts are read by a low-level keyboard hook (`WH_KEYBOARD_LL`) because Explorer owns Win+number and Win+Tab. A combination Glasswork handles is not passed on, and the Start menu does not open after it. Ctrl+Alt+Del and Win+L always stay with Windows. Shortcuts pause while a fullscreen app or game is in front (Dashboard › Desktop Environments › "Pause shortcuts in fullscreen apps"), and are off entirely when "Global workspace shortcuts" is off.

Defaults in Caelestia and Serpantinum (Classic has only the workspace ones):

| Keys | Action |
| --- | --- |
| Win+1…0 / Win+Shift+1…0 / Win+Alt+1…0 | Go to / move window and follow / move window and stay |
| Win+Tab | Overview |
| Win+arrows / Win+Shift+arrows | Focus / swap with the neighbour |
| Win+Ctrl+Shift+Left/Right | Move the window to the previous/next workspace |
| Win+Alt+F, Enter, M, C | Float, fullscreen, maximize, center |
| Win+Alt+= / - | Grow / shrink the master area |
| Win+Alt+L | Next layout |
| Win+Alt+G, Tab | Group, next window in group |
| Win+Alt+S, Shift+S | Show special workspace, send window there |
| Win+Alt+P | Show the window on every workspace |
| Win+Alt+Q | Close the window |
| Win+Alt+Space, D, N, V, W | Launcher, dashboard, sidebar, clipboard, wallpapers |
| Win+Alt+Escape | Power menu |

Every binding can be changed, removed or added in Dashboard › Desktop Environments › Shortcuts.

## Safety

- Hiding the taskbar, reserving screen space (AppBar) and minimizing special-workspace windows are recorded in `restore.json` before they happen. Quitting, switching to Classic, the crash watchdog and the next start all put them back.
- Glasswork never replaces Explorer, patches system files or installs a compositor. Everything is undone by quitting it.
- `GLASSWORK_SANDBOX=1` turns off every change outside Glasswork's own windows: no taskbar hiding, reserved space, desktop switching or window moves between desktops, and no locking. The test setup runs Glasswork on a separate, never-shown desktop with this flag.
