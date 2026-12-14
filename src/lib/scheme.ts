// Colour schemes of the desktop environments.
//
// One palette carries both vocabularies: Material 3 roles (Caelestia's
// `m3primary`, `m3surfaceContainer`…) and Catppuccin roles (Serpantinum's
// `base`, `surface0`, `mauve`…). Presets fill one side and derive the
// other; "dynamic" builds a Material You tonal palette from a seed colour
// (the wallpaper's dominant colour) in OKLCH.

export type Palette = {
  primary: string;
  onPrimary: string;
  primaryContainer: string;
  onPrimaryContainer: string;
  secondary: string;
  secondaryContainer: string;
  onSecondaryContainer: string;
  tertiary: string;
  surface: string;
  surfaceContainerLow: string;
  surfaceContainer: string;
  surfaceContainerHigh: string;
  surfaceContainerHighest: string;
  onSurface: string;
  onSurfaceVariant: string;
  outline: string;
  outlineVariant: string;
  error: string;
  // Catppuccin roles
  base: string;
  mantle: string;
  crust: string;
  surface0: string;
  surface1: string;
  surface2: string;
  overlay0: string;
  text: string;
  subtext0: string;
  mauve: string;
  blue: string;
  peach: string;
  green: string;
  red: string;
  yellow: string;
  teal: string;
};

type Ctp = Pick<Palette, "base" | "mantle" | "crust" | "surface0" | "surface1" | "surface2" | "overlay0" | "text" | "subtext0" | "mauve" | "blue" | "peach" | "green" | "red" | "yellow" | "teal">;

const CTP: Record<string, { name: string; c: Ctp }> = {
  "catppuccin-mocha": {
    name: "Catppuccin Mocha",
    c: { base: "#1e1e2e", mantle: "#181825", crust: "#11111b", surface0: "#313244", surface1: "#45475a", surface2: "#585b70", overlay0: "#6c7086", text: "#cdd6f4", subtext0: "#a6adc8", mauve: "#cba6f7", blue: "#89b4fa", peach: "#fab387", green: "#a6e3a1", red: "#f38ba8", yellow: "#f9e2af", teal: "#94e2d5" },
  },
  amethyst: {
    name: "Amethyst",
    c: { base: "#170f1a", mantle: "#110a12", crust: "#0a050a", surface0: "#25172b", surface1: "#34203b", surface2: "#452b4e", overlay0: "#6e4e7b", text: "#f4e8fc", subtext0: "#cdbadc", mauve: "#cba6f7", blue: "#b4befe", peach: "#f5c2e7", green: "#89b4fa", red: "#f38ba8", yellow: "#f9e2af", teal: "#94e2d5" },
  },
  "tokyo-night": {
    name: "Tokyo Night",
    c: { base: "#1a1b26", mantle: "#16161e", crust: "#13131a", surface0: "#292e42", surface1: "#3b4261", surface2: "#545c7e", overlay0: "#737aa2", text: "#c0caf5", subtext0: "#a9b1d6", mauve: "#bb9af7", blue: "#7aa2f7", peach: "#ff9e64", green: "#9ece6a", red: "#f7768e", yellow: "#e0af68", teal: "#73daca" },
  },
  gruvbox: {
    name: "Gruvbox",
    c: { base: "#282828", mantle: "#1d2021", crust: "#161819", surface0: "#3c3836", surface1: "#504945", surface2: "#665c54", overlay0: "#7c6f64", text: "#ebdbb2", subtext0: "#bdae93", mauve: "#d3869b", blue: "#83a598", peach: "#fe8019", green: "#b8bb26", red: "#fb4934", yellow: "#fabd2f", teal: "#8ec07c" },
  },
  nord: {
    name: "Nord",
    c: { base: "#2e3440", mantle: "#292e39", crust: "#242933", surface0: "#3b4252", surface1: "#434c5e", surface2: "#4c566a", overlay0: "#616e88", text: "#eceff4", subtext0: "#d8dee9", mauve: "#b48ead", blue: "#81a1c1", peach: "#d08770", green: "#a3be8c", red: "#bf616a", yellow: "#ebcb8b", teal: "#8fbcbb" },
  },
  "rose-pine": {
    name: "Rosé Pine",
    c: { base: "#191724", mantle: "#16141f", crust: "#12101a", surface0: "#26233a", surface1: "#403d52", surface2: "#524f67", overlay0: "#6e6a86", text: "#e0def4", subtext0: "#908caa", mauve: "#c4a7e7", blue: "#9ccfd8", peach: "#f6c177", green: "#31748f", red: "#eb6f92", yellow: "#f6c177", teal: "#9ccfd8" },
  },
};

