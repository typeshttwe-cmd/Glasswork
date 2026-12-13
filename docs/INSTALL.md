# Installing Glasswork

## Requirements
- Windows 11 (Windows 10 21H2+ works, with flatter glass).
- Microsoft Edge WebView2 Runtime (part of Windows 11; the installer downloads it if missing).
- No administrator rights: Glasswork installs and runs per user.

## Install or upgrade
1. Download `Glasswork_2.0.0_x64-setup.exe` from the GitHub Releases page.
2. Run it. If Glasswork is already running, the installer closes it cleanly first (the taskbar comes back), then replaces the files. Settings in `%APPDATA%\Glasswork` are kept and upgraded automatically (1.x settings gain the new 2.0 sections with their defaults).
3. Glasswork starts and shows an icon in the notification area. The first run opens the dashboard.

SmartScreen may warn about an unknown publisher because the installer is not code-signed: **More info › Run anyway**.

## First steps
- **Dashboard › Dock**: "Hide the Windows taskbar" is on by default while the Dock is on.
- **Dashboard › Menu Bar**: "Reserve space" makes maximized windows stop below the menu bar. Turn it off to let the bar float.
- **Dashboard › Stage Manager**: turn on "Snap shortcuts" if you want `Ctrl+Alt` window snapping.
- **Dashboard › Spotlight**: clipboard history is off until you turn it on.

## Uninstall
Settings › Apps › Installed apps › Glasswork › Uninstall. The uninstaller runs `glasswork.exe --quit` first, which closes Glasswork and restores the taskbar. To remove your settings too, delete `%APPDATA%\Glasswork` and `%LOCALAPPDATA%\Glasswork`.

## Troubleshooting

| Problem | Fix |
| --- | --- |
| The taskbar is hidden and Glasswork is not running | Run `glasswork.exe --quit` (in the install folder, usually `%LOCALAPPDATA%\Glasswork`), or restart Explorer. Normally the watchdog already did this. |
| The taskbar stays in auto-hide mode | Settings › Personalization › Taskbar › Taskbar behaviors › "Automatically hide the taskbar". Glasswork restores your original choice on quit; if a 1.x version crashed, the original may not have been recorded. |
| Maximized windows leave a gap at the top | That's the menu bar's reserved space. Turn off Menu Bar › "Reserve space", or turn off the menu bar. |
| An extension shows a "Review…" button and stays off | It can start programs and has not been allowed yet. Press Review…, check what it runs, then Allow. Editing the file asks again. |
| Glass looks flat | Turn on Windows transparency effects (Personalization › Colors) and check Dashboard › Performance › Low power mode. |
| Something else | `%LOCALAPPDATA%\Glasswork\glasswork.log` records errors. Start with a clean profile: set `GLASSWORK_DATA_DIR` to an empty folder. |

## Command line

| Argument | Effect |
| --- | --- |
| `--autostart` | Start without opening the dashboard (used by the sign-in entry). |
| `--spotlight` | Open Spotlight (starts Glasswork if needed). |
| `--quit` | Close the running copy cleanly, or undo what a crashed copy left changed. |

| Environment variable | Effect |
| --- | --- |
| `GLASSWORK_DATA_DIR` | Use another settings folder. |
| `GLASSWORK_SANDBOX=1` | Change nothing outside Glasswork's own windows (testing). |
