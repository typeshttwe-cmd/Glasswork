// Reports the interactive areas of an overlay window to Rust, which makes
// everything else click-through.
import { setHitRegions, type Rect } from "./api";

let last = "";

export function reportRegions(els: (Element | null | undefined)[], pad = 0, extra: Rect[] = []) {
  const rects: Rect[] = [...extra];
  for (const el of els) {
    if (!el) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) continue;
    rects.push({ x: r.left - pad, y: r.top - pad, w: r.width + pad * 2, h: r.height + pad * 2 });
  }
  const key = JSON.stringify(rects.map((r) => [Math.round(r.x), Math.round(r.y), Math.round(r.w), Math.round(r.h)]));
  if (key === last) return;
  last = key;
  setHitRegions(rects);
}
