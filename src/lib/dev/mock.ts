// Design-preview backend: used only when the pages are opened in a plain
// browser (no Tauri), so the UI can be reviewed without touching Windows.
// Never bundled into a code path that runs inside the app.
import defaults from "./defaults.json";

type Cb = (p: any) => void;
const listeners = new Map<string, Set<Cb>>();
let settings: any = structuredClone(defaults);

const art =
  "data:image/svg+xml;utf8," +
  encodeURIComponent(
    `<svg xmlns='http://www.w3.org/2000/svg' width='120' height='120'><defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#ff7a59'/><stop offset='.5' stop-color='#ff2d75'/><stop offset='1' stop-color='#6a2cff'/></linearGradient></defs><rect width='120' height='120' fill='url(#g)'/><circle cx='60' cy='60' r='28' fill='none' stroke='white' stroke-opacity='.5' stroke-width='6'/></svg>`,
  );

const media = {
  title: "Midnight City",
  artist: "M83",
  album: "Hurry Up, We're Dreaming",
  source: "Spotify",
  playing: true,
  position: 74,
  duration: 243,
  canNext: true,
  canPrevious: true,
  canSeek: true,
  trackKey: "x",
};

const metrics = () => ({
  cpu: 18 + Math.random() * 20,
  memUsed: 9.4e9 + Math.random() * 2e8,
  memTotal: 16.8e9,
  gpu: 12 + Math.random() * 30,
  gpuMemUsed: 3.1e9,
  netDown: 180000 + Math.random() * 2e6,
  netUp: 40000 + Math.random() * 1e5,
  netKind: "wifi",
  diskUsed: 138e9,
  diskTotal: 196e9,
  uptimeSecs: 18200,
});

const dockState = () => ({
  items: settings.dock.items.map((i: any) => ({
    id: i.id,
    running: ["explorer", "edge", "terminal"].includes(i.id),
    active: i.id === "edge",
    windows: ["explorer", "edge", "terminal"].includes(i.id) ? [{ hwnd: 1, title: `${i.label} window`, minimized: false, foreground: i.id === "edge" }] : [],
  })),
  running: [{ key: "spotify", label: "Spotify", target: "spotify.exe", exe: "spotify.exe", active: false, windows: [{ hwnd: 2, title: "Spotify", minimized: false, foreground: false }] }],
  trashFull: true,
});

const apps = ["Calculator", "Discord", "File Explorer", "Microsoft Edge", "Notepad", "Paint", "Settings", "Spotify", "Steam", "Terminal", "Visual Studio Code"].map((n) => ({
  name: n,
  id: n,
  target: `shell:AppsFolder\\${n}`,
  exe: null,
}));

