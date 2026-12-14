// Live system state pushed by Rust, as Svelte reactive state. Every window
// that imports this gets the same event subscriptions.
import { call, on } from "./api";
import type { Battery, Brightness, DockState, MediaInfo, Metrics, Settings, TimerState, Volume } from "./api";

function hexToRgb(hex: string): string {
  const h = hex.replace("#", "");
  const n = parseInt(h.length === 3 ? h.split("").map((c) => c + c).join("") : h, 16);
  return `${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255}`;
}

function hexToHsl(hex: string): [number, number, number] {
  const [r, g, b] = hexToRgb(hex).split(" ").map((v) => Number(v) / 255);
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l = (max + min) / 2;
  if (max === min) return [0, 0, l];
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  const h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, s, l];
}

function hslToRgb(h: number, s: number, l: number): string {
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => Math.round(255 * (l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1))));
  return `${f(0)} ${f(8)} ${f(4)}`;
}

/** Three accent tones per style, as "r g b". Caelestia derives soft pastel
 *  tones from the accent (so it follows the Windows accent, which Windows
 *  can take from the wallpaper); Serpantinum uses its fixed amber, violet
 *  and olive, with the accent as the first. */
export function styleTones(style: string, accent: string, dark: boolean): [string, string, string] {
  if (style === "serpantinum") return [hexToRgb(accent), "166 139 255", "163 179 92"];
  const [h, s] = hexToHsl(accent);
  const sat = Math.min(0.85, Math.max(0.45, s));
  const l = dark ? 0.8 : 0.62;
  return [hslToRgb(h, sat, l), hslToRgb((h + 40) % 360, sat * 0.9, l), hslToRgb((h + 320) % 360, sat * 0.9, l)];
}

/** The Liquid Glass engine: every surface (panels, island, Dock, widgets,
 *  menu bar) reads these variables, so one setting restyles everything.
 *  Opacity never drops below what keeps text readable, and nothing relies on
 *  a blur that might not render: the page always paints its own glass. */
export function glassVars(s: Settings, dark: boolean): Record<string, string> {
  const a = s.appearance;
  const material = a.material ?? "liquid";
  const blurred = a.blur !== "off" && !s.performance.lowPower && material !== "solid";
  const base = dark ? [30, 30, 34] : [248, 248, 251];
  // Tint: mixed into the glass color.
  let rgb = base;
  if (a.tint && /^#[0-9a-f]{6}$/i.test(a.tint)) {
    const n = parseInt(a.tint.slice(1), 16);
    const tint = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
    const k = Math.min(1, Math.max(0, a.tintStrength ?? 0.25)) * (dark ? 0.55 : 0.4);
    rgb = base.map((c, i) => Math.round(c * (1 - k) + tint[i] * k));
  }
  const o = a.glassOpacity;
  // Surface opacity per material (cards/island/dock, then focused panels).
  const surface = { liquid: 0.12 + o * 0.62, acrylic: 0.3 + o * 0.55, mica: 0.62 + o * 0.33, solid: 0.97 }[material];
  const panel = blurred ? { liquid: 0.58 + o * 0.32, acrylic: 0.66 + o * 0.28, mica: 0.84 + o * 0.12, solid: 0.98 }[material] : 0.95;
  const rim = material === "solid" ? 0.15 : (a.border ?? 0.6);
  const shadow = a.shadow ?? 0.6;
  return {
    "--glass-rgb": rgb.join(" "),
    "--glass-a": String(material === "solid" ? 0.97 : surface),
    "--panel-a": String(panel),
    "--rim": String(rim),
    "--shadow-k": String(shadow),
    "--grain": material === "acrylic" ? "0.035" : "0",
  };
}

class Live {
  settings = $state<Settings | null>(null);
  media = $state<MediaInfo | null>(null);
  /** Local clock reference for interpolating the playback position. */
  mediaAt = $state(0);
  art = $state<string | null>(null);
  volume = $state<Volume | null>(null);
  brightness = $state<Brightness>(null);
  battery = $state<Battery | null>(null);
  timer = $state<TimerState | null>(null);
  timerAt = $state(0);
  metrics = $state<Metrics | null>(null);
  dock = $state<DockState | null>(null);
  systemDark = $state(true);
  systemAccent = $state<string | null>(null);
  /** Overrides used by the dashboard's live preview. */
  previewSettings = $state<Settings | null>(null);

