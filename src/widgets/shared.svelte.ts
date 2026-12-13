// State shared by every widget on the desktop layer: one clock tick, one
// weather fetch and one GPU sensor poll, however many widgets use them.
import { call } from "../lib/api";
import { live } from "../lib/live.svelte";

/** Wall-clock time, updated once a second (or 4x a second while asked). */
class Tick {
  now = $state(new Date());
  private fast = 0;
  private timer: number | undefined;
  constructor() {
    this.schedule();
  }
  private schedule() {
    clearTimeout(this.timer);
    const ms = this.fast > 0 ? 250 : 1000 - (Date.now() % 1000) + 5;
    this.timer = window.setTimeout(() => {
      this.now = new Date();
      this.schedule();
    }, ms);
  }
  /** For stopwatches: tick faster while the returned function is not called. */
  hurry(): () => void {
    this.fast++;
    this.schedule();
    return () => {
      this.fast--;
    };
  }
}
export const tick = new Tick();

/** Weather, fetched once for all weather widgets. */
class WeatherStore {
  data = $state<any>(null);
  air = $state<any>(null);
  error = $state("");
  private users = 0;
  private key = "";
  private timer: number | undefined;
  private wantAir = 0;

  private async load(force = false) {
    try {
      this.data = await call<any>("weather_get", { force });
      this.error = "";
    } catch (e) {
      this.error = String(e);
    }
    if (this.wantAir > 0) {
      try {
        this.air = await call<any>("air_quality");
      } catch {
        /* air quality is optional */
      }
    }
  }

  /** Call from a widget's $effect; returns the cleanup. */
  use(air = false): () => void {
    this.users++;
    if (air) this.wantAir++;
    if (this.users === 1) {
      this.load();
      this.timer = window.setInterval(() => this.load(), 15 * 60 * 1000);
      window.addEventListener("weather-refresh", this.refresh);
    } else if (air && !this.air) this.load();
    return () => {
      this.users--;
      if (air) this.wantAir--;
      if (this.users === 0) {
        clearInterval(this.timer);
        window.removeEventListener("weather-refresh", this.refresh);
      }
    };
  }
  private refresh = () => this.load(true);

  /** Reloads when the city or unit changes (called from an effect). */
  watch() {
    const w = live.settings?.weather;
    const key = w ? `${w.latitude},${w.longitude},${w.fahrenheit}` : "";
    if (key !== this.key) {
      const first = this.key === "";
      this.key = key;
      if (!first && this.users > 0) this.load(true);
    }
  }
}
export const weather = new WeatherStore();

/** GPU temperature/fan/power, polled every 3 s while any widget shows it. */
class GpuStore {
  data = $state<{ temperature: number | null; temperatureMax: number | null; fanRpm: number | null; fanMaxRpm: number | null; power: number | null; vramTotal: number | null } | null>(null);
  history = $state<number[]>([]);
  private users = 0;
  private timer: number | undefined;
  private async poll() {
    try {
      this.data = await call<any>("gpu_sensors");
      if (this.data?.temperature != null) this.history = [...this.history.slice(-59), this.data.temperature];
    } catch {
      /* not every driver answers */
    }
  }
  use(): () => void {
    if (++this.users === 1) {
      this.poll();
      this.timer = window.setInterval(() => this.poll(), 3000);
    }
    return () => {
      if (--this.users === 0) clearInterval(this.timer);
    };
  }
}
export const gpu = new GpuStore();

/** Ping results per host, shared between widgets pinging the same server. */
class PingStore {
  results = $state<Record<string, (number | null)[]>>({});
  private hosts = new Map<string, { users: number; timer: number; every: number }>();
  use(host: string, everySecs: number): () => void {
    host = host.trim() || "1.1.1.1";
    let h = this.hosts.get(host);
    if (!h) {
      const run = async () => {
        let v: number | null = null;
        try {
          v = await call<number | null>("ping_host", { host });
        } catch {
          v = null;
        }
        const prev = this.results[host] ?? [];
        this.results = { ...this.results, [host]: [...prev.slice(-59), v] };
      };
      run();
      h = { users: 0, timer: window.setInterval(run, Math.max(1, everySecs) * 1000), every: everySecs };
      this.hosts.set(host, h);
    }
    h.users++;
    return () => {
      const x = this.hosts.get(host);
      if (x && --x.users === 0) {
        clearInterval(x.timer);
        this.hosts.delete(host);
      }
    };
  }
}
export const ping = new PingStore();

/** Weather code → display, matching the Rust icon names. */
export function dayName(d: string, style: "short" | "long" = "short") {
  return new Date(d + "T12:00").toLocaleDateString(undefined, { weekday: style });
}

export const pad2 = (n: number) => String(n).padStart(2, "0");

/** h:mm (or HH:mm) for a Date in an optional IANA time zone. */
export function timeIn(d: Date, zone: string | undefined, h24: boolean, seconds = false) {
  try {
    return d.toLocaleTimeString(undefined, { timeZone: zone || undefined, hour: "numeric", minute: "2-digit", second: seconds ? "2-digit" : undefined, hour12: !h24 });
  } catch {
    return d.toLocaleTimeString();
  }
}