const handlers: Record<string, (a: any) => any> = {
  initial_state: () => ({
    settings,
    media,
    art,
    volume: { level: 0.62, muted: false },
    battery: { present: true, percent: 76, charging: false, pluggedIn: false, saver: false, secondsLeft: 14800 },
    brightness: { level: 0.8, source: "ddc" },
    timer: { running: false, paused: false, label: "", total: 0, remaining: 0 },
    dock: dockState(),
    dark: true,
    systemAccent: "#0078d4",
  }),
  get_settings: () => settings,
  default_settings: () => structuredClone(defaults),
  save_settings: (a) => {
    settings = a.settings;
    emit("settings", settings);
    return settings;
  },
  get_dark_mode: () => true,
  get_runtime: () => ({
    version: "1.0.0",
    monitors: [{ index: 0, name: "\\\\.\\DISPLAY1", width: 1920, height: 1080, scale: 1.25 }],
    dataDir: "C:\\Users\\you\\AppData\\Roaming\\Glasswork",
    transparencyEnabled: true,
    systemDark: true,
    systemAccent: "#0078d4",
    cpu: "AMD Ryzen 5 8400F 6-Core Processor",
    gpu: "NVIDIA GeForce RTX 5060",
    cores: 12,
    launchAtLogin: false,
    brightness: { level: 0.8, source: "ddc" },
    battery: { present: false, percent: -1, charging: false, pluggedIn: true, saver: false, secondsLeft: null },
  }),
  themes_list: () => [
    { id: "tahoe", name: "Tahoe", description: "Clear Liquid Glass that follows the system theme.", swatch: ["#dfe9f5", "#0a84ff"] },
    { id: "sequoia", name: "Sequoia", description: "Frosted dark glass with warm accents.", swatch: ["#1d1f24", "#ff9f0a"] },
    { id: "graphite", name: "Graphite", description: "Neutral graphite surfaces and a quiet accent.", swatch: ["#3a3a3c", "#8e8e93"] },
    { id: "daylight", name: "Daylight", description: "Bright, airy glass for light wallpapers.", swatch: ["#ffffff", "#34c759"] },
    { id: "aurora", name: "Aurora", description: "Deep tinted glass with a violet glow.", swatch: ["#1a1033", "#bf5af2"] },
    { id: "caelestia", name: "Caelestia", description: "Frosted pastel glass, a floating pill bar with workspaces and telemetry, soft rounded cards.", swatch: ["#e8e0ff", "#b9a6ff"] },
    { id: "serpantinum", name: "Serpantinum", description: "Dark smoked glass, a segmented bar with monospace readouts, amber, violet and olive accents.", swatch: ["#141416", "#ffb238"] },
    { id: "minimal", name: "Minimal", description: "No blur, flat surfaces, fewer animations.", swatch: ["#f2f2f7", "#636366"] },
  ],
  theme_preview: (a) => ({ ...a.settings, appearance: { ...a.settings.appearance, themePreset: a.id } }),
  presets_list: () => [{ name: "Work", modified: 1765600000 }, { name: "Gaming", modified: 1765500000 }],
  extensions_list: () => [
    { file: "example.json", enabled: true, error: null, manifest: { name: "Example extension", version: "1.0", description: "Adds wiki and yt commands.", author: "", commands: [{ keyword: "wiki", title: "Search Wikipedia", target: "", args: "" }], islandModules: [] } },
  ],
  apps_list: () => apps,
  spotlight_search: (a) => {
    const q = (a.query as string).toLowerCase();
    if (!q) return [];
    const out: any[] = [];
    if (/^[\d\s+\-*/().^%]+$/.test(q) && /[+\-*/^%]/.test(q)) {
      try {
        // eslint-disable-next-line no-new-func
        out.push({ kind: "calc", title: `= ${Function(`return (${q.replace(/\^/g, "**")})`)()}`, subtitle: `${q}  ·  Enter copies the result`, icon: "glyph:calc", confirm: false, reveal: null, action: {} });
      } catch {}
    }
    apps.filter((x) => x.name.toLowerCase().includes(q)).forEach((x) => out.push({ kind: "app", title: x.name, subtitle: "Application", icon: x.target, confirm: false, reveal: null, action: {} }));
    if ("lock".startsWith(q)) out.push({ kind: "action", title: "Lock Screen", subtitle: "Lock this PC", icon: "glyph:lock", confirm: false, reveal: null, action: {} });
    out.push({ kind: "file", title: `${q}-notes.md`, subtitle: "C:\\Users\\you\\Documents  ·  4.2 KB", icon: "file", confirm: false, reveal: "x", action: {} });
    out.push({ kind: "web", title: `Search the web for \u201c${a.query}\u201d`, subtitle: "duckduckgo.com", icon: "glyph:globe", confirm: false, reveal: null, action: {} });
    return out;
  },
  radios_get: () => ({ radios: [{ kind: "wifi", name: "Wi-Fi", on: true, controllable: true }, { kind: "bluetooth", name: "Bluetooth", on: false, controllable: true }], wifi: { connected: true, ssid: "Home Network", signal: 86 } }),
  weather_get: () => ({
    configured: true,
    city: "Chișinău",
    temp: 4,
    feels: 1,
    humidity: 81,
    wind: 14,
    desc: "Partly Cloudy",
    icon: "cloud-sun",
    unit: "°C",
    high: 6,
    low: -1,
    sunrise: "07:48",
    sunset: "16:31",
    now: `${String(new Date().getHours()).padStart(2, "0")}:${String(new Date().getMinutes()).padStart(2, "0")}`,
    uv: 1,
    pressure: 1018,
    hourly: Array.from({ length: 24 }, (_, i) => ({ time: `${String((14 + i) % 24).padStart(2, "0")}:00`, temp: 4 - Math.round(i / 3), icon: i < 3 ? "cloud-sun" : i < 6 ? "cloud" : "cloud-moon", rain: i > 4 && i < 9 ? 40 : 5 })),
    daily: ["2026-12-13", "2026-12-14", "2026-12-15", "2026-12-16", "2026-12-17", "2026-12-18", "2026-12-19"].map((d, i) => ({ date: d, max: 6 - i, min: -1 - i, icon: ["cloud-sun", "rain", "cloud", "snow", "sun", "cloud", "sun"][i], desc: "", sunrise: "07:48", sunset: "16:31", rain: i === 1 ? 70 : 10 })),
  }),
  weather_geocode: () => [{ name: "Chișinău", region: "Chișinău Municipality", country: "Moldova", latitude: 47.0, longitude: 28.86 }],
  last_activity: () => null,
  focus_get: () => false,
  dock_covered: () => false,
  notices_list: () => [
    { id: 3, at: Date.now() - 60_000, kind: "download-done", source: "Downloads", icon: "download", title: "Download finished", body: "Glasswork_2.0.0_x64-setup.exe" },
    { id: 2, at: Date.now() - 900_000, kind: "track", source: "Music", icon: "music", title: "Midnight City", body: "M83" },
    { id: 1, at: Date.now() - 3_600_000, kind: "timer-done", source: "Clock", icon: "timer", title: "Timer finished", body: "Tea" },
  ],
  stage_overview: () => ({
    apps: [
      { exe: "C:\\Program Files\\Google\\Chrome\\chrome.exe", name: "Chrome", windows: [{ hwnd: 1, title: "Inbox — Mail", exe: "chrome.exe", minimized: false, foreground: true }, { hwnd: 2, title: "Docs", exe: "chrome.exe", minimized: true, foreground: false }] },
      { exe: "C:\\Code\\Code.exe", name: "Code", windows: [{ hwnd: 3, title: "Glasswork — Visual Studio Code", exe: "Code.exe", minimized: false, foreground: false }] },
    ],
    groups: [{ id: "group-1", name: "Work", windows: [{ exe: "chrome.exe", title: "", x: 0, y: 0, w: 0.5, h: 1, maximized: false }, { exe: "Code.exe", title: "", x: 0.5, y: 0, w: 0.5, h: 1, maximized: false }] }],
  }),
  dock_stack: () => Array.from({ length: 8 }, (_, i) => ({ name: `file-${i + 1}.pdf`, path: `C:\\Downloads\\file-${i + 1}.pdf`, dir: false, size: 1000 })),
  icon_pack_list: () => [],
  timer_parse: (a) => 300,
  // Widget platform (mirrors the Rust commands closely enough to design with).
  widget_add: (a) => {
    const id = `${a.kind}-${Date.now() % 100000}`;
    settings.widgets.items.push({ id, kind: a.kind, x: a.x ?? 460, y: a.y ?? 140, w: a.w ?? 220, h: a.h ?? 170, config: a.config ?? null });
    settings.widgets.recent = [a.kind, ...(settings.widgets.recent ?? []).filter((k: string) => k !== a.kind)].slice(0, 12);
    return changed();
  },
  widget_remove: (a) => {
    settings.widgets.items = settings.widgets.items.filter((w: any) => w.id !== a.id).map((w: any) => ({ ...w, stack: (w.stack ?? []).filter((m: any) => m.id !== a.id) }));
    return changed();
  },
  widget_style: (a) => (Object.assign(find(a.id) ?? {}, { style: a.style }), changed()),
  widget_hidden: (a) => (Object.assign(find(a.id) ?? {}, { hidden: a.hidden }), changed()),
  widget_stack: (a) => {
    const i = settings.widgets.items.findIndex((w: any) => w.id === a.src);
    const onto = settings.widgets.items.find((w: any) => w.id === a.onto);
    if (i < 0 || !onto) return settings;
    const [src] = settings.widgets.items.splice(i, 1);
    const members = [{ ...src, stack: [] }, ...(src.stack ?? [])];
    onto.stack = [...(onto.stack ?? []), ...members];
    onto.active = onto.stack.length - members.length + 1;
    return changed();
  },
  widget_unstack: (a) => {
    const top = settings.widgets.items.find((w: any) => w.id === a.id);
    const i = top?.stack?.findIndex((m: any) => m.id === a.member) ?? -1;
    if (i < 0) return settings;
    const [m] = top.stack.splice(i, 1);
    top.active = 0;
    settings.widgets.items.push({ ...m, x: top.x + top.w + 16, y: top.y, w: top.w, h: top.h });
    return changed();
  },
  widget_stack_active: (a) => (Object.assign(settings.widgets.items.find((w: any) => w.id === a.id) ?? {}, { active: a.index }), changed()),
  widget_favorite: (a) => {
    const f = new Set(settings.widgets.favorites ?? []);
    if (a.on) f.add(a.kind);
    else f.delete(a.kind);
    settings.widgets.favorites = [...f];
    return changed();
  },
  profile_templates: () => ["Caelestia", "Serpantinum", "Minimal", "Productivity", "Gaming", "Music", "Night", "Work"].map((name, i) => ({ name, icon: ["sparkles", "command", "leaf", "check", "gamepad", "music", "moon", "briefcase"][i], widgets: settings.widgets.items, widgetOpacity: 0.5, wallpaper: settings.wallpaper, appearance: settings.appearance, island: settings.island, dock: settings.dock, visualizer: settings.visualizer })),
  profile_save: (a) => {
    settings.profiles = [...(settings.profiles ?? []).filter((p: any) => p.name !== a.name), { name: a.name, icon: a.icon, widgets: structuredClone(settings.widgets.items), widgetOpacity: settings.widgets.opacity, wallpaper: settings.wallpaper, appearance: settings.appearance, island: settings.island, dock: settings.dock, visualizer: settings.visualizer }];
    settings.activeProfile = a.name;
    return changed();
  },
  profile_apply: (a) => ((settings.activeProfile = a.name), changed()),
  profile_delete: (a) => ((settings.profiles = settings.profiles.filter((p: any) => p.name !== a.name)), changed()),
  studio_list: () => studioList,
  studio_save: (a) => {
    const w = { ...a.widget, id: a.widget.id || a.widget.name.toLowerCase().replace(/[^a-z0-9]+/g, "-") };
    studioList = [...studioList.filter((e: any) => e.widget.id !== w.id), { widget: w, permissions: [], builtin: false }];
    emit("studio-changed", w.id);
    return w;
  },
  studio_delete: (a) => ((studioList = studioList.filter((e: any) => e.widget.id !== a.id)), emit("studio-changed", a.id)),
  gpu_sensors: () => ({ temperature: 44 + Math.random() * 6, temperatureMax: 89, fanRpm: null, fanMaxRpm: 3800, power: 34, vramTotal: 8279556096 }),
  disks_info: () => [{ index: 0, model: "Vi3000", temperature: 47, warning: 90, critical: 95 }, { index: 1, model: "UMIS RPJTJ512MEE1OWX", temperature: 42, warning: 75, critical: 85 }],
  ping_host: () => 18 + Math.round(Math.random() * 9),
  gaming_session: () => ({ active: false, game: "", started: 0, today: 4200, last: 3100, lastGame: "Counter-Strike 2" }),
  games_list: () => ["Counter-Strike 2", "Cyberpunk 2077", "Hades II", "Forza Horizon 5", "Baldur's Gate 3", "Rocket League"].map((name, i) => ({ id: `steam:${i}`, name, store: i % 3 === 2 ? "epic" : "steam", launch: "", cover: null, icon: null, installDir: "", lastPlayed: 1765600000 - i * 86400 })),
  photos_list: () => [],
  lyrics_get: () => ({ found: true, instrumental: false, plain: "", synced: [[0, "Waiting in a car"], [6000, "Waiting for a ride in the dark"], [12000, "The night city grows"], [18000, "Look and see her eyes, they glow"], [72000, "Waiting in a car"], [78000, "Waiting for the right time"]] }),
  air_quality: () => ({ configured: true, city: "Chișinău", eu: 32, us: 54, pm25: 11, pm10: 19, ozone: 48, no2: 12, grass: 0, birch: 0 }),
  desktops_get: () => mockDesks,
  desktop_switch: (a) => {
    mockDesks = { ...mockDesks, current: a.index };
    setTimeout(() => emit("desktops", mockDesks), 30);
  },
  workspaces_get: () => mockWs,
  workspace_go: (a) => {
    mockWs = { ...mockWs, current: a.index, count: Math.max(mockWs.count, a.index + 1) };
    setTimeout(() => emit("workspaces", mockWs), 20);
  },
  shell_action: (a) => {
    const [verb, arg] = String(a.action).split(" ");
    if (verb === "workspace") {
      const n = arg === "next" ? mockWs.current + 1 : arg === "prev" ? mockWs.current - 1 : +arg - 1;
      if (n >= 0 && n < 10) handlers.workspace_go({ index: n });
    }
    if (verb === "layout") {
      const L = ["dwindle", "master", "columns", "grid", "monocle"];
      mockWm = { ...mockWm, layout: L[(L.indexOf(mockWm.layout) + 1) % L.length] };
      emit("wm", mockWm);
    }
  },
  overview_data: () => ({
    workspaces: mockWs,
    monitors: [{ handle: 1, full: [0, 0, 1920, 1080], work: [0, 0, 1920, 1080], primary: true, dpiScale: 1 }],
    windows: [
      { hwnd: 11, title: "Visual Studio Code", exe: "Code.exe", app: "Visual Studio Code", frame: [58, 20, 900, 1040], minimized: false, desktop: 0, pinned: false },
      { hwnd: 12, title: "Microsoft Edge", exe: "msedge.exe", app: "Microsoft Edge", frame: [968, 20, 932, 515], minimized: false, desktop: 0, pinned: false },
      { hwnd: 13, title: "Terminal", exe: "WindowsTerminal.exe", app: "Terminal", frame: [968, 545, 932, 515], minimized: false, desktop: 0, pinned: false },
      { hwnd: 14, title: "Spotify", exe: "Spotify.exe", app: "Spotify", frame: [200, 120, 1400, 800], minimized: false, desktop: 1, pinned: false },
      { hwnd: 15, title: "Steam", exe: "steam.exe", app: "Steam", frame: [300, 150, 1200, 760], minimized: false, desktop: 2, pinned: false },
    ],
  }),
  window_thumb: () => null,
  shell_current: () => new URLSearchParams(location.search).get("drawer") ?? "",
  wallpapers_list: () => [],
  clipboard_list: () => ["git push origin main", "https://github.com/caelestia-dots/shell", "Meeting at 15:30"],
  shortcut_actions: () => [["workspace N", "Go to workspace N"], ["overview", "Workspace overview"], ["launcher", "Open the launcher"], ["togglefloating", "Float or tile the window"]],
  shortcut_defaults: () => settings.mode.binds,
  mode_set: (a) => {
    if (a.mode === "windows") {
      settings.shell.windowsMode = true;
      return changed();
    }
    return handlers.environment_set({ env: a.mode === "classic" ? "" : a.mode });
  },
  desktop_diagnostics: () => ({
    version: "dev", mode: settings.shell.windowsMode ? "windows" : settings.shell.environment || "classic",
    hook: { installed: true, enabled: true, paused: false, ownsSuper: !!settings.shell.environment, events: 5123, handled: 88, superTaps: 31, averageUs: 9.4, slowestUs: 212, reinstalls: 0, installFailures: 0, recent: [{ at: Date.now() - 2000, action: "launcher" }, { at: Date.now() - 9000, action: "workspace 2" }] },
    shortcuts: settings.mode.binds.length, taskbar: { shown: false, autohide: true, wantHidden: true, startOpen: false },
    fullscreen: false, overlays: ["shellbar"], reserved: [40, 10, 10, 10], panelReady: true, tiling: true, hiddenWindows: 0, log: "C:\\glasswork.log",
  }),
  environment_set: (a) => {
    settings.shell.windowsMode = false;
    settings.shell.environment = a.env;
    if (a.env === "caelestia") Object.assign(settings.mode, { scheme: "dynamic", barSize: 48, frame: true, frameThickness: 10, radius: 25, hideTaskbar: true, workspaceStyle: "pills" });
    if (a.env === "serpantinum") Object.assign(settings.mode, { scheme: "catppuccin-mocha", barSize: 40, barStyle: "modular", radius: 10, hideTaskbar: true, workspaceStyle: "pills", frame: false });
    if (a.env) settings.mode.wm.tiling = true;
    mockWm = { ...mockWm, on: !!a.env };
    emit("wm", mockWm);
    return changed();
  },
  wallpaper_info: () => [{ path: "C:\\Users\\you\\Pictures\\Wallpapers\\Tahoe Dawn.jpg", width: 2560, height: 1440 }],
};

