<script lang="ts">
  // Click the left half to shake the snow, the right half to switch the
  // light on or off. Snow settles and the loop stops when everything rests.
  import { onMount } from "svelte";
  import type { KindProps } from "../props";
  import { rng } from "../shared.svelte";
  let { variant, cfg, save }: KindProps = $props();
  let canvas: HTMLCanvasElement;
  let light = $derived(cfg.light ?? true);
  let shake: () => void = () => {};
  onMount(() => {
    const ctx = canvas.getContext("2d")!;
    const r = rng(7);
    const N = 160;
    const flakes = Array.from({ length: N }, () => ({ x: r(), y: 0.55 + r() * 0.4, vx: 0, vy: 0, s: 0.6 + r() * 1.6, rest: true }));
    let raf = 0;
    let running = false;
    let w = 0,
      h = 0;
    const dpr = Math.min(2, devicePixelRatio || 1);
    const ro = new ResizeObserver(() => {
      const b = canvas.getBoundingClientRect();
      w = b.width;
      h = b.height;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      draw();
    });
    ro.observe(canvas);
    // Flakes live inside the circle of the globe.
    const inside = (x: number, y: number) => (x - 0.5) ** 2 + (y - 0.5) ** 2 < 0.36 ** 2;
    function step(dt: number) {
      let moving = 0;
      for (const f of flakes) {
        if (f.rest) continue;
        moving++;
        f.vy += 0.018 * dt;
        f.vx *= 0.985;
        f.vy *= 0.97;
        f.x += (f.vx + Math.sin(performance.now() / 600 + f.s * 9) * 0.0006) * dt;
        f.y += f.vy * 0.06 * dt;
        const floor = 0.5 + Math.sqrt(Math.max(0, 0.36 ** 2 - (f.x - 0.5) ** 2)) * 0.62;
        if (f.y >= floor) {
          f.y = floor - r() * 0.02;
          f.rest = true;
        }
        if (!inside(f.x, f.y)) {
          f.x = 0.5 + (f.x - 0.5) * 0.95;
          f.vx = -f.vx;
        }
      }
      return moving;
    }
    function draw() {
      const R = Math.min(w, h) * 0.36 / 0.72;
      const cx = w / 2;
      const cy = h * 0.47;
      ctx.clearRect(0, 0, w, h);
      // Base
      ctx.fillStyle = "#5b3a26";
      ctx.beginPath();
      ctx.ellipse(cx, cy + R * 0.98, R * 0.78, R * 0.2, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#7a4e33";
      ctx.fillRect(cx - R * 0.78, cy + R * 0.82, R * 1.56, R * 0.16);
      // Glass
      const sky = ctx.createRadialGradient(cx, cy - R * 0.3, R * 0.1, cx, cy, R);
      const pal = variant === "forest" ? ["#1d3b2a", "#0c1d14"] : variant === "aurora" ? ["#18305a", "#070d22"] : ["#1b2550", "#0a0f26"];
      sky.addColorStop(0, light ? pal[0] : "#0a0b12");
      sky.addColorStop(1, light ? pal[1] : "#040408");
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, R, 0, Math.PI * 2);
      ctx.clip();
      ctx.fillStyle = sky;
      ctx.fillRect(cx - R, cy - R, R * 2, R * 2);
      if (variant === "aurora" && light) {
        const g = ctx.createLinearGradient(0, cy - R, 0, cy);
        g.addColorStop(0, "rgba(80,255,180,0)");
        g.addColorStop(0.5, "rgba(80,255,180,0.28)");
        g.addColorStop(1, "rgba(120,120,255,0)");
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.moveTo(cx - R, cy - R * 0.2);
        ctx.quadraticCurveTo(cx, cy - R * 0.9, cx + R, cy - R * 0.4);
        ctx.lineTo(cx + R, cy);
        ctx.lineTo(cx - R, cy);
        ctx.fill();
      }
      // Ground and scene
      ctx.fillStyle = "#e9eef7";
      ctx.beginPath();
      ctx.ellipse(cx, cy + R * 0.72, R * 1.1, R * 0.32, 0, 0, Math.PI * 2);
      ctx.fill();
      if (variant === "forest") {
        for (const [dx, s] of [[-0.35, 0.8], [0, 1.1], [0.32, 0.9]] as const) {
          ctx.fillStyle = "#2e6b45";
          ctx.beginPath();
          ctx.moveTo(cx + dx * R, cy + R * (0.55 - 0.7 * s));
          ctx.lineTo(cx + dx * R - R * 0.18 * s, cy + R * 0.58);
          ctx.lineTo(cx + dx * R + R * 0.18 * s, cy + R * 0.58);
          ctx.fill();
        }
      } else {
        // A small house with a lit window.
        ctx.fillStyle = "#6b4a3a";
        ctx.fillRect(cx - R * 0.22, cy + R * 0.22, R * 0.44, R * 0.36);
        ctx.fillStyle = "#3b2a24";
        ctx.beginPath();
        ctx.moveTo(cx - R * 0.3, cy + R * 0.24);
        ctx.lineTo(cx, cy - R * 0.05);
        ctx.lineTo(cx + R * 0.3, cy + R * 0.24);
        ctx.fill();
        ctx.fillStyle = light ? "#ffd36e" : "#2a2a30";
        if (light) {
          ctx.shadowColor = "#ffb340";
          ctx.shadowBlur = 14;
        }
        ctx.fillRect(cx - R * 0.08, cy + R * 0.32, R * 0.16, R * 0.12);
        ctx.shadowBlur = 0;
      }
      // Snow
      ctx.fillStyle = "rgba(255,255,255,0.92)";
      for (const f of flakes) {
        const x = cx + (f.x - 0.5) * R * 2 / 0.72;
        const y = cy + (f.y - 0.5) * R * 2 / 0.72;
        ctx.beginPath();
        ctx.arc(x, y, f.s * (R / 90), 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
      // Glass highlight
      const hl = ctx.createLinearGradient(cx - R, cy - R, cx + R, cy + R);
      hl.addColorStop(0, "rgba(255,255,255,0.35)");
      hl.addColorStop(0.4, "rgba(255,255,255,0.02)");
      ctx.strokeStyle = hl;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(cx, cy, R, 0, Math.PI * 2);
      ctx.stroke();
      ctx.fillStyle = "rgba(255,255,255,0.12)";
      ctx.beginPath();
      ctx.ellipse(cx - R * 0.45, cy - R * 0.5, R * 0.18, R * 0.08, -0.7, 0, Math.PI * 2);
      ctx.fill();
    }
    let last = performance.now();
    function loop(now: number) {
      const dt = Math.min(3, (now - last) / 16.7);
      last = now;
      const moving = step(dt);
      draw();
      if (moving > 0 && !document.documentElement.dataset.hidden) raf = requestAnimationFrame(loop);
      else running = false;
    }
    shake = () => {
      for (const f of flakes) {
        f.rest = false;
        f.vx = (r() - 0.5) * 0.02;
        f.vy = -(0.5 + r() * 1.2);
        f.y = Math.min(f.y, 0.75);
      }
      if (!running) {
        running = true;
        last = performance.now();
        raf = requestAnimationFrame(loop);
      }
    };
    $effect.root(() => {
      $effect(() => {
        void light;
        void variant;
        draw();
      });
    });
    shake();
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
    };
  });
  function click(e: MouseEvent) {
    const b = (e.currentTarget as HTMLElement).getBoundingClientRect();
    if (e.clientX - b.left < b.width / 2) shake();
    else save({ light: !light });
  }
</script>

<button class="sg" data-interactive onclick={click} aria-label="Shake the snow globe or switch its light">
  <canvas bind:this={canvas}></canvas>
</button>

<style>
  .sg {
    all: unset;
    position: absolute;
    inset: 0;
    cursor: pointer;
  }
  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }
</style>