/** Caelestia's own default scheme (caelestia-cli, default/dark). */
const CAELESTIA_DEFAULT = {
  primary: "#9bd0cc", onPrimary: "#0d4845", primaryContainer: "#255b58", onPrimaryContainer: "#b7ece8",
  secondary: "#b0ccc9", secondaryContainer: "#27403e", onSecondaryContainer: "#cce8e5", tertiary: "#d5efff",
  surface: "#0a0f0f", surfaceContainerLow: "#0e1514", surfaceContainer: "#131b1a", surfaceContainerHigh: "#192120",
  surfaceContainerHighest: "#1d2827", onSurface: "#dce8e6", onSurfaceVariant: "#a2adac", outline: "#6d7876",
  outlineVariant: "#3f4a49", error: "#fa746f",
};

export const SCHEMES: { id: string; name: string; swatch: string[] }[] = [
  { id: "dynamic", name: "Dynamic (wallpaper)", swatch: [] },
  { id: "caelestia", name: "Caelestia", swatch: [CAELESTIA_DEFAULT.surface, CAELESTIA_DEFAULT.primary, CAELESTIA_DEFAULT.tertiary] },
  ...Object.entries(CTP).map(([id, v]) => ({ id, name: v.name, swatch: [v.c.base, v.c.mauve, v.c.peach] })),
];

// ------------------------------------------------------------ OKLCH maths