  get effective(): Settings | null {
    return this.previewSettings ?? this.settings;
  }

  get dark(): boolean {
    const s = this.effective;
    if (!s) return this.systemDark;
    return s.appearance.theme === "dark" || (s.appearance.theme === "system" && this.systemDark);
  }

  applyTheme() {
    const s = this.effective;
    if (!s) return;
    const r = document.documentElement;
    const a = s.appearance;
    const accent = a.useSystemAccent && this.systemAccent ? this.systemAccent : a.accent;
    r.dataset.theme = this.dark ? "dark" : "light";
    r.dataset.lighting = a.dynamicLighting && !s.performance.lowPower ? "on" : "off";
    const osReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    r.dataset.motion = a.reduceMotion || osReduced ? "reduced" : "full";
    r.style.setProperty("--accent", accent);
    r.style.setProperty("--accent-rgb", hexToRgb(accent));
    r.style.setProperty("--radius", `${a.cornerRadius}px`);
    const g = glassVars(s, this.dark);
    for (const [k, v] of Object.entries(g)) r.style.setProperty(k, v);
    r.dataset.material = a.material ?? "liquid";
    r.dataset.style = a.style || "classic";
    styleTones(a.style ?? "", accent, this.dark).forEach((t, i) => r.style.setProperty(`--tone-${i + 1}-rgb`, t));
    r.style.setProperty("--refraction", String(a.material === "solid" ? 0 : a.refraction));
    r.style.setProperty("--speed", String(s.performance.lowPower ? Math.min(a.animationSpeed, 0.7) : a.animationSpeed));
    r.style.setProperty("--font-scale", String(a.fontScale));
  }

  async init() {
    const st = await call<any>("initial_state");
    this.settings = st.settings;
    this.media = st.media;
    this.mediaAt = performance.now();
    this.art = st.art;
    this.volume = st.volume;
    this.battery = st.battery;
    this.brightness = st.brightness;
    this.timer = st.timer;
    this.timerAt = performance.now();
    this.dock = st.dock;
    this.systemDark = st.dark;
    this.systemAccent = st.systemAccent;
    // `dark` from Rust is the effective theme; recover the system value.
    if (st.settings.appearance.theme !== "system") {
      this.systemDark = await call<boolean>("get_dark_mode");
    }
    this.applyTheme();
    on<Settings>("settings", (s) => {
      this.settings = s;
      this.applyTheme();
    });
    on<boolean>("dark", () => {
      call<boolean>("get_dark_mode").then((d) => {
        this.systemDark = d;
        this.applyTheme();
      });
    });
    on<MediaInfo | null>("media", (m) => {
      this.media = m;
      this.mediaAt = performance.now();
    });
    on<string | null>("media-art", (a) => (this.art = a));
    on<Volume>("volume", (v) => (this.volume = v));
    on<Brightness>("brightness", (b) => (this.brightness = b));
    on<Battery>("battery", (b) => (this.battery = b));
    on<TimerState>("timer", (t) => {
      this.timer = t;
      this.timerAt = performance.now();
    });
    on<Metrics>("metrics", (m) => (this.metrics = m));
    on<DockState>("dock-state", (d) => (this.dock = d));
    // Follow Windows light/dark changes made elsewhere.
    window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
      call<boolean>("get_dark_mode").then((d) => {
        this.systemDark = d;
        this.applyTheme();
      });
    });
  }
}

export const live = new Live();

/** Tracks the pointer over `.glass` elements for the specular highlight. */
export function installLighting() {
  let last: HTMLElement | null = null;
  window.addEventListener(
    "pointermove",
    (e) => {
      const el = (e.target as HTMLElement | null)?.closest?.(".glass") as HTMLElement | null;
      if (last && last !== el) {
        last.style.removeProperty("--mx");
        last.style.removeProperty("--my");
      }
      last = el;
      if (!el) return;
      const r = el.getBoundingClientRect();
      el.style.setProperty("--mx", `${e.clientX - r.left}px`);
      el.style.setProperty("--my", `${e.clientY - r.top}px`);
    },
    { passive: true },
  );
}
