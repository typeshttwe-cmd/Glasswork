// Canvas renderer for the music visualizer scenes. Rust analyzes the sound
// (64 log-spaced bands, a 128-point waveform, bass/mid/treble and beats);
// this file only draws. Every scene is original artwork drawn with the 2D
// canvas, which the WebView composites on the GPU.
import type { AudioFrame, VisualizerScene } from "./api";

export const SCENES: { id: VisualizerScene; name: string; desc: string }[] = [
  { id: "bars", name: "Spectrum", desc: "Rounded frequency bars with falling peaks" },
  { id: "radial", name: "Halo", desc: "A ring of light around the album cover" },
  { id: "orbit", name: "Orbit", desc: "Particles circling on rings that swell with each band" },
  { id: "wave", name: "Waveform", desc: "The sound wave with fading echoes" },
  { id: "aurora", name: "Aurora", desc: "Ribbons of light that breathe with the bass" },
  { id: "nebula", name: "Nebula", desc: "Clouds of color drifting through stars" },
  { id: "crystal", name: "Crystal", desc: "A kaleidoscope of facets cut by the treble" },
  { id: "matrix", name: "Dot Matrix", desc: "A grid of lights like a hi-fi display" },
  { id: "phosphor", name: "Phosphor", desc: "An oscilloscope trace with glowing persistence" },
  { id: "liquid", name: "Liquid", desc: "Layered drops of color that ripple with the music" },
  { id: "geometry", name: "Geometry", desc: "Nested shapes that spin and pulse on the beat" },
];

export const PALETTES: Record<string, string[]> = {
  sunset: ["#ff5e62", "#ff9966", "#ffd36e"],
  ocean: ["#00c6ff", "#0a6cff", "#7cf2d0"],
  mono: ["#ffffff", "#cfd0d8", "#8a8a96"],
  neon: ["#ff2bd6", "#00f0ff", "#b4ff39"],
};

export type SceneOptions = {
  scene: VisualizerScene;
  colors: string[];
  sensitivity: number;
  speed: number;
  glow: boolean;
  mirror: boolean;
  /** Draw a dark backdrop (otherwise transparent). */
  dark: boolean;
  /** Album cover for scenes that show it. */
  art: HTMLImageElement | null;
};

/** Smoothed values for drawing at the display rate (frames arrive at 30/s). */
export class Smoother {
  b = new Float32Array(64);
  w = new Float32Array(128);
  peaks = new Float32Array(64);
  lo = 0;
  mid = 0;
  hi = 0;
  level = 0;
  /** Decays from 1 after each beat. */
  pulse = 0;
  private beats = -1;

  step(f: AudioFrame, beats: number, dt: number, sens: number) {
    const k = 1 - Math.pow(0.0005, dt); // ~ frame-rate independent easing
    for (let i = 0; i < 64; i++) {
      const target = Math.min(1, ((f.b[i] ?? 0) / 255) * sens);
      this.b[i] += (target - this.b[i]) * (target > this.b[i] ? Math.min(1, k * 2.2) : k);
      this.peaks[i] = Math.max(this.b[i], this.peaks[i] - dt * 0.35);
    }
    for (let i = 0; i < 128; i++) {
      const target = (((f.w[i] ?? 128) - 128) / 128) * Math.min(2, sens);
      this.w[i] += (target - this.w[i]) * Math.min(1, k * 2.5);
    }
    const e = (v: number, t: number) => v + (Math.min(1, (t / 255) * sens) - v) * k;
    this.lo = e(this.lo, f.lo);
    this.mid = e(this.mid, f.mid);
    this.hi = e(this.hi, f.hi);
    this.level = e(this.level, f.l);
    if (this.beats >= 0 && beats !== this.beats) this.pulse = 1;
    this.beats = beats;
    this.pulse = Math.max(0, this.pulse - dt * 2.8);
  }
}

type Ctx = CanvasRenderingContext2D;
type State = { s: Smoother; t: number; dt: number; w: number; h: number; o: SceneOptions; mem: any };