let studioList: any[] = [];
let mockDesks = { count: 4, current: 0, names: ["", "", "", ""] };
let mockWs = { count: 4, current: 0, names: ["", "Media", "Games", ""], wallpapers: ["", "", "", ""], native: true, shown: 5, occupied: [3, 1, 1, 0] };
let mockWm = { on: false, layout: "dwindle", ratio: 0.5, groups: [], special: { count: 0, shown: false }, focused: 0, floating: false };
// ?env=caelestia|serpantinum previews an environment.
{
  const env = new URLSearchParams(location.search).get("env");
  if (env) setTimeout(() => handlers.environment_set({ env }), 0);
}
function find(id: string): any {
  for (const w of settings.widgets.items) {
    if (w.id === id) return w;
    const m = (w.stack ?? []).find((x: any) => x.id === id);
    if (m) return m;
  }
}
function changed() {
  emit("settings", settings);
  return settings;
}

export function emit(event: string, payload: any) {
  listeners.get(event)?.forEach((cb) => cb(payload));
}

export async function mockInvoke<T>(cmd: string, args: any = {}): Promise<T> {
  const h = handlers[cmd];
  if (h) return h(args) as T;
  if (cmd === "timer_start") {
    const st = { running: true, paused: false, label: "Timer", total: args.secs, remaining: args.secs };
    setTimeout(() => emit("timer", st), 10);
  }
  if (cmd === "widget_update" || cmd === "widget_config") {
    const it = find(args.id);
    if (it) Object.assign(it, cmd === "widget_update" ? { x: args.x, y: args.y, w: args.w, h: args.h } : { config: args.config });
    emit("settings", settings);
  }
  return undefined as T;
}

