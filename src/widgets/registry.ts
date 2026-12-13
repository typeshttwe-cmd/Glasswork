// The widget library: every widget kind, how it appears in the gallery,
// which sizes it supports, its options and what data it reads. The desktop
// layer, the gallery and the inspector are all driven by this list.
import type { Component } from "svelte";

export type SizeKey = "s" | "m" | "l" | "xl";
export const SIZES: Record<SizeKey, [number, number]> = {
  s: [170, 170],
  m: [356, 170],
  l: [356, 356],
  xl: [728, 356],
};
export const SIZE_LABEL: Record<SizeKey, string> = { s: "Small", m: "Medium", l: "Large", xl: "Extra Large" };

export type Category = "time" | "music" | "system" | "weather" | "productivity" | "personal" | "gaming" | "creative";
export const CATEGORIES: { id: Category; name: string; icon: string }[] = [
  { id: "time", name: "Time & Date", icon: "clock" },
  { id: "music", name: "Music", icon: "music" },
  { id: "system", name: "System", icon: "cpu" },
  { id: "weather", name: "Weather", icon: "cloud" },
  { id: "productivity", name: "Productivity", icon: "check" },
  { id: "personal", name: "Personalization", icon: "palette" },
  { id: "gaming", name: "Gaming", icon: "gamepad" },
  { id: "creative", name: "Creative", icon: "sparkles" },
];

/** What a widget reads, shown in the gallery like app permissions. */
export type Access = "system" | "music" | "playback" | "audio" | "weather" | "network" | "files" | "games" | "battery" | "online";
export const ACCESS_LABEL: Record<Access, string> = {
  system: "System sensors",
  music: "Now playing",
  playback: "Playback controls",
  audio: "Sound (analyzed, never recorded)",
  weather: "Weather for your city",
  network: "Network",
  files: "A folder you choose",
  games: "Installed games",
  battery: "Battery",
  online: "Looks things up online",
};

export type Option =
  | { key: string; label: string; type: "toggle"; default: boolean; help?: string }
  | { key: string; label: string; type: "select"; default: string; choices: [string, string][]; help?: string }
  | { key: string; label: string; type: "text"; default: string; placeholder?: string; help?: string }
  | { key: string; label: string; type: "textarea"; default: string; placeholder?: string; help?: string }
  | { key: string; label: string; type: "number"; default: number; min: number; max: number; step?: number; unit?: string; help?: string }
  | { key: string; label: string; type: "color"; default: string; help?: string }
  | { key: string; label: string; type: "folder"; default: string; help?: string }
  | { key: string; label: string; type: "datetime"; default: string; help?: string }
  | { key: string; label: string; type: "zones"; default: string[]; help?: string };

export type WidgetDef = {
  /** Gallery id; usually the kind, or kind:preset for preset entries. */
  id: string;
  kind: string;
  name: string;
  desc: string;
  icon: string;
  categories: Category[];
  sizes: SizeKey[];
  size: SizeKey;
  /** Smallest box when resizing freely. */
  min: [number, number];
  /** Visual styles (WidgetStyle.variant). */
  variants?: [string, string][];
  options?: Option[];
  /** Config the gallery entry starts with. */
  preset?: Record<string, any>;
  access?: Access[];
  /** Honest notes on what is not possible. */
  limits?: string;
  /** Interactive: clicks reach the widget (dragging uses the edges). */
  interactive?: boolean;
};

const ZONES_DEFAULT = ["America/New_York", "Europe/London", "Asia/Tokyo"];

const scene = (id: string, name: string, desc: string, sizes: SizeKey[] = ["m", "l", "xl"]): WidgetDef => ({
  id: `visualizer:${id}`,
  kind: "visualizer",
  name,
  desc,
  icon: "activity",
  categories: ["music", "creative"],
  sizes,
  size: sizes.includes("m") ? "m" : sizes[0],
  min: [150, 110],
  preset: { scene: id },
  access: ["audio"],
});

