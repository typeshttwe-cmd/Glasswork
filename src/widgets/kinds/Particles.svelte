<script lang="ts">
  import { onMount } from "svelte";
  import type { KindProps } from "../props";
  import { audio } from "../../lib/audio.svelte";
  let { cfg }: KindProps = $props();
  let canvas: HTMLCanvasElement;
  let mouse = { x: -1, y: -1 };
  onMount(() => {
    const ctx = canvas.getContext("2d")!;
    const dpr = Math.min(1.5, devicePixelRatio || 1);
    let w = 0,
      h = 0;
    const ro = new ResizeObserver(() => {
      const r = canvas.getBoundingClientRect();
      w = r.width;
      h = r.height;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    });
    ro.observe(canvas);
    const n = Math.max(20, Math.min(300, cfg.count ?? 90));
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#0a84ff";
    const ps = Array.from({ length: n }, () => ({ x: Math.random(), y: Math.random(), vx: (Math.random() - 0.5) * 0.0008, vy: (Math.random() - 0.5) * 0.0008, r: 0.6 + Math.random() * 1.8, hue: Math.random() }));
    const stopAudio = cfg.music ? audio.use() : null;
    let raf = 0;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      if (document.hidden || document.documentElement.dataset.hidden || !w) return;
      const boost = cfg.music ? 1 + (audio.frame.lo / 255) * 3 : 1;
      ctx.clearRect(0, 0, w, h);
      for (const p of ps) {
        if (mouse.x >= 0) {
          const dx = mouse.x - p.x * w;
          const dy = mouse.y - p.y * h;
          const d2 = dx * dx + dy * dy;
          if (d2 < 120 * 120) {
            p.vx += (dx / w) * 0.00025;
            p.vy += (dy / h) * 0.00025;
          }
        }
        p.vx *= 0.99;
        p.vy *= 0.99;
        p.vx += (Math.random() - 0.5) * 0.00005;
        p.vy += (Math.random() - 0.5) * 0.00005;
        p.x = (p.x + p.vx * boost + 1) % 1;
        p.y = (p.y + p.vy * boost + 1) % 1;
        ctx.fillStyle = p.hue > 0.7 ? "rgba(255,255,255,0.8)" : accent;
        ctx.globalAlpha = 0.5 + p.hue * 0.5;
        ctx.beginPath();
        ctx.arc(p.x * w, p.y * h, p.r * (cfg.music ? 0.8 + (audio.frame.l / 255) : 1), 0, Math.PI * 2);
        ctx.fill();
      }
      // Faint links between close neighbours.
      ctx.globalAlpha = 1;
      ctx.strokeStyle = "rgba(255,255,255,0.07)";
      ctx.beginPath();
      for (let i = 0; i < ps.length; i += 2)
        for (let j = i + 1; j < Math.min(ps.length, i + 14); j++) {
          const dx = (ps[i].x - ps[j].x) * w;
          const dy = (ps[i].y - ps[j].y) * h;
          if (dx * dx + dy * dy < 55 * 55) {
            ctx.moveTo(ps[i].x * w, ps[i].y * h);
            ctx.lineTo(ps[j].x * w, ps[j].y * h);
          }
        }
      ctx.stroke();
    };
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      stopAudio?.();
    };
  });
  function move(e: PointerEvent) {
    const r = canvas.getBoundingClientRect();
    mouse = { x: e.clientX - r.left, y: e.clientY - r.top };
  }
</script>

<canvas bind:this={canvas} data-interactive onpointermove={move} onpointerleave={() => (mouse = { x: -1, y: -1 })}></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border-radius: inherit;
  }
</style>