function hexRgb(hex: string): [number, number, number] {
  const m = hex.replace("#", "").match(/^([0-9a-f]{6})$/i);
  if (!m) {
    const r = hex.match(/rgb\((\d+)[ ,]+(\d+)[ ,]+(\d+)/);
    return r ? [+r[1], +r[2], +r[3]] : [155, 208, 204];
  }
  const v = parseInt(m[1], 16);
  return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
}

const lin = (c: number) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const gam = (c: number) => 255 * (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

function toOklch(hex: string): [number, number, number] {
  const [r, g, b] = hexRgb(hex).map(lin);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(A, B), (Math.atan2(B, A) * 180) / Math.PI];
}

function fromOklch(L: number, C: number, H: number): string {
  // Reduce chroma until the colour fits in sRGB.
  for (let c = C; c >= 0; c -= 0.004) {
    const a = c * Math.cos((H * Math.PI) / 180);
    const b = c * Math.sin((H * Math.PI) / 180);
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
    const rgb = [
      4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
      -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
      -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ];
    if (rgb.every((v) => v >= -0.0005 && v <= 1.0005) || c <= 0.004) {
      return "#" + rgb.map((v) => Math.round(Math.min(255, Math.max(0, gam(Math.min(1, Math.max(0, v)))))).toString(16).padStart(2, "0")).join("");
    }
  }
  return "#808080";
}

function tonal(seed: string, light: boolean): Omit<Palette, keyof Ctp> {
  const [, c0, h] = toOklch(seed);
  const c = Math.max(0.04, Math.min(c0, 0.16));
  const t = (L: number, C: number, H = h) => fromOklch(light ? 1 - L * 0.92 + 0.02 : L, C, H);
  return {
    primary: t(0.83, c * 0.75),
    onPrimary: t(0.3, c * 0.5),
    primaryContainer: t(0.4, c * 0.55),
    onPrimaryContainer: t(0.92, c * 0.3),
    secondary: t(0.82, c * 0.3),
    secondaryContainer: t(0.33, c * 0.25),
    onSecondaryContainer: t(0.91, c * 0.15),
    tertiary: t(0.84, c * 0.6, h + 60),
    surface: t(0.15, 0.012),
    surfaceContainerLow: t(0.18, 0.014),
    surfaceContainer: t(0.205, 0.016),
    surfaceContainerHigh: t(0.235, 0.018),
    surfaceContainerHighest: t(0.265, 0.02),
    onSurface: t(0.93, 0.012),
    onSurfaceVariant: t(0.79, 0.02),
    outline: t(0.56, 0.02),
    outlineVariant: t(0.36, 0.02),
    error: light ? "#ba1a1a" : "#ffb4ab",
  };
}

function ctpFromM3(m: Omit<Palette, keyof Ctp>, seed: string): Ctp {
  const [, c, h] = toOklch(seed);
  const acc = (dh: number) => fromOklch(0.8, Math.max(0.09, Math.min(c, 0.14)), h + dh);
  return {
    base: m.surface,
    mantle: m.surfaceContainerLow,
    crust: fromOklch(toOklch(m.surface)[0] * 0.8, 0.01, h),
    surface0: m.surfaceContainer,
    surface1: m.surfaceContainerHigh,
    surface2: m.surfaceContainerHighest,
    overlay0: m.outline,
    text: m.onSurface,
    subtext0: m.onSurfaceVariant,
    mauve: m.primary,
    blue: acc(-60),
    peach: m.tertiary,
    green: fromOklch(0.82, 0.12, 145),
    red: fromOklch(0.72, 0.14, 15),
    yellow: fromOklch(0.88, 0.11, 90),
    teal: acc(-110),
  };
}

function m3FromCtp(c: Ctp): Omit<Palette, keyof Ctp> {
  const [, ch, h] = toOklch(c.mauve);
  return {
    primary: c.mauve,
    onPrimary: c.crust,
    primaryContainer: fromOklch(0.4, ch * 0.55, h),
    onPrimaryContainer: c.text,
    secondary: c.blue,
    secondaryContainer: c.surface1,
    onSecondaryContainer: c.text,
    tertiary: c.peach,
    surface: c.base,
    surfaceContainerLow: c.mantle,
    surfaceContainer: c.surface0,
    surfaceContainerHigh: c.surface1,
    surfaceContainerHighest: c.surface2,
    onSurface: c.text,
    onSurfaceVariant: c.subtext0,
    outline: c.overlay0,
    outlineVariant: c.surface1,
    error: c.red,
  };
}

/** Builds the palette for a scheme id; `seed` drives "dynamic". */
export function palette(id: string, seed: string, light = false): Palette {
  if (id === "caelestia") {
    const m = light ? tonal(CAELESTIA_DEFAULT.primary, true) : CAELESTIA_DEFAULT;
    return { ...m, ...ctpFromM3(m, CAELESTIA_DEFAULT.primary) };
  }
  const p = CTP[id];
  if (p && !light) return { ...m3FromCtp(p.c), ...p.c };
  const seedColor = p ? p.c.mauve : seed;
  const m = tonal(seedColor, light);
  return { ...m, ...ctpFromM3(m, seedColor) };
}

/** "r g b" for use as rgb(var(--x) / alpha). */
export function triplet(hex: string): string {
  return hexRgb(hex).join(" ");
}

/** Publishes the palette as --p-* variables (rgb triplets) on :root, in
 *  a style element of its own so theme code that rewrites the root's style
 *  attribute cannot drop them. */
export function applyPalette(_el: HTMLElement, p: Palette) {
  let tag = document.getElementById("gw-palette") as HTMLStyleElement | null;
  if (!tag) {
    tag = document.createElement("style");
    tag.id = "gw-palette";
    document.head.appendChild(tag);
  }
  const vars = Object.entries(p)
    .map(([k, v]) => `--p-${k.replace(/[A-Z]/g, (x) => "-" + x.toLowerCase())}: ${triplet(v)};`)
    .join(" ");
  tag.textContent = `:root { ${vars} }`;
}
