// Rolling history of the metrics Rust pushes, for widget sparklines.
import { untrack } from "svelte";
import { live } from "../lib/live.svelte";

const N = 60;

class History {
  cpu = $state<number[]>([]);
  gpu = $state<number[]>([]);
  mem = $state<number[]>([]);
  down = $state<number[]>([]);
  up = $state<number[]>([]);
  /** Bytes received and sent since the widgets layer started. */
  rx = $state(0);
  tx = $state(0);
  peakDown = $state(0);
  peakUp = $state(0);
  since = Date.now();
  private last = 0;

  constructor() {
    $effect.root(() => {
      $effect(() => {
        const m = live.metrics;
        if (!m) return;
        // Only the new sample triggers this; the series are written, not tracked.
        untrack(() => this.add(m));
      });
    });
  }

  private add(m: NonNullable<typeof live.metrics>) {
    const push = (a: number[], v: number) => [...a.slice(-(N - 1)), v];
    this.cpu = push(this.cpu, m.cpu);
    this.gpu = push(this.gpu, m.gpu ?? 0);
    this.mem = push(this.mem, m.memTotal ? (m.memUsed / m.memTotal) * 100 : 0);
    this.down = push(this.down, m.netDown);
    this.up = push(this.up, m.netUp);
    const now = performance.now();
    if (this.last) {
      const dt = Math.min(10, (now - this.last) / 1000);
      this.rx += m.netDown * dt;
      this.tx += m.netUp * dt;
    }
    this.last = now;
    this.peakDown = Math.max(this.peakDown, m.netDown);
    this.peakUp = Math.max(this.peakUp, m.netUp);
  }
}

export const history = new History();

/** SVG path for a sparkline. `max` defaults to 100 (percent series). */
export function sparkPath(
  values: number[],
  w: number,
  h: number,
  max = 100,
  fill = false,
): string {
  if (values.length < 2) return "";
  const top = Math.max(max, 1e-6);
  const step = w / (N - 1);
  const off = (N - values.length) * step;
  const pts = values.map((v, i) => [
    off + i * step,
    h - (Math.min(v, top) / top) * (h - 2) - 1,
  ]);
  let d = `M${pts[0][0].toFixed(1)},${pts[0][1].toFixed(1)}`;
  for (let i = 1; i < pts.length; i++) {
    const [x0, y0] = pts[i - 1];
    const [x1, y1] = pts[i];
    const cx = (x0 + x1) / 2;
    d += ` C${cx.toFixed(1)},${y0.toFixed(1)} ${cx.toFixed(1)},${y1.toFixed(1)} ${x1.toFixed(1)},${y1.toFixed(1)}`;
  }
  if (fill)
    d += ` L${pts[pts.length - 1][0].toFixed(1)},${h} L${pts[0][0].toFixed(1)},${h} Z`;
  return d;
}
