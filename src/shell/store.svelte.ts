// Shared state of the environment shells (bar overlay and drawer panel).

import { call, inApp, on, wallpaperUrl, type Notice, type WmState, type Workspaces } from "../lib/api";
import { untrack } from "svelte";
import { live } from "../lib/live.svelte";
import { applyPalette, palette, type Palette } from "../lib/scheme";
import { dominantColor } from "../lib/color";

type Radios = { radios: { kind: string; on: boolean }[]; wifi: { connected: boolean; ssid: string | null; signal: number } | null };

class Shell {
  ws = $state<Workspaces>({ count: 1, current: 0, names: [""], wallpapers: [""], native: false, shown: 5, occupied: [0] });
  wm = $state<WmState>({ on: false, layout: "dwindle", ratio: 0.5, groups: [], special: { count: 0, shown: false }, focused: 0, floating: false });
  fg = $state<{ name: string; exe: string; title: string; hwnd?: number }>({ name: "Desktop", exe: "", title: "" });
  now = $state(new Date());
  radios = $state<Radios | null>(null);
  notices = $state<Notice[]>([]);
  toasts = $state<Notice[]>([]);
  seed = $state("#9bd0cc");
  pal = $state<Palette>(palette("caelestia", "#9bd0cc"));
  leaving = $state(false);
  weather = $state<any>(null);

  get env() {
    return live.settings?.shell?.environment ?? "";
  }
  get mode() {
    return live.settings?.mode;
  }

  /** Workspace indicators to draw (1-based numbers). */
  get indicators(): number[] {
    const n = Math.max(this.ws.shown, this.ws.count);
    return Array.from({ length: n }, (_, i) => i + 1);
  }

  name(i: number) {
    return this.ws.names[i]?.trim() || "";
  }

  recolor() {
    const m = this.mode;
    if (!m) return;
    const light = m.schemeLight;
    this.pal = palette(m.scheme || "dynamic", this.seed, light);
    applyPalette(document.documentElement, this.pal);
    document.documentElement.dataset.env = this.env || "classic";
    const r = document.documentElement.style;
    r.setProperty("--shell-radius", `${m.radius}px`);
    r.setProperty("--shell-bar", `${m.barSize}px`);
    r.setProperty("--shell-frame", `${m.frame ? m.frameThickness : 0}px`);
    r.setProperty("--shell-alpha", String(m.opacity));
  }

  async reseed() {
    const s = live.settings;
    if (!s) return;
    // Paint right away with the last seed; the wallpaper sample follows.
    this.recolor();
    if (!inApp) {
      this.seed = s.appearance.accent;
    } else {
      try {
        const c = await dominantColor(wallpaperUrl(Date.now()));
        const m = c.match(/rgb\((\d+) (\d+) (\d+)\)/);
        this.seed = m ? "#" + [m[1], m[2], m[3]].map((x) => (+x).toString(16).padStart(2, "0")).join("") : s.appearance.accent;
      } catch {
        this.seed = s.appearance.accent;
      }
    }
    this.recolor();
  }

  async refreshRadios() {
    try {
      this.radios = await call<Radios>("radios_get");
    } catch {}
  }

  radio(kind: string) {
    return this.radios?.radios.find((r) => r.kind === kind)?.on ?? false;
  }

  async toggleRadio(kind: string) {
    try {
      this.radios = await call<Radios>("radio_set", { kind, on: !this.radio(kind) });
    } catch {}
  }

  go(i: number) {
    this.ws = { ...this.ws, current: i };
    call("workspace_go", { index: i }).catch(() => {});
  }

  action(a: string) {
    call("shell_action", { action: a }).catch(() => {});
  }

  async init() {
    let lastKey = "";
    const sync = () => {
      const s = live.settings;
      if (!s) return;
      const key = [s.mode?.scheme, s.mode?.schemeLight, s.wallpaper.mode, s.wallpaper.staticPath, s.appearance.accent].join("|");
      if (key !== lastKey) {
        lastKey = key;
        this.reseed();
      } else this.recolor();
    };
    // Re-colour whenever the settings arrive or change.
    $effect.root(() => {
      $effect(() => {
        void live.settings;
        untrack(sync);
      });
    });
    on("wallpaper-changed", () => this.reseed());
    on<Workspaces>("workspaces", (w) => (this.ws = w));
    on<WmState>("wm", (w) => (this.wm = w));
    on<{ name: string; exe: string; title: string }>("foreground", (f) => (this.fg = f));
    on<string>("environment-leaving", () => (this.leaving = true));
    on<string>("environment", () => {
      this.leaving = false;
      this.reseed();
    });
    on<Notice>("notice-added", (n) => {
      this.notices = [n, ...this.notices].slice(0, 80);
      this.toasts = [n, ...this.toasts].slice(0, 4);
      setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== n.id)), 5000);
    });
    on<Notice[]>("notices", (l) => (this.notices = l));
    try {
      this.ws = await call<Workspaces>("workspaces_get");
    } catch {}
    try {
      this.notices = await call<Notice[]>("notices_list");
    } catch {}
    this.refreshRadios();
    setInterval(() => this.refreshRadios(), 30_000);
    const tick = () => {
      this.now = new Date();
      setTimeout(tick, 1000 - (Date.now() % 1000) + 5);
    };
    tick();
    call<any>("weather_get").then((w) => (this.weather = w)).catch(() => {});
    setInterval(() => call<any>("weather_get").then((w) => (this.weather = w)).catch(() => {}), 15 * 60_000);
  }
}

export const shell = new Shell();

export const pad = (n: number) => String(n).padStart(2, "0");
export const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
export const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/** Monday-first weeks of a month: day numbers, 0 for padding. */
export function monthGrid(y: number, m: number): number[] {
  const first = (new Date(y, m, 1).getDay() + 6) % 7;
  const days = new Date(y, m + 1, 0).getDate();
  const cells = Array.from({ length: first }, () => 0).concat(Array.from({ length: days }, (_, i) => i + 1));
  while (cells.length % 7) cells.push(0);
  return cells;
}
