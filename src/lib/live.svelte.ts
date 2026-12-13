// Live system state pushed by Rust, as Svelte reactive state. Every window
// that imports this gets the same event subscriptions.
import { call, on } from "./api";
import type { Battery, Brightness, DockState, MediaInfo, Metrics, Settings, TimerState, Volume } from "./api";

function hexToRgb(hex: string): string {
  const h = hex.replace("#", "");
  const n = parseInt(h.length === 3 ? h.split("").map((c) => c + c).join("") : h, 16);
  return `${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255}`;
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
    r.style.setProperty("--glass-a", String(0.12 + a.glassOpacity * 0.7));
    // Spotlight and Control Center paint their own glass: Windows' blur does
    // not always render under a WebView2 page, and text must stay readable.
    const blurred = a.blur !== "off" && !s.performance.lowPower;
    r.style.setProperty("--panel-a", String(blurred ? 0.6 + a.glassOpacity * 0.32 : 0.95));
    r.style.setProperty("--refraction", String(a.refraction));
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