const rgbCache = new Map<string, string>();
function rgba(hex: string, a: number) {
  if (hex.startsWith("rgb")) {
    let base = rgbCache.get(hex);
    if (!base) {
      const p = hex.match(/[\d.]+/g) ?? ["255", "255", "255"];
      base = `${p[0]},${p[1]},${p[2]}`;
      rgbCache.set(hex, base);
    }
    return `rgba(${base},${a})`;
  }
  const n = parseInt(hex.replace("#", "").slice(0, 6).padEnd(6, "0"), 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${a})`;
}
const col = (o: SceneOptions, i: number) => o.colors[i % o.colors.length] ?? "#ffffff";

/** Averages the 64 bands down to n. */
function bands(s: Smoother, n: number): number[] {
  const out = new Array(n).fill(0);
  for (let i = 0; i < n; i++) {
    const a = Math.floor((i * 64) / n);
    const b = Math.max(a + 1, Math.floor(((i + 1) * 64) / n));
    let v = 0;
    for (let j = a; j < b; j++) v = Math.max(v, s.b[j]);
    out[i] = v;
  }
  return out;
}

function glow(ctx: Ctx, o: SceneOptions, color: string, blur: number) {
  if (o.glow) {
    ctx.shadowColor = color;
    ctx.shadowBlur = blur;
  } else ctx.shadowBlur = 0;
}

function roundRect(ctx: Ctx, x: number, y: number, w: number, h: number, r: number) {
  r = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

// ------------------------------------------------------------------ scenes

function bars({ s, w, h, o }: State, ctx: Ctx) {
  const n = Math.max(8, Math.min(64, Math.floor(w / 9)));
  const v = bands(s, n);
  const pk = (() => {
    const out = new Array(n).fill(0);
    for (let i = 0; i < n; i++) out[i] = s.peaks[Math.min(63, Math.floor((i * 64) / n))];
    return out;
  })();
  const gap = Math.max(2, (w / n) * 0.28);
  const bw = w / n - gap;
  const g = ctx.createLinearGradient(0, h, 0, 0);
  g.addColorStop(0, col(o, 0));
  g.addColorStop(0.6, col(o, 1));
  g.addColorStop(1, col(o, 2));
  ctx.fillStyle = g;
  glow(ctx, o, col(o, 1), 14);
  const mid = h / 2;
  for (let i = 0; i < n; i++) {
    const x = i * (bw + gap) + gap / 2;
    const bh = Math.max(3, v[i] * (o.mirror ? h * 0.48 : h * 0.92));
    if (o.mirror) roundRect(ctx, x, mid - bh, bw, bh * 2, bw / 2);
    else roundRect(ctx, x, h - bh, bw, bh, bw / 2);
    ctx.fill();
  }
  ctx.shadowBlur = 0;
  ctx.fillStyle = rgba(col(o, 2), 0.85);
  for (let i = 0; i < n && !o.mirror; i++) {
    const x = i * (bw + gap) + gap / 2;
    const y = h - Math.max(3, pk[i] * h * 0.92) - 5;
    roundRect(ctx, x, y, bw, 2.5, 1.2);
    ctx.fill();
  }
}

function radial({ s, t, w, h, o }: State, ctx: Ctx) {
  const cx = w / 2;
  const cy = h / 2;
  const R = Math.min(w, h) * 0.26 * (1 + s.pulse * 0.05);
  const n = 96;
  const v = bands(s, 48);
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(t * 0.08 * o.speed);
  glow(ctx, o, col(o, 0), 12);
  ctx.lineCap = "round";
  ctx.lineWidth = Math.max(2, (Math.PI * 2 * R) / n * 0.45);
  for (let i = 0; i < n; i++) {
    // Mirror the spectrum around the circle so low bands meet at the top.
    const k = i < n / 2 ? i : n - 1 - i;
    const e = v[Math.floor((k / (n / 2)) * 47)];
    const a = (i / n) * Math.PI * 2;
    const len = 4 + e * Math.min(w, h) * 0.2;
    ctx.strokeStyle = i % 3 === 0 ? col(o, 0) : i % 3 === 1 ? col(o, 1) : col(o, 2);
    ctx.beginPath();
    ctx.moveTo(Math.cos(a) * (R + 4), Math.sin(a) * (R + 4));
    ctx.lineTo(Math.cos(a) * (R + 4 + len), Math.sin(a) * (R + 4 + len));
    ctx.stroke();
  }
  ctx.restore();
  ctx.shadowBlur = 0;
  // Center: the album cover, or a glowing disc.
  ctx.save();
  ctx.beginPath();
  ctx.arc(cx, cy, R, 0, Math.PI * 2);
  ctx.clip();
  if (o.art && o.art.complete && o.art.naturalWidth) {
    ctx.drawImage(o.art, cx - R, cy - R, R * 2, R * 2);
  } else {
    const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, R);
    g.addColorStop(0, rgba(col(o, 2), 0.9));
    g.addColorStop(1, rgba(col(o, 0), 0.25));
    ctx.fillStyle = g;
    ctx.fillRect(cx - R, cy - R, R * 2, R * 2);
  }
  ctx.restore();
  ctx.strokeStyle = rgba(col(o, 2), 0.35 + s.pulse * 0.5);
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.arc(cx, cy, R + 1, 0, Math.PI * 2);
  ctx.stroke();
}

function orbit({ s, t, w, h, o, mem }: State, ctx: Ctx) {
  const cx = w / 2;
  const cy = h / 2;
  const rings = 5;
  const M = Math.min(w, h) / 2;
  if (!mem.parts) {
    mem.parts = [];
    for (let r = 0; r < rings; r++) {
      const count = 10 + r * 7;
      for (let i = 0; i < count; i++) mem.parts.push({ r, a: (i / count) * Math.PI * 2 + r, j: Math.random() });
    }
    mem.spin = 0;
  }
  mem.spin += (0.15 + s.level * 0.6 + s.pulse * 0.8) * o.speed * (1 / 60);
  const v = bands(s, rings);
  ctx.globalCompositeOperation = "lighter";
  for (let r = 0; r < rings; r++) {
    const rad = M * (0.18 + r * 0.17) * (1 + v[r] * 0.22);
    ctx.strokeStyle = rgba(col(o, r), 0.08 + v[r] * 0.12);
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.ellipse(cx, cy, rad, rad * 0.92, 0, 0, Math.PI * 2);
    ctx.stroke();
  }
  for (const p of mem.parts) {
    const e = v[p.r];
    const rad = M * (0.18 + p.r * 0.17) * (1 + e * 0.22) + Math.sin(t * 2 + p.j * 9) * 2;
    const a = p.a + mem.spin * (p.r % 2 ? 1 : -0.8) * (1 + p.r * 0.15);
    const x = cx + Math.cos(a) * rad;
    const y = cy + Math.sin(a) * rad * 0.92;
    const size = 1.2 + e * 3.2 + s.pulse * 1.2;
    const c = col(o, p.r);
    const g = ctx.createRadialGradient(x, y, 0, x, y, size * (o.glow ? 4 : 2));
    g.addColorStop(0, rgba(c, 0.95));
    g.addColorStop(1, rgba(c, 0));
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(x, y, size * (o.glow ? 4 : 2), 0, Math.PI * 2);
    ctx.fill();
  }
  // Core
  const core = M * (0.07 + s.lo * 0.06 + s.pulse * 0.03);
  const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, core * 2.4);
  g.addColorStop(0, rgba(col(o, 2), 0.9));
  g.addColorStop(1, rgba(col(o, 0), 0));
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(cx, cy, core * 2.4, 0, Math.PI * 2);
  ctx.fill();
  ctx.globalCompositeOperation = "source-over";
}

function wave({ s, w, h, o, mem }: State, ctx: Ctx) {
  const hist: Float32Array[] = (mem.hist ??= []);
  hist.unshift(Float32Array.from(s.w));
  if (hist.length > 5) hist.pop();
  const mid = h / 2;
  const draw = (arr: Float32Array, color: string, alpha: number, width: number, amp: number) => {
    ctx.strokeStyle = rgba(color, alpha);
    ctx.lineWidth = width;
    ctx.beginPath();
    const n = arr.length;
    for (let i = 0; i < n; i++) {
      // Taper the ends so the line meets the middle.
      const taper = Math.sin((i / (n - 1)) * Math.PI);
      const x = (i / (n - 1)) * w;
      const y = mid + arr[i] * h * 0.42 * amp * taper;
      if (i === 0) ctx.moveTo(x, y);
      else {
        const px = ((i - 1) / (n - 1)) * w;
        const py = mid + arr[i - 1] * h * 0.42 * amp * Math.sin(((i - 1) / (n - 1)) * Math.PI);
        ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
      }
    }
    ctx.stroke();
  };
  ctx.lineJoin = "round";
  for (let k = hist.length - 1; k >= 1; k--) draw(hist[k], col(o, k % 3), 0.12 + 0.08 * (5 - k), 1.5, 1 + k * 0.08);
  glow(ctx, o, col(o, 1), 16);
  draw(hist[0], col(o, 1), 0.95, 2.4, 1);
  if (o.mirror) draw(hist[0].map((v) => -v), col(o, 2), 0.5, 1.4, 0.8);
  ctx.shadowBlur = 0;
}

function aurora({ s, t, w, h, o }: State, ctx: Ctx) {
  ctx.globalCompositeOperation = "lighter";
  const layers = 4;
  for (let l = 0; l < layers; l++) {
    const amp = h * (0.08 + (l === 0 ? s.lo : l === 1 ? s.mid : s.hi) * 0.22);
    const base = h * (0.42 + l * 0.09);
    const speed = (0.25 + l * 0.12) * o.speed;
    const c = col(o, l);
    ctx.beginPath();
    ctx.moveTo(0, h);
    for (let x = 0; x <= w; x += 6) {
      const k = x / w;
      const y =
        base -
        Math.sin(k * 5.2 + t * speed + l * 1.7) * amp * 0.6 -
        Math.sin(k * 11 - t * speed * 1.4 + l) * amp * 0.25 -
        s.b[Math.floor(k * 40)] * amp * 0.9;
      ctx.lineTo(x, y);
    }
    ctx.lineTo(w, h);
    ctx.closePath();
    const g = ctx.createLinearGradient(0, base - amp * 1.5, 0, h);
    g.addColorStop(0, rgba(c, 0));
    g.addColorStop(0.25, rgba(c, 0.32 + s.pulse * 0.12));
    g.addColorStop(1, rgba(c, 0));
    ctx.fillStyle = g;
    ctx.fill();
  }
  ctx.globalCompositeOperation = "source-over";
}

function nebula({ s, t, w, h, o, mem }: State, ctx: Ctx) {
  if (!mem.stars) {
    mem.stars = Array.from({ length: 70 }, () => ({ x: Math.random(), y: Math.random(), r: Math.random() * 1.2 + 0.3, p: Math.random() * 6 }));
    mem.clouds = Array.from({ length: 7 }, (_, i) => ({ x: Math.random(), y: Math.random(), r: 0.25 + Math.random() * 0.25, s: 0.02 + Math.random() * 0.04, i }));
  }
  for (const st of mem.stars) {
    const a = 0.25 + 0.6 * Math.abs(Math.sin(t * 0.8 + st.p)) * (0.5 + s.hi);
    ctx.fillStyle = `rgba(255,255,255,${a})`;
    ctx.fillRect(st.x * w, st.y * h, st.r, st.r);
  }
  ctx.globalCompositeOperation = "lighter";
  const v = bands(s, 7);
  for (const c of mem.clouds) {
    const x = (c.x + Math.sin(t * c.s * o.speed + c.i) * 0.12) * w;
    const y = (c.y + Math.cos(t * c.s * 0.8 * o.speed + c.i * 2) * 0.1) * h;
    const r = c.r * Math.max(w, h) * (0.7 + v[c.i] * 0.7 + s.pulse * 0.1);
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    const color = col(o, c.i);
    g.addColorStop(0, rgba(color, 0.22 + v[c.i] * 0.25));
    g.addColorStop(0.5, rgba(color, 0.08 + v[c.i] * 0.08));
    g.addColorStop(1, rgba(color, 0));
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }
  ctx.globalCompositeOperation = "source-over";
}

function crystal({ s, t, w, h, o }: State, ctx: Ctx) {
  const cx = w / 2;
  const cy = h / 2;
  const M = Math.min(w, h) * 0.46;
  const seg = 12;
  const v = bands(s, 16);
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(t * 0.05 * o.speed + s.pulse * 0.04);
  ctx.globalCompositeOperation = "lighter";
  for (let k = 0; k < seg; k++) {
    ctx.save();
    ctx.rotate((k / seg) * Math.PI * 2);
    if (k % 2) ctx.scale(1, -1);
    for (let i = 0; i < 6; i++) {
      const e = v[i * 2 + 2];
      const r1 = M * (0.12 + i * 0.14);
      const r2 = r1 + M * (0.08 + e * 0.32);
      const a = (Math.PI / seg) * (0.3 + e * 0.6);
      ctx.beginPath();
      ctx.moveTo(r1, 0);
      ctx.lineTo(r2 * Math.cos(a), r2 * Math.sin(a));
      ctx.lineTo(r2 * 1.05, 0);
      ctx.closePath();
      const c = col(o, i);
      ctx.fillStyle = rgba(c, 0.05 + e * 0.22);
      ctx.strokeStyle = rgba(c, 0.25 + e * 0.6);
      ctx.lineWidth = 1;
      ctx.fill();
      ctx.stroke();
    }
    ctx.restore();
  }
  ctx.restore();
  ctx.globalCompositeOperation = "source-over";
}

function matrix({ s, w, h, o }: State, ctx: Ctx) {
  const cell = Math.max(7, Math.min(14, Math.floor(Math.min(w, h) / 14)));
  const cols = Math.floor(w / cell);
  const rows = Math.floor(h / cell);
  const v = bands(s, cols);
  const ox = (w - cols * cell) / 2 + cell / 2;
  const oy = (h - rows * cell) / 2 + cell / 2;
  const r = cell * 0.34;
  for (let c = 0; c < cols; c++) {
    const lit = Math.round(v[c] * rows);
    for (let row = 0; row < rows; row++) {
      const fromBottom = rows - 1 - row;
      const on = o.mirror ? Math.abs(row - (rows - 1) / 2) < lit / 2 : fromBottom < lit;
      const k = fromBottom / rows;
      ctx.fillStyle = on ? (k > 0.75 ? col(o, 2) : k > 0.45 ? col(o, 1) : col(o, 0)) : "rgba(255,255,255,0.07)";
      ctx.beginPath();
      ctx.arc(ox + c * cell, oy + row * cell, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }
}

function phosphor({ s, t, w, h, o }: State, ctx: Ctx) {
  // Fade the previous frame for persistence (keeps transparency).
  ctx.globalCompositeOperation = "destination-out";
  ctx.fillStyle = "rgba(0,0,0,0.22)";
  ctx.fillRect(0, 0, w, h);
  ctx.globalCompositeOperation = "lighter";
  const cx = w / 2;
  const cy = h / 2;
  const R = Math.min(w, h) * 0.42;
  const n = s.w.length;
  const lag = 16;
  ctx.strokeStyle = rgba(col(o, 0), 0.9);
  ctx.lineWidth = 1.6;
  glow(ctx, o, col(o, 0), 10);
  ctx.beginPath();
  const rot = t * 0.2 * o.speed;
  for (let i = 0; i < n; i++) {
    const x0 = s.w[i];
    const y0 = s.w[(i + lag) % n];
    const x = cx + (x0 * Math.cos(rot) - y0 * Math.sin(rot)) * R * 1.1;
    const y = cy + (x0 * Math.sin(rot) + y0 * Math.cos(rot)) * R * 1.1;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.stroke();
  ctx.shadowBlur = 0;
  // Graticule
  ctx.globalCompositeOperation = "source-over";
  ctx.strokeStyle = rgba(col(o, 0), 0.06);
  ctx.lineWidth = 1;
  for (let i = 1; i < 8; i++) {
    ctx.beginPath();
    ctx.moveTo((i / 8) * w, 0);
    ctx.lineTo((i / 8) * w, h);
    ctx.moveTo(0, (i / 8) * h);
    ctx.lineTo(w, (i / 8) * h);
    ctx.stroke();
  }
}

function liquid({ s, t, w, h, o }: State, ctx: Ctx) {
  const cx = w / 2;
  const cy = h / 2;
  const M = Math.min(w, h) * 0.32;
  ctx.globalCompositeOperation = "lighter";
  for (let l = 0; l < 3; l++) {
    const pts = 64;
    ctx.beginPath();
    for (let i = 0; i <= pts; i++) {
      const a = (i / pts) * Math.PI * 2;
      const e = s.b[(Math.floor((i % pts) / 2) + l * 8) % 64];
      const r =
        M * (0.75 + l * 0.14) +
        Math.sin(a * 3 + t * (0.6 + l * 0.2) * o.speed) * M * 0.08 +
        Math.sin(a * 5 - t * 0.9 * o.speed + l) * M * 0.05 +
        e * M * 0.35 +
        s.pulse * M * 0.05;
      const x = cx + Math.cos(a) * r;
      const y = cy + Math.sin(a) * r;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.closePath();
    const g = ctx.createRadialGradient(cx - M * 0.3, cy - M * 0.4, M * 0.1, cx, cy, M * 1.4);
    g.addColorStop(0, rgba(col(o, l), 0.5));
    g.addColorStop(1, rgba(col(o, l), 0.06));
    ctx.fillStyle = g;
    ctx.fill();
  }
  ctx.globalCompositeOperation = "source-over";
  // Highlight
  ctx.fillStyle = "rgba(255,255,255,0.18)";
  ctx.beginPath();
  ctx.ellipse(cx - M * 0.35, cy - M * 0.45, M * 0.22, M * 0.1, -0.5, 0, Math.PI * 2);
  ctx.fill();
}

function geometry({ s, t, w, h, o }: State, ctx: Ctx) {
  const cx = w / 2;
  const cy = h / 2;
  const M = Math.min(w, h) * 0.44;
  const shapes = [3, 4, 6, 3, 5];
  const energy = [s.lo, s.mid, s.hi, s.lo, s.mid];
  ctx.lineJoin = "round";
  glow(ctx, o, col(o, 1), 12);
  for (let k = 0; k < shapes.length; k++) {
    const sides = shapes[k];
    const r = M * (0.2 + k * 0.18) * (1 + energy[k] * 0.25 + s.pulse * 0.06);
    const rot = t * (k % 2 ? -1 : 1) * (0.15 + k * 0.05) * o.speed + s.pulse * 0.2;
    ctx.strokeStyle = rgba(col(o, k), 0.35 + energy[k] * 0.6);
    ctx.lineWidth = 1.2 + energy[k] * 2.5;
    ctx.beginPath();
    for (let i = 0; i <= sides; i++) {
      const a = rot + (i / sides) * Math.PI * 2 - Math.PI / 2;
      const x = cx + Math.cos(a) * r;
      const y = cy + Math.sin(a) * r;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }
  ctx.shadowBlur = 0;
  ctx.fillStyle = rgba(col(o, 2), 0.6 + s.pulse * 0.4);
  ctx.beginPath();
  ctx.arc(cx, cy, 3 + s.pulse * 5, 0, Math.PI * 2);
  ctx.fill();
}

const DRAW: Record<VisualizerScene, (st: State, ctx: Ctx) => void> = {
  bars, radial, orbit, wave, aurora, nebula, crystal, matrix, phosphor, liquid, geometry,
};

/** Draws one frame. `mem` keeps per-scene state between frames. */
export function drawScene(ctx: Ctx, w: number, h: number, s: Smoother, t: number, dt: number, o: SceneOptions, mem: any) {
  if (o.scene !== "phosphor" || mem.scene !== o.scene) ctx.clearRect(0, 0, w, h);
  if (mem.scene !== o.scene) {
    for (const k of Object.keys(mem)) delete mem[k];
    mem.scene = o.scene;
  }
  if (o.dark && o.scene !== "phosphor") {
    ctx.fillStyle = "rgba(8,8,12,0.55)";
    ctx.fillRect(0, 0, w, h);
  }
  (DRAW[o.scene] ?? bars)({ s, t, dt, w, h, o, mem }, ctx);
}
