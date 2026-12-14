// One small, pre-blurred copy of the desktop wallpaper per window, for
// surfaces that should read as frosted glass over what is behind them.
// Overlay windows cannot blur what is under them, so they paint this copy,
// aligned to the screen, under their own glass. No live filters: once made,
// it costs nothing to composite.
import { inApp, wallpaperUrl } from "./api";
import { live } from "./live.svelte";

class Frosted {
  url = $state<string | null>(null);
  private started = false;
  private key = "";
  private last: string | null = null;

  /** Starts following the wallpaper (once per window). */
  use() {
    if (this.started || !inApp) return;
    this.started = true;
    $effect.root(() => {
      $effect(() => {
        const s = live.settings;
        const key = s ? `${s.wallpaper.mode}|${s.wallpaper.staticPath}|${s.wallpaper.animatedPath}` : "";
        if (!key || key === this.key) return;
        this.key = key;
        this.load();
      });
    });
  }

  /** Makes the blurred copy at a quarter of the screen size. */
  private load() {
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      const W = Math.max(64, Math.round(screen.width / 4));
      const H = Math.max(64, Math.round(screen.height / 4));
      const c = document.createElement("canvas");
      c.width = W;
      c.height = H;
      const ctx = c.getContext("2d");
      if (!ctx) return;
      // Cover-fit, drawn oversize so the blur has no dark edges.
      const scale = Math.max(W / img.width, H / img.height) * 1.08;
      const dw = img.width * scale, dh = img.height * scale;
      ctx.filter = "blur(9px) saturate(1.7)";
      ctx.drawImage(img, (W - dw) / 2, (H - dh) / 2, dw, dh);
      c.toBlob((b) => {
        if (!b) return;
        if (this.last) URL.revokeObjectURL(this.last);
        this.last = this.url = URL.createObjectURL(b);
      }, "image/jpeg", 0.9);
    };
    img.src = wallpaperUrl(Date.now());
  }
}

export const frosted = new Frosted();