/** Hours, minutes, seconds of a Date in a time zone. */
export function partsIn(d: Date, zone?: string): { h: number; m: number; s: number; day: number } {
  try {
    const f = new Intl.DateTimeFormat("en-US", { timeZone: zone || undefined, hour: "numeric", minute: "numeric", second: "numeric", hourCycle: "h23", weekday: "short" });
    const p = Object.fromEntries(f.formatToParts(d).map((x) => [x.type, x.value]));
    const days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    return { h: +p.hour % 24, m: +p.minute, s: +p.second, day: days.indexOf(p.weekday) };
  } catch {
    return { h: d.getHours(), m: d.getMinutes(), s: d.getSeconds(), day: d.getDay() };
  }
}

/** A city name for an IANA zone ("America/New_York" → "New York"). */
export const zoneCity = (z: string) => (z.split("/").pop() ?? z).replace(/_/g, " ");

/** Offset of a zone from local time, as "+3h" / "−1:30". */
export function zoneOffset(d: Date, zone: string): string {
  const here = partsIn(d);
  const there = partsIn(d, zone);
  let diff = (there.h * 60 + there.m) - (here.h * 60 + here.m);
  const dd = there.day - here.day;
  if (dd === 1 || dd === -6) diff += 1440;
  if (dd === -1 || dd === 6) diff -= 1440;
  if (diff === 0) return "Same time";
  const sign = diff > 0 ? "+" : "−";
  const a = Math.abs(diff);
  return `${sign}${Math.floor(a / 60)}${a % 60 ? ":" + pad2(a % 60) : ""}h`;
}

/** A stable pseudo-random generator, for decorative scenes. */
export function rng(seed: number) {
  let s = seed >>> 0 || 1;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
}

/** Today as YYYY-MM-DD in local time (habit and goal keys). */
export function today(d = new Date()) {
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

/** Live tokens for the Text widget. */
export function tokens(text: string, now: Date): string {
  const m = live.metrics;
  const med = live.media;
  const h = now.getHours();
  const daypart = h < 5 ? "night" : h < 12 ? "morning" : h < 17 ? "afternoon" : h < 22 ? "evening" : "night";
  const map: Record<string, string> = {
    time: now.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" }),
    date: now.toLocaleDateString(undefined, { month: "long", day: "numeric" }),
    day: now.toLocaleDateString(undefined, { weekday: "long" }),
    year: String(now.getFullYear()),
    daypart,
    cpu: m ? `${Math.round(m.cpu)}%` : "–",
    mem: m && m.memTotal ? `${Math.round((m.memUsed / m.memTotal) * 100)}%` : "–",
    battery: live.battery?.present ? `${Math.round(live.battery.percent)}%` : "–",
    temp: weather.data?.temperature != null ? `${Math.round(weather.data.temperature)}°` : "–",
    city: weather.data?.city ?? "",
    track: med?.title ?? "",
    artist: med?.artist ?? "",
    user: live.settings ? "" : "",
  };
  return text.replace(/\{(\w+)\}/g, (all, k) => (k in map ? map[k] : all));
}

export type CalEvent = { date: string; time?: string; title: string; color?: string; source?: string };

/** Events from every Agenda and Month widget, plus timed reminders. */
export function allEvents(): CalEvent[] {
  const items = live.settings?.widgets.items ?? [];
  const out: CalEvent[] = [];
  const visit = (w: any) => {
    if ((w.kind === "agenda" || w.kind === "monthcal") && Array.isArray(w.config?.events)) out.push(...w.config.events);
    if (w.kind === "reminders" && Array.isArray(w.config?.items)) {
      for (const r of w.config.items) {
        if (!r.at || r.done) continue;
        const d = new Date(r.at);
        out.push({ date: today(d), time: `${pad2(d.getHours())}:${pad2(d.getMinutes())}`, title: r.text, color: "#ff9f0a", source: "reminder" });
      }
    }
  };
  for (const w of items) {
    visit(w);
    for (const m of w.stack ?? []) visit(m);
  }
  return out.sort((a, b) => (a.date + (a.time ?? "")).localeCompare(b.date + (b.time ?? "")));
}

/** Album color for the current track ("rgb(r g b)"), shared. */
class AlbumColor {
  color = $state("rgb(10 132 255)");
  constructor() {
    $effect.root(() => {
      $effect(() => {
        const a = live.art;
        if (a) import("../lib/color").then(({ dominantColor }) => dominantColor(a).then((c) => (this.color = c)));
      });
    });
  }
}
export const album = new AlbumColor();

/** Playback position now, in seconds (interpolated between updates). */
export function mediaPosition(nowPerf: number): number {
  const m = live.media;
  if (!m) return 0;
  return Math.min(m.duration || Infinity, m.position + (m.playing ? (nowPerf - live.mediaAt) / 1000 : 0));
}

export const mediaCmd = (action: string, value?: number) => call("media_command", { action, value });

/** Custom (studio) widgets, loaded once and refreshed when one changes. */
class StudioStore {
  list = $state<import("../lib/api").StudioEntry[]>([]);
  private started = false;
  load = async () => {
    try {
      this.list = await call<any[]>("studio_list");
    } catch {
      /* keep the last list */
    }
  };
  use() {
    if (this.started) return;
    this.started = true;
    this.load();
    import("../lib/api").then(({ on }) => on("studio-changed", this.load));
  }
  get(id: string) {
    this.use();
    return this.list.find((e) => e.widget.id === id);
  }
}
export const studio = new StudioStore();