export async function mockListen(event: string, cb: Cb) {
  if (!listeners.has(event)) listeners.set(event, new Set());
  listeners.get(event)!.add(cb);
  return () => listeners.get(event)!.delete(cb);
}

export function mockIcon(target: string): string {
  let h = 0;
  for (const c of target) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  const hue = h % 360;
  const letter = (target.split(/[\\/!]/).pop() || "?").replace(/^shell:AppsFolder/, "")[0] ?? "?";
  return (
    "data:image/svg+xml;utf8," +
    encodeURIComponent(
      `<svg xmlns='http://www.w3.org/2000/svg' width='128' height='128'><defs><linearGradient id='g' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='hsl(${hue},80%,62%)'/><stop offset='1' stop-color='hsl(${(hue + 30) % 360},75%,46%)'/></linearGradient></defs><rect x='8' y='8' width='112' height='112' rx='26' fill='url(#g)'/><text x='64' y='84' font-family='Segoe UI' font-size='56' font-weight='600' fill='white' text-anchor='middle'>${letter.toUpperCase()}</text></svg>`,
    )
  );
}

// Periodic metrics so widgets animate.
setInterval(() => emit("metrics", metrics()), 1500);
setTimeout(() => emit("dock-state", dockState()), 50);
(window as any).__mock = { emit, settings: () => settings };