export const WIDGETS: WidgetDef[] = [
  // ---------------------------------------------------------- time & date
  {
    id: "clock", kind: "clock", name: "Clock", desc: "Analog or digital time with your choice of face.", icon: "clock",
    categories: ["time", "creative"], sizes: ["s", "m", "l"], size: "s", min: [120, 120],
    variants: [["", "Classic"], ["minimal", "Minimal"], ["numerals", "Numerals"], ["orbit", "Orbit"], ["neon", "Neon"]],
    options: [
      { key: "digital", label: "Digital", type: "toggle", default: false },
      { key: "h24", label: "24-hour time", type: "toggle", default: false },
      { key: "seconds", label: "Second hand", type: "toggle", default: true },
    ],
  },
  {
    id: "flipclock", kind: "flipclock", name: "Flip Clock", desc: "Split-flap digits that flip as time passes.", icon: "layers",
    categories: ["time", "creative"], sizes: ["s", "m", "l"], size: "m", min: [150, 100],
    options: [
      { key: "h24", label: "24-hour time", type: "toggle", default: false },
      { key: "seconds", label: "Show seconds", type: "toggle", default: false },
    ],
  },
  {
    id: "worldclock", kind: "worldclock", name: "World Clock", desc: "Several time zones at a glance, with day and night.", icon: "globe",
    categories: ["time", "productivity"], sizes: ["s", "m", "l"], size: "m", min: [150, 120],
    options: [
      { key: "zones", label: "Cities", type: "zones", default: ZONES_DEFAULT },
      { key: "h24", label: "24-hour time", type: "toggle", default: false },
      { key: "analog", label: "Analog faces", type: "toggle", default: true },
    ],
  },
  {
    id: "calendar", kind: "calendar", name: "Calendar", desc: "Today's date and the month.", icon: "calendar",
    categories: ["time"], sizes: ["s", "m"], size: "s", min: [130, 130],
  },
  {
    id: "monthcal", kind: "monthcal", name: "Month", desc: "A full month with week numbers and your events.", icon: "calendar",
    categories: ["time", "productivity"], sizes: ["l", "m", "xl"], size: "l", min: [220, 200], interactive: true,
    options: [
      { key: "weekNumbers", label: "Week numbers", type: "toggle", default: true },
      { key: "mondayFirst", label: "Week starts on Monday", type: "toggle", default: true },
    ],
  },
  {
    id: "agenda", kind: "agenda", name: "Agenda", desc: "This week's events and due reminders, day by day.", icon: "list",
    categories: ["time", "productivity"], sizes: ["l", "m", "xl"], size: "l", min: [200, 160], interactive: true,
    limits: "Windows does not let unpackaged apps read your Outlook or Windows calendar, so events are the ones you add here (and your Reminders).",
  },
  {
    id: "countdown", kind: "countdown", name: "Countdown", desc: "Days, hours and minutes until a moment that matters.", icon: "hourglass",
    categories: ["time", "productivity"], sizes: ["s", "m"], size: "s", min: [130, 110],
    options: [
      { key: "title", label: "Title", type: "text", default: "New Year", placeholder: "Vacation" },
      { key: "at", label: "Date and time", type: "datetime", default: "" },
      { key: "color", label: "Color", type: "color", default: "#ff375f" },
    ],
  },
  {
    id: "stopwatch", kind: "stopwatch", name: "Stopwatch", desc: "Start, lap and reset; keeps running across restarts.", icon: "timer",
    categories: ["time", "productivity"], sizes: ["s", "m", "l"], size: "s", min: [140, 120], interactive: true,
  },
  {
    id: "pomodoro", kind: "pomodoro", name: "Focus Timer", desc: "Pomodoro cycles that turn on Focus while you work.", icon: "target",
    categories: ["time", "productivity"], sizes: ["s", "m"], size: "s", min: [140, 130], interactive: true,
    options: [
      { key: "work", label: "Focus length", type: "number", default: 25, min: 5, max: 120, unit: "min" },
      { key: "short", label: "Short break", type: "number", default: 5, min: 1, max: 30, unit: "min" },
      { key: "long", label: "Long break", type: "number", default: 15, min: 5, max: 60, unit: "min" },
      { key: "rounds", label: "Rounds before a long break", type: "number", default: 4, min: 2, max: 8 },
      { key: "focus", label: "Turn on Focus while working", type: "toggle", default: true },
    ],
  },

  // ---------------------------------------------------------------- music
  {
    id: "media", kind: "media", name: "Now Playing", desc: "Track, artist and controls for whatever is playing.", icon: "music",
    categories: ["music"], sizes: ["m", "s", "l"], size: "m", min: [150, 110], access: ["music", "playback"], interactive: true,
  },
  {
    id: "player", kind: "player", name: "Music Player", desc: "Album art, seek bar and every control, colored by the album.", icon: "disc",
    categories: ["music"], sizes: ["m", "l", "s"], size: "m", min: [160, 140], access: ["music", "playback"], interactive: true,
    variants: [["", "Glass"], ["vinyl", "Vinyl"], ["minimal", "Minimal"]],
    limits: "Works with any app that shows media controls in Windows: Spotify, browsers, Apple Music, Media Player and more. Liking songs or playlists needs the service's own app.",
  },
  {
    id: "artwork", kind: "artwork", name: "Album Art", desc: "The current album cover, edge to edge.", icon: "image",
    categories: ["music", "personal"], sizes: ["s", "l"], size: "s", min: [110, 110], access: ["music"],
    options: [{ key: "caption", label: "Show title", type: "toggle", default: true }],
  },
  {
    id: "lyrics", kind: "lyrics", name: "Lyrics", desc: "Time-synced lyrics that follow the song.", icon: "quote",
    categories: ["music"], sizes: ["l", "m", "xl"], size: "l", min: [180, 120], access: ["music", "online"],
    options: [{ key: "online", label: "Look up lyrics online (sends artist and title to lrclib.net)", type: "toggle", default: false }],
    limits: "Windows does not share lyrics, so they come from LRCLIB, a free community library; only when you turn it on.",
  },
  {
    id: "visualizer", kind: "visualizer", name: "Visualizer", desc: "Sound you hear, drawn live in eleven scenes.", icon: "activity",
    categories: ["music", "creative"], sizes: ["m", "l", "xl", "s"], size: "m", min: [150, 110], access: ["audio"],
    options: [
      { key: "scene", label: "Scene", type: "select", default: "", choices: [["", "Default (Visualizer Studio)"], ["bars", "Spectrum"], ["radial", "Halo"], ["orbit", "Orbit"], ["wave", "Waveform"], ["aurora", "Aurora"], ["nebula", "Nebula"], ["crystal", "Crystal"], ["matrix", "Dot Matrix"], ["phosphor", "Phosphor"], ["liquid", "Liquid"], ["geometry", "Geometry"]] },
      { key: "palette", label: "Colors", type: "select", default: "", choices: [["", "Default"], ["album", "Album"], ["accent", "Accent"], ["sunset", "Sunset"], ["ocean", "Ocean"], ["neon", "Neon"], ["mono", "Mono"]] },
    ],
  },
  scene("bars", "Spectrum", "Frequency bars that rise with the music."),
  scene("radial", "Halo", "A circular spectrum around the album cover.", ["l", "m", "xl", "s"]),
  scene("wave", "Waveform", "The sound wave itself, drawn as light."),
  scene("orbit", "Orbit", "Particles circling the beat.", ["l", "m", "xl", "s"]),
  scene("aurora", "Aurora", "Northern lights that breathe with the bass."),
  scene("matrix", "Dot Matrix", "A grid of lights, like an old stereo."),
  {
    id: "scene", kind: "scene", name: "Music Scene", desc: "Album art, track and a visualizer together.", icon: "sparkles",
    categories: ["music", "creative"], sizes: ["xl", "l", "m"], size: "xl", min: [260, 160], access: ["music", "audio", "playback"], interactive: true,
    options: [{ key: "scene", label: "Scene", type: "select", default: "aurora", choices: [["bars", "Spectrum"], ["radial", "Halo"], ["orbit", "Orbit"], ["wave", "Waveform"], ["aurora", "Aurora"], ["nebula", "Nebula"], ["crystal", "Crystal"], ["matrix", "Dot Matrix"], ["phosphor", "Phosphor"], ["liquid", "Liquid"], ["geometry", "Geometry"]] }],
  },
  {
    id: "audioart", kind: "audioart", name: "Pulse Art", desc: "The album cover breathing and glowing with the beat.", icon: "heart",
    categories: ["music", "creative"], sizes: ["s", "l"], size: "s", min: [120, 120], access: ["music", "audio"],
  },

  // --------------------------------------------------------------- system
  {
    id: "system", kind: "system", name: "System", desc: "CPU, GPU, memory and network together.", icon: "gauge",
    categories: ["system", "gaming"], sizes: ["m", "l"], size: "m", min: [200, 140], access: ["system"],
    options: [{ key: "graph", label: "History graphs", type: "toggle", default: true }],
  },
  {
    id: "cpu", kind: "cpu", name: "CPU", desc: "Processor load with a live history.", icon: "cpu",
    categories: ["system", "gaming"], sizes: ["s", "m"], size: "s", min: [130, 130], access: ["system"],
    options: [{ key: "graph", label: "History graph", type: "toggle", default: true }],
  },
  {
    id: "gpu", kind: "gpu", name: "GPU", desc: "Graphics load and video memory in use.", icon: "gpu",
    categories: ["system", "gaming"], sizes: ["s", "m"], size: "s", min: [130, 130], access: ["system"],
    options: [{ key: "graph", label: "History graph", type: "toggle", default: true }],
  },
  {
    id: "gputemp", kind: "gputemp", name: "GPU Sensors", desc: "Temperature, video memory, fan and power of your graphics card.", icon: "thermometer",
    categories: ["system", "gaming"], sizes: ["s", "m", "l"], size: "s", min: [130, 130], access: ["system"],
    options: [{ key: "fahrenheit", label: "Fahrenheit", type: "toggle", default: false }],
    limits: "Read from the Windows display driver, like Task Manager. Some drivers do not report temperature or fan speed; those show as unavailable.",
  },
  {
    id: "memory", kind: "memory", name: "Memory", desc: "RAM in use with a live history.", icon: "memory",
    categories: ["system", "gaming"], sizes: ["s", "m"], size: "s", min: [130, 130], access: ["system"],
    options: [{ key: "graph", label: "History graph", type: "toggle", default: true }],
  },
  {
    id: "disk", kind: "disk", name: "Storage", desc: "Free space on every drive.", icon: "hdd",
    categories: ["system"], sizes: ["m", "s", "l"], size: "m", min: [150, 120], access: ["system"],
  },
  {
    id: "drives", kind: "drives", name: "Drive Health", desc: "Each disk's model and temperature against its limits.", icon: "thermometer",
    categories: ["system"], sizes: ["m", "l"], size: "m", min: [180, 120], access: ["system"],
    limits: "Shown for drives whose controller reports temperature (most NVMe and many SATA SSDs).",
  },
  {
    id: "network", kind: "network", name: "Network Speed", desc: "Download and upload right now.", icon: "wifi",
    categories: ["system"], sizes: ["s", "m"], size: "s", min: [140, 130], access: ["network"],
    options: [{ key: "graph", label: "History graph", type: "toggle", default: true }],
  },
  {
    id: "traffic", kind: "traffic", name: "Network Traffic", desc: "Data received and sent since you opened the widget, with peaks.", icon: "signal",
    categories: ["system"], sizes: ["s", "m"], size: "m", min: [150, 120], access: ["network"],
  },
  {
    id: "battery", kind: "battery", name: "Battery", desc: "Charge, time left and power source.", icon: "battery",
    categories: ["system"], sizes: ["s", "m"], size: "s", min: [130, 130], access: ["battery"],
  },
  {
    id: "uptime", kind: "uptime", name: "Uptime", desc: "How long Windows has been running.", icon: "hourglass",
    categories: ["system"], sizes: ["s", "m"], size: "s", min: [130, 100], access: ["system"],
  },
  {
    id: "sysinfo", kind: "sysinfo", name: "About This PC", desc: "Your processor, graphics, memory and Windows version.", icon: "monitor",
    categories: ["system"], sizes: ["m", "l"], size: "m", min: [200, 130], access: ["system"],
  },

  // -------------------------------------------------------------- weather
  {
    id: "weather", kind: "weather", name: "Weather", desc: "Conditions now, today's range and the next hours.", icon: "cloud",
    categories: ["weather"], sizes: ["m", "s", "l"], size: "m", min: [150, 140], access: ["weather", "online"],
  },
  {
    id: "temperature", kind: "temperature", name: "Temperature", desc: "Just the temperature, big and clear.", icon: "thermometer",
    categories: ["weather"], sizes: ["s"], size: "s", min: [110, 110], access: ["weather", "online"],
  },
  {
    id: "hourly", kind: "hourly", name: "Hourly Forecast", desc: "The next 24 hours with rain chances.", icon: "clock",
    categories: ["weather"], sizes: ["m", "xl"], size: "m", min: [200, 120], access: ["weather", "online"],
  },
  {
    id: "weekly", kind: "weekly", name: "Week Forecast", desc: "Seven days of highs, lows and conditions.", icon: "calendar",
    categories: ["weather"], sizes: ["l", "m"], size: "l", min: [180, 140], access: ["weather", "online"],
  },
  {
    id: "air", kind: "air", name: "Air Quality", desc: "Air quality index, particles and pollen.", icon: "leaf",
    categories: ["weather"], sizes: ["s", "m"], size: "s", min: [130, 120], access: ["weather", "online"],
    options: [{ key: "us", label: "US AQI scale", type: "toggle", default: false }],
    limits: "From Open-Meteo's air-quality model; pollen is only forecast in Europe.",
  },
  {
    id: "sun", kind: "sun", name: "Sunrise & Sunset", desc: "Where the sun is on today's arc.", icon: "sunrise",
    categories: ["weather"], sizes: ["s", "m"], size: "s", min: [130, 120], access: ["weather", "online"],
  },

  // --------------------------------------------------------- productivity
  {
    id: "notes", kind: "notes", name: "Notes", desc: "A note you can type into right on the desktop.", icon: "note",
    categories: ["productivity"], sizes: ["s", "m", "l"], size: "m", min: [130, 110], interactive: true,
  },
  {
    id: "sticky", kind: "sticky", name: "Sticky Note", desc: "A colored paper note, like on a monitor's edge.", icon: "note",
    categories: ["productivity", "personal"], sizes: ["s", "m", "l"], size: "s", min: [120, 110], interactive: true,
    options: [{ key: "color", label: "Paper", type: "select", default: "yellow", choices: [["yellow", "Yellow"], ["pink", "Pink"], ["blue", "Blue"], ["green", "Green"], ["purple", "Purple"], ["white", "White"]] }],
  },
  {
    id: "todo", kind: "todo", name: "To-Do", desc: "A checklist you can add to and tick off.", icon: "check",
    categories: ["productivity"], sizes: ["s", "m", "l"], size: "l", min: [150, 130], interactive: true,
  },
  {
    id: "reminders", kind: "reminders", name: "Reminders", desc: "Timed reminders that alert you in the island.", icon: "bell",
    categories: ["productivity"], sizes: ["l", "m", "s"], size: "l", min: [150, 130], interactive: true,
  },
  {
    id: "goals", kind: "goals", name: "Daily Goals", desc: "Count toward today's goals (water, pages, steps…).", icon: "flag",
    categories: ["productivity"], sizes: ["s", "m", "l"], size: "m", min: [140, 120], interactive: true,
  },
  {
    id: "habits", kind: "habits", name: "Habit Tracker", desc: "A week of check marks and streaks for each habit.", icon: "flame",
    categories: ["productivity"], sizes: ["m", "l"], size: "m", min: [200, 130], interactive: true,
  },
  {
    id: "progress", kind: "progress", name: "Task Progress", desc: "Progress bars for projects, updated with a click.", icon: "progress",
    categories: ["productivity"], sizes: ["m", "l", "s"], size: "m", min: [150, 110], interactive: true,
  },
  {
    id: "custom", kind: "custom", name: "Shortcuts", desc: "Buttons for the apps, folders and sites you open most.", icon: "grid",
    categories: ["productivity", "gaming"], sizes: ["m", "s", "l"], size: "m", min: [130, 100], interactive: true,
  },
  {
    id: "snippets", kind: "snippets", name: "Snippets", desc: "Text you paste often, copied with one click.", icon: "copy",
    categories: ["productivity"], sizes: ["m", "l"], size: "m", min: [150, 110], interactive: true,
  },

  // ------------------------------------------------------ personalization
  {
    id: "photo", kind: "photo", name: "Photo Frame", desc: "A picture, or a slideshow from a folder.", icon: "frame",
    categories: ["personal"], sizes: ["s", "m", "l", "xl"], size: "l", min: [110, 110], access: ["files"],
    variants: [["", "Edge to edge"], ["matted", "Matted"], ["polaroid", "Instant photo"]],
    options: [
      { key: "folder", label: "Folder", type: "folder", default: "" },
      { key: "interval", label: "Change every", type: "number", default: 30, min: 0, max: 3600, unit: "s", help: "0 keeps one picture." },
      { key: "shuffle", label: "Shuffle", type: "toggle", default: true },
      { key: "fit", label: "Fit", type: "select", default: "cover", choices: [["cover", "Fill"], ["contain", "Fit"]] },
    ],
  },
  {
    id: "quote", kind: "quote", name: "Quote", desc: "A new thought every day, or your own words.", icon: "quote",
    categories: ["personal"], sizes: ["m", "l", "s"], size: "m", min: [150, 110],
    options: [
      { key: "own", label: "Your quotes (one per line, \"text — author\")", type: "textarea", default: "" },
      { key: "every", label: "Change", type: "select", default: "day", choices: [["day", "Daily"], ["hour", "Hourly"], ["click", "When clicked"]] },
    ],
  },
  {
    id: "text", kind: "text", name: "Text", desc: "Any words, in any size and font, with live tokens.", icon: "type",
    categories: ["personal"], sizes: ["m", "s", "l", "xl"], size: "m", min: [100, 60],
    options: [
      { key: "text", label: "Text", type: "textarea", default: "Good {daypart}", help: "Tokens: {time} {date} {day} {daypart} {cpu} {mem} {battery} {temp} {track} {artist}" },
      { key: "align", label: "Align", type: "select", default: "center", choices: [["left", "Left"], ["center", "Center"], ["right", "Right"]] },
      { key: "size", label: "Size", type: "number", default: 32, min: 10, max: 160, unit: "px" },
      { key: "weight", label: "Weight", type: "select", default: "600", choices: [["300", "Light"], ["400", "Regular"], ["600", "Semibold"], ["800", "Heavy"]] },
    ],
  },
  {
    id: "wallinfo", kind: "wallinfo", name: "Wallpaper", desc: "What's on your desktop: name, size and folder.", icon: "image",
    categories: ["personal"], sizes: ["m", "s"], size: "m", min: [150, 100], interactive: true,
  },
  {
    id: "panel", kind: "panel", name: "Glass Panel", desc: "A decorative pane of glass to frame your desktop.", icon: "frame",
    categories: ["personal", "creative"], sizes: ["m", "l", "xl", "s"], size: "l", min: [60, 40],
    variants: [["", "Clear"], ["frosted", "Frosted"], ["prism", "Prism"], ["lined", "Lined"]],
  },
  {
    id: "color", kind: "color", name: "Color", desc: "A swatch or gradient in colors you pick.", icon: "palette",
    categories: ["personal", "creative"], sizes: ["s", "m", "l"], size: "s", min: [60, 60],
    options: [
      { key: "a", label: "Color", type: "color", default: "#0a84ff" },
      { key: "b", label: "Second color", type: "color", default: "#bf5af2" },
      { key: "mode", label: "Style", type: "select", default: "gradient", choices: [["solid", "Solid"], ["gradient", "Gradient"], ["mesh", "Mesh"], ["animated", "Slowly shifting"]] },
      { key: "label", label: "Label", type: "text", default: "" },
    ],
  },
  {
    id: "info", kind: "info", name: "Glance", desc: "Date, weather, battery and next reminder in one quiet line.", icon: "info",
    categories: ["personal", "time"], sizes: ["m", "s", "l"], size: "m", min: [150, 70], access: ["weather", "battery"],
  },

  // --------------------------------------------------------------- gaming
  {
    id: "games", kind: "games", name: "Game Launcher", desc: "Your Steam and Epic library, most recent first.", icon: "gamepad",
    categories: ["gaming"], sizes: ["l", "m", "xl"], size: "l", min: [170, 130], access: ["games"], interactive: true,
    options: [{ key: "store", label: "Show", type: "select", default: "", choices: [["", "All stores"], ["steam", "Steam"], ["epic", "Epic Games"]] }],
  },
  {
    id: "gamestats", kind: "gamestats", name: "Gaming Monitor", desc: "CPU, GPU, temperature, memory and ping in one strip.", icon: "gauge",
    categories: ["gaming", "system"], sizes: ["m", "xl", "l"], size: "m", min: [200, 110], access: ["system", "network"],
    options: [{ key: "host", label: "Ping server", type: "text", default: "1.1.1.1", help: "Your game server, or any host." }],
    limits: "Frame rate (FPS) is not shown: reading it needs administrator rights or a hook into the game, which Glasswork does not do.",
  },
  {
    id: "latency", kind: "latency", name: "Ping", desc: "Latency to a server you choose, with jitter and a history.", icon: "signal",
    categories: ["gaming", "system"], sizes: ["s", "m"], size: "s", min: [130, 120], access: ["network"],
    options: [
      { key: "host", label: "Server", type: "text", default: "1.1.1.1" },
      { key: "every", label: "Every", type: "number", default: 3, min: 1, max: 60, unit: "s" },
    ],
  },
  {
    id: "session", kind: "session", name: "Session Timer", desc: "How long you've been in a fullscreen game today.", icon: "hourglass",
    categories: ["gaming"], sizes: ["m", "s"], size: "m", min: [140, 100], access: ["system"],
    options: [{ key: "limit", label: "Daily goal", type: "number", default: 0, min: 0, max: 720, unit: "min", help: "0 for none." }],
  },

  // ------------------------------------------------------------- creative
  {
    id: "snowglobe", kind: "snowglobe", name: "Snow Globe", desc: "Shake it with a click. Snow settles on its own.", icon: "snowflake",
    categories: ["creative"], sizes: ["s", "l"], size: "s", min: [130, 130], interactive: true,
    variants: [["", "Night town"], ["forest", "Forest"], ["aurora", "Aurora"]],
  },
  {
    id: "liquid", kind: "liquid", name: "Liquid", desc: "A pool of glassy liquid that ripples under your pointer.", icon: "droplets",
    categories: ["creative"], sizes: ["s", "m", "l"], size: "m", min: [110, 90], interactive: true,
    options: [{ key: "color", label: "Color", type: "color", default: "#0a84ff" }],
  },
  {
    id: "particles", kind: "particles", name: "Particles", desc: "Drifting points of light that gather around your pointer.", icon: "sparkles",
    categories: ["creative"], sizes: ["m", "l", "xl"], size: "m", min: [120, 90], interactive: true,
    options: [
      { key: "count", label: "Particles", type: "number", default: 90, min: 20, max: 300 },
      { key: "music", label: "React to music", type: "toggle", default: false },
    ],
  },
  {
    id: "studio", kind: "studio", name: "Custom Widget", desc: "A widget you designed in the Widget Studio, or one someone shared.", icon: "puzzle",
    categories: [], sizes: ["m", "s", "l", "xl"], size: "m", min: [80, 60],
  },
  {
    id: "watch", kind: "watch", name: "Watch Face", desc: "Digital watch faces: modular, retro LCD, rings and more.", icon: "clock",
    categories: ["creative", "time"], sizes: ["s", "m"], size: "s", min: [120, 120], access: ["battery"],
    variants: [["", "Activity rings"], ["lcd", "Retro LCD"], ["modular", "Modular"], ["bold", "Bold"]],
  },
];

