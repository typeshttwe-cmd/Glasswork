// Picks a vivid dominant color from an image (album art) for accents.
const cache = new Map<string, string>();

export function dominantColor(src: string): Promise<string> {
  const hit = cache.get(src);
  if (hit) return Promise.resolve(hit);
  return new Promise((resolve) => {
    const img = new Image();
    // gw.localhost answers with CORS headers; without this the canvas is
    // tainted and getImageData throws.
    img.crossOrigin = "anonymous";
    img.onerror = () => resolve("#ffffff");
    img.onload = () => {
      try {
      const c = document.createElement("canvas");
      c.width = c.height = 24;
      const ctx = c.getContext("2d", { willReadFrequently: true });
      if (!ctx) return resolve("#ffffff");
      ctx.drawImage(img, 0, 0, 24, 24);
      const d = ctx.getImageData(0, 0, 24, 24).data;
      let best = { score: -1, r: 255, g: 255, b: 255 };
      for (let i = 0; i < d.length; i += 4) {
        const r = d[i], g = d[i + 1], b = d[i + 2];
        const max = Math.max(r, g, b), min = Math.min(r, g, b);
        const sat = max === 0 ? 0 : (max - min) / max;
        const light = max / 255;
        const score = sat * 1.4 + (light > 0.25 && light < 0.95 ? 0.6 : 0) - Math.abs(light - 0.7) * 0.4;
        if (score > best.score) best = { score, r, g, b };
      }
      // Lift dark colors so they read on black.
      const lift = (v: number) => Math.round(Math.min(255, v + (255 - v) * 0.22));
      const col = `rgb(${lift(best.r)} ${lift(best.g)} ${lift(best.b)})`;
      cache.set(src, col);
      resolve(col);
      } catch {
        resolve("#ffffff");
      }
    };
    img.onerror = () => resolve("#ffffff");
    img.src = src;
  });
}
