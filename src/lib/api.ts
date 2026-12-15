// Typed bridge to the Rust side. The frontend never decides anything about
// the system: it renders state pushed by Rust and calls these commands.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ThemeMode = "system" | "light" | "dark";
export type BlurLevel = "off" | "light" | "strong";
export type DockPosition = "bottom" | "left" | "right";
export type DockTheme = "glass" | "dark" | "light" | "clear" | "graphite";

export type DockItem = {
  id: string;
  label: string;
  type: "app" | "folder" | "separator" | "trash" | "launcher" | "launchpad" | "stack";
  target?: string;
  args?: string;
  path?: string;
  customIcon?: string | null;
};

export type WidgetStyle = {
  material: "" | "liquid" | "acrylic" | "mica" | "solid" | "clear";
  tint: string;
  accent: string;
  opacity: number | null;
  blur: number | null;
  radius: number | null;
  font: "" | "rounded" | "serif" | "mono" | "condensed";
  appearance: "" | "light" | "dark";
  variant: string;
  animate: boolean;
};

export type Environment = "" | "caelestia" | "serpantinum";
export type DesktopMode = "windows" | "classic" | "caelestia" | "serpantinum";
export type Diagnostics = {
  version: string;
  mode: DesktopMode;
  hook: {
    installed: boolean;
    enabled: boolean;
    paused: boolean;
    ownsSuper: boolean;
    events: number;
    handled: number;
    superTaps: number;
    averageUs: number;
    slowestUs: number;
    reinstalls: number;
    installFailures: number;
    recent: { at: number; action: string }[];
  };
  shortcuts: number;
  taskbar: { shown: boolean; autohide: boolean; wantHidden: boolean; startOpen: boolean };
  fullscreen: boolean;
  overlays: string[];
  reserved: [number, number, number, number] | null;
  panelReady: boolean;
  tiling: boolean;
  hiddenWindows: number;
  log: string;
};
export type Bind = { keys: string; action: string };
export type WindowRule = { field: "exe" | "class" | "title"; pattern: string; action: string };
export type ShellMode = {
  binds: Bind[];
  wm: {
    tiling: boolean;
    layout: "dwindle" | "master" | "columns" | "grid" | "monocle";
    gapsIn: number;
    gapsOut: number;
    ratio: number;
    borders: boolean;
    borderColor: string;
    corners: "default" | "round" | "small" | "square";
    animate: boolean;
    rules: WindowRule[];
  };
  workspaces: { names: string[]; shown: number; autoCreate: boolean; animate: boolean; follow: boolean; restoreLast: boolean };
  scheme: string;
  schemeLight: boolean;
  frame: boolean;
  frameThickness: number;
  barSize: number;
  barStyle: "modular" | "fill" | "solid";
  workspaceStyle: "pills" | "numbers" | "dots";
  radius: number;
  hideTaskbar: boolean;
  opacity: number;
};
export type Workspaces = {
  count: number;
  current: number;
  names: string[];
  wallpapers: string[];
  native: boolean;
  shown: number;
  occupied: number[];
};
export type WmState = {
  on: boolean;
  layout: string;
  ratio: number;
  groups: { rect: [number, number, number, number]; members: { hwnd: number; title: string }[] }[];
  special: { count: number; shown: boolean };
  focused: number;
  floating: boolean;
};
export type OverviewWindow = {
  hwnd: number;
  title: string;
  exe: string;
  app: string;
  frame: [number, number, number, number];
  minimized: boolean;
  desktop: number;
  pinned: boolean;
};
export type MonitorInfo = { handle: number; full: [number, number, number, number]; work: [number, number, number, number]; primary: boolean; dpiScale: number };

export type WidgetInstance = {
  id: string;
  kind: string;
  x: number;
  y: number;
  w: number;
  h: number;
  config: any;
  style?: WidgetStyle;
  hidden?: boolean;
  /** Other widgets stacked under this one. */
  stack?: WidgetInstance[];
  /** Showing face: 0 = this widget, n = stack[n-1]. */
  active?: number;
  /** Workspace (1-based) this widget shows on; 0 or missing = all. */
  workspace?: number;
};

export type VisualizerScene = "bars" | "radial" | "orbit" | "wave" | "aurora" | "nebula" | "crystal" | "matrix" | "phosphor" | "liquid" | "geometry";
export type VisualizerSettings = {
  scene: VisualizerScene;
  palette: "album" | "accent" | "sunset" | "ocean" | "mono" | "neon" | "custom";
  colors: string[];
  sensitivity: number;
  speed: number;
  smoothing: number;
  source: "system" | "mic";
  background: "transparent" | "glass" | "dark" | "album";
  glow: boolean;
  mirror: boolean;
  opacity: number;
};