export const byId = new Map(WIDGETS.map((w) => [w.id, w]));
/** The definition of a placed widget's kind (its base entry). */
export function defOf(kind: string): WidgetDef | undefined {
  return byId.get(kind) ?? WIDGETS.find((w) => w.kind === kind);
}

/** Lazily loaded components, one module per kind. */
const modules = import.meta.glob("./kinds/*.svelte") as Record<string, () => Promise<{ default: Component<any> }>>;
const FILE: Record<string, string> = {
  cpu: "Gauge", gpu: "Gauge", memory: "Gauge",
};
const pascal = (k: string) => k.charAt(0).toUpperCase() + k.slice(1);
const NAMES: Record<string, string> = {
  flipclock: "FlipClock", worldclock: "WorldClock", monthcal: "MonthCalendar", gputemp: "GpuSensors",
  sysinfo: "SysInfo", gamestats: "GameStats", snowglobe: "SnowGlobe", audioart: "AudioArt", wallinfo: "WallpaperInfo",
};
const cache = new Map<string, Promise<Component<any> | null>>();
export function loadComponent(kind: string): Promise<Component<any> | null> {
  const file = FILE[kind] ?? NAMES[kind] ?? pascal(kind);
  let p = cache.get(file);
  if (!p) {
    const loader = modules[`./kinds/${file}.svelte`];
    p = loader ? loader().then((m) => m.default) : Promise.resolve(null);
    cache.set(file, p);
  }
  return p;
}

/** Initial size of a new widget for a gallery size choice. */
export function sizeFor(def: WidgetDef, size: SizeKey): [number, number] {
  const [w, h] = SIZES[size];
  return [Math.max(w, def.min[0]), Math.max(h, def.min[1])];
}

/** Closest named size of a box, for the size picker. */
export function sizeKeyOf(w: number, h: number): SizeKey | null {
  for (const [k, [sw, sh]] of Object.entries(SIZES) as [SizeKey, [number, number]][]) {
    if (Math.abs(w - sw) < 12 && Math.abs(h - sh) < 12) return k;
  }
  return null;
}
