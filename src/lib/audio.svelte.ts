// Shared audio frames for every visualizer on a page. Rust captures and
// analyzes the sound once; each page subscribes once, however many
// visualizers it shows. The latest frame lives in a plain object so canvas
// loops can read it every animation frame without reactive overhead.
import { call, inApp, on, type AudioFrame } from "./api";

const EMPTY: AudioFrame = { b: new Array(64).fill(0), w: new Array(128).fill(128), l: 0, lo: 0, mid: 0, hi: 0, beat: false };

class AudioFeed {
  frame: AudioFrame = EMPTY;
  /** performance.now() of the last frame, to tell silence from no data. */
  at = 0;
  /** Beat counter: visualizers compare it to react once per beat. */
  beats = 0;
  error = $state<string | null>(null);
  private users = new Map<number, string>();
  private seq = 0;
  private started = false;
  private sent = "";
  private fake: number | undefined;

  private start() {
    if (this.started) return;
    this.started = true;
    if (!inApp) {
      // Design preview in a browser: a synthetic signal so scenes move.
      let t = 0;
      this.fake = window.setInterval(() => {
        t += 1 / 30;
        const kick = Math.max(0, Math.sin(t * Math.PI * 2 * 2)) ** 8;
        const b = Array.from({ length: 64 }, (_, i) => Math.round(255 * Math.min(1, (0.55 + 0.4 * Math.sin(t * 3 + i * 0.35)) * (1 - i / 90) * (i < 8 ? 0.6 + kick * 0.5 : 1))));
        const w = Array.from({ length: 128 }, (_, i) => Math.round(128 + 90 * Math.sin(i * 0.3 + t * 9) * (0.5 + kick / 2)));
        const beat = kick > 0.9;
        this.push({ b, w, l: 150 + Math.round(kick * 80), lo: Math.round(150 + kick * 100), mid: 140, hi: 90, beat });
      }, 33);
      return;
    }
    on<AudioFrame>("audio-frame", (f) => this.push(f));
    on<string>("audio-error", (e) => (this.error = e));
  }

  private push(f: AudioFrame) {
    this.frame = f;
    this.at = performance.now();
    if (f.beat) this.beats++;
  }

  private sync() {
    if (!inApp) return;
    const sources = [...this.users.values()];
    const want = sources.length === 0 ? "off" : sources.every((s) => s === "mic") ? "mic" : "system";
    if (want === this.sent) return;
    this.sent = want;
    call("audio_listen", { on: want !== "off", source: want === "off" ? null : want }).catch(() => {});
    if (want === "off") this.frame = EMPTY;
  }

  /** Starts receiving frames; call the returned function to stop. */
  use(source: "system" | "mic" = "system"): () => void {
    this.start();
    const id = ++this.seq;
    this.users.set(id, source);
    this.sync();
    return () => {
      this.users.delete(id);
      this.sync();
    };
  }
}

export const audio = new AudioFeed();