export type DesktopProfile = {
  name: string;
  icon: string;
  widgets: WidgetInstance[];
  widgetOpacity: number;
  wallpaper: Settings["wallpaper"];
  appearance: Settings["appearance"];
  island: Settings["island"];
  dock: Settings["dock"];
  visualizer: VisualizerSettings;
};

export type StudioElement = {
  type: "text" | "value" | "bar" | "ring" | "graph" | "image" | "art" | "shape" | "icon";
  x: number;
  y: number;
  w: number;
  h: number;
  text: string;
  bind: string;
  color: string;
  background: string;
  size: number;
  weight: number;
  align: "left" | "center" | "right";
  shape: string;
  radius: number;
  opacity: number;
  animation: "" | "pulse" | "spin" | "float" | "glow";
};
export type StudioWidget = {
  format: number;
  id: string;
  name: string;
  description: string;
  author: string;
  version: string;
  width: number;
  height: number;
  background: string;
  font: string;
  style: string;
  elements: StudioElement[];
  community: boolean;
};
export type StudioEntry = { widget: StudioWidget; permissions: string[]; builtin: boolean };

/** One analyzed audio frame from Rust (bytes 0..255). */
export type AudioFrame = { b: number[]; w: number[]; l: number; lo: number; mid: number; hi: number; beat: boolean };

export type Material = "liquid" | "acrylic" | "mica" | "solid";
export type LaunchFolder = { id: string; name: string; apps: string[] };
export type SavedWindow = { exe: string; title: string; x: number; y: number; w: number; h: number; maximized: boolean };
export type WindowGroup = { id: string; name: string; windows: SavedWindow[] };
export type Notice = { id: number; at: number; kind: string; source: string; icon: string; title: string; body: string };
export type Snap =
  | "left" | "right" | "top" | "bottom" | "fill" | "center"
  | "topLeft" | "topRight" | "bottomLeft" | "bottomRight"
  | "leftThird" | "centerThird" | "rightThird" | "leftTwoThirds" | "rightTwoThirds";

export type CustomCommand = { keyword: string; title: string; target: string; args: string };

export type Settings = {
  version: number;
  appearance: {
    theme: ThemeMode;
    accent: string;
    useSystemAccent: boolean;
    glassOpacity: number;
    blur: BlurLevel;
    cornerRadius: number;
    dynamicLighting: boolean;
    refraction: number;
    animationSpeed: number;
    reduceMotion: boolean;
    fontScale: number;
    themePreset: string;
    material: Material;
    tint: string;
    tintStrength: number;
    shadow: number;
    border: number;
    /** Desktop style: "" (classic), "caelestia" or "serpantinum". */
    style: "" | "caelestia" | "serpantinum";
  };
  island: {
    enabled: boolean;
    monitor: number;
    style: "black" | "glass";
    width: number;
    offsetY: number;
    expandOnHover: boolean;
    activitySeconds: number;
    showMedia: boolean;
    showVolume: boolean;
    showBrightness: boolean;
    showBattery: boolean;
    showDownloads: boolean;
    showTimer: boolean;
    showNotifications: boolean;
    showSystem: boolean;
    modules: string[];
    showNetwork: boolean;
    showPrivacy: boolean;
    showFocus: boolean;
    animation: "spring" | "smooth" | "snappy";
    color: string;
    opacity: number;
    expandedWidth: number;
  };
  dock: {
    enabled: boolean;
    items: DockItem[];
    iconSize: number;
    magnification: boolean;
    magnifyScale: number;
    position: DockPosition;
    monitor: number;
    autohide: boolean;
    autohideDelayMs: number;
    smartHide: boolean;
    showIndicators: boolean;
    showRunning: boolean;
    theme: DockTheme;
    opacity: number;
    launchAnimation: "bounce" | "pulse" | "none";
    labels: boolean;
    margin: number;
    hideTaskbar: boolean;
    showRecent: boolean;
    recentCount: number;
    iconPack: string;
    magnifyRange: number;
    profiles: { name: string; items: DockItem[] }[];
  };
  widgets: {
    enabled: boolean;
    monitor: number;
    locked: boolean;
    snapToGrid: boolean;
    items: WidgetInstance[];
    profiles: { name: string; items: WidgetInstance[] }[];
    opacity: number;
    favorites: string[];
    recent: string[];
  };
  wallpaper: {
    mode: "unmanaged" | "static" | "animated";
    staticPath: string;
    animatedPath: string;
    original: string | null;
    pauseWhenCovered: boolean;
    animatedMuted: boolean;
  };
  controlCenter: { enabled: boolean; hotkey: string; tiles: string[] };
  spotlight: {
    enabled: boolean;
    hotkey: string;
    searchApps: boolean;
    searchFiles: boolean;
    fileRoots: string[];
    calculator: boolean;
    webSearchUrl: string;
    maxResults: number;
    commands: CustomCommand[];
    unitConversion: boolean;
    clipboardHistory: boolean;
    clipboardLimit: number;
    recentFiles: boolean;
    systemCommands: boolean;
  };
  weather: { city: string; latitude: number | null; longitude: number | null; fahrenheit: boolean };
  performance: { hideOnFullscreen: boolean; metricsIntervalMs: number; lowPower: boolean; gpuAcceleration: boolean };
  startup: { launchAtLogin: boolean; openDashboard: boolean; firstRunDone: boolean };
  extensions: { disabled: string[] };
  cursors: { schemeFolder: string; original: Record<string, string> | null };
  menubar: {
    enabled: boolean;
    monitor: number;
    height: number;
    reserveSpace: boolean;
    showAppName: boolean;
    showBattery: boolean;
    showWifi: boolean;
    showBluetooth: boolean;
    showVolume: boolean;
    showCpu: boolean;
    showDate: boolean;
    showSeconds: boolean;
    clock24h: boolean;
    opacity: number;
    showWorkspaces: boolean;
    showTelemetry: boolean;
  };
  launchpad: {
    enabled: boolean;
    hotkey: string;
    iconSize: number;
    columns: number;
    order: string[];
    folders: LaunchFolder[];
    hidden: string[];
    byCategory: boolean;
  };
  notifications: {
    enabled: boolean;
    hotkey: string;
    historyLimit: number;
    groupBySource: boolean;
    showCalendar: boolean;
    showWeather: boolean;
    showMedia: boolean;
    muted: string[];
  };
  stage: {
    enabled: boolean;
    hotkey: string;
    snapHotkeys: boolean;
    gap: number;
    groups: WindowGroup[];
    minimizeOthers: boolean;
  };
  visualizer: VisualizerSettings;
  profiles: DesktopProfile[];
  activeProfile: string;
  shell: {
    environment: Environment;
    /** Windows mode: the plain Windows desktop, environment kept for later. */
    windowsMode: boolean;
    modeHotkey: string;
    shortcuts: boolean;
    pauseInFullscreen: boolean;
    saved: Record<string, unknown>;
    lastWorkspace: number;
  };
  mode: ShellMode;
};

