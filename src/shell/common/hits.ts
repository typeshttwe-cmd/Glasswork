// Keeps the bar overlay's click-through regions current: every element
// marked `data-hit` takes the mouse, everything else passes clicks to the
// apps below. Re-measured on DOM, size and animation changes.

import { reportRegions } from "../../lib/regions";

export function trackHits(root: HTMLElement): () => void {
  let raf = 0;
  let until = 0;
  const measure = () => {
    raf = 0;
    reportRegions(Array.from(root.querySelectorAll("[data-hit]")));
    // Keep measuring while something animates.
    if (performance.now() < until) raf = requestAnimationFrame(measure);
  };
  const kick = (ms = 700) => {
    until = Math.max(until, performance.now() + ms);
    if (!raf) raf = requestAnimationFrame(measure);
  };
  const mo = new MutationObserver(() => kick());
  mo.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["class", "style", "data-hit"] });
  const ro = new ResizeObserver(() => kick());
  ro.observe(root);
  root.addEventListener("transitionrun", () => kick(), true);
  root.addEventListener("animationstart", () => kick(1200), true);
  window.addEventListener("resize", () => kick());
  const iv = setInterval(() => kick(50), 1500);
  kick();
  return () => {
    mo.disconnect();
    ro.disconnect();
    clearInterval(iv);
    if (raf) cancelAnimationFrame(raf);
  };
}

/** Physical-pixel rectangle (from Rust) to CSS px in this window. */
export function toCss(r: [number, number, number, number]) {
  const d = window.devicePixelRatio || 1;
  return { x: r[0] / d - window.screenX, y: r[1] / d - window.screenY, w: r[2] / d, h: r[3] / d };
}