export type MediaInfo = {
  title: string;
  artist: string;
  album: string;
  source: string;
  playing: boolean;
  position: number;
  duration: number;
  canNext: boolean;
  canPrevious: boolean;
  canSeek: boolean;
  trackKey: string;
};

export type Volume = { level: number; muted: boolean };
export type Brightness = { level: number; source: "internal" | "ddc" } | null;
export type Battery = {
  present: boolean;
  percent: number;
  charging: boolean;
  pluggedIn: boolean;
  saver: boolean;
  secondsLeft: number | null;
};
export type TimerState = { running: boolean; paused: boolean; label: string; total: number; remaining: number };
export type Metrics = {
  cpu: number;
  memUsed: number;
  memTotal: number;
  gpu: number | null;
  gpuMemUsed: number | null;
  netDown: number;
  netUp: number;
  netKind: string;
  diskUsed: number;
  diskTotal: number;
  uptimeSecs: number;
};

export type DockWindow = { hwnd: number; title: string; minimized: boolean; foreground: boolean };
export type DockState = {
  items: { id: string; running: boolean; active: boolean; windows: DockWindow[] }[];
  running: { key: string; label: string; target: string; exe: string; active: boolean; windows: DockWindow[] }[];
  trashFull: boolean;
};

export type SpotlightItem = {
  kind: string;
  title: string;
  subtitle: string;
  icon: string;
  confirm: boolean;
  reveal: string | null;
  action: any;
};

export type Rect = { x: number; y: number; w: number; h: number };

/** True inside the app; false when a page is opened in a plain browser for
 *  design review, where a mock backend (never loaded in the app) is used. */
export const inApp = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const mock = inApp ? null : await import("./dev/mock");

export const call = <T = void>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
  mock ? mock.mockInvoke<T>(cmd, args) : invoke<T>(cmd, args);

export function on<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  if (mock) return mock.mockListen(event, cb) as unknown as Promise<UnlistenFn>;
  return listen<T>(event, (e) => cb(e.payload));
}

/** URL of a shell icon (file, shortcut or packaged app) rendered by Rust. */
export function iconUrl(target: string, size = 128, variant = ""): string {
  if (mock) return mock.mockIcon(target);
  return `http://gw.localhost/icon?t=${encodeURIComponent(target)}&s=${size}${variant ? `&v=${variant}` : ""}`;
}

/** URL of a user-chosen image file (custom icons). */
export function imageUrl(path: string): string {
  return `http://gw.localhost/img?p=${encodeURIComponent(path)}`;
}

export const wallpaperUrl = (bust = 0) => `http://gw.localhost/wall?b=${bust}`;

export const setHitRegions = (regions: Rect[]) => call("set_hit_regions", { regions });

/** Virtual desktops, for the workspace indicator. */
export type Desktops = { count: number; current: number; names: string[] };
