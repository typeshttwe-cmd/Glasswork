<script lang="ts">
  // A ripple-tank simulation (two height buffers) shaded as glossy liquid.
  // Runs at a low internal resolution and stops when the surface is still.
  import { onMount } from "svelte";
  import type { KindProps } from "../props";
  let { cfg }: KindProps = $props();
  let canvas: HTMLCanvasElement;
  const color = $derived(cfg.color ?? "#0a84ff");
  let poke: (x: number, y: number, s: number) => void = () => {};
  onMount(() => {
    const ctx = canvas.getContext("2d")!;
    const S = 4;
    let W = 0,
      H = 0;
    let a = new Float32Array(0),
      b = new Float32Array(0);
    let img: ImageData;
    let raf = 0;
    let energy = 0;
    let rgb = [10, 132, 255];
    const resize = () => {
      const r = canvas.getBoundingClientRect();
      W = Math.max(8, Math.floor(r.width / S));
      H = Math.max(8, Math.floor(r.height / S));
      canvas.width = W;
      canvas.height = H;
      a = new Float32Array(W * H);
      b = new Float32Array(W * H);
      img = ctx.createImageData(W, H);
      render();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);
    function render() {
      const d = img.data;
      const c = color;
      const n = parseInt(c.slice(1, 7), 16);
      rgb = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
      for (let y = 0; y < H; y++)
        for (let x = 0; x < W; x++) {
          const i = y * W + x;
          const dx = (a[i - 1] ?? 0) - (a[i + 1] ?? 0);
          const dy = (a[i - W] ?? 0) - (a[i + W] ?? 0);
          const shade = Math.max(-1, Math.min(1, (dx + dy) * 0.04));
          const depth = 0.75 + 0.25 * (y / H);
          const spec = Math.max(0, shade) ** 3 * 255;
          const k = i * 4;
          d[k] = Math.min(255, rgb[0] * depth * (1 + shade * 0.5) + spec);
          d[k + 1] = Math.min(255, rgb[1] * depth * (1 + shade * 0.5) + spec);
          d[k + 2] = Math.min(255, rgb[2] * depth * (1 + shade * 0.5) + spec);
          d[k + 3] = 235;
        }
      ctx.putImageData(img, 0, 0);
    }
    function step() {
      energy = 0;
      for (let y = 1; y < H - 1; y++)
        for (let x = 1; x < W - 1; x++) {
          const i = y * W + x;
          const v = (a[i - 1] + a[i + 1] + a[i - W] + a[i + W]) / 2 - b[i];
          b[i] = v * 0.975;
          energy += Math.abs(b[i]);
        }
      [a, b] = [b, a];
    }
    function loop() {
      step();
      step();
      render();
      if (energy > W * H * 0.002 && !document.documentElement.dataset.hidden) raf = requestAnimationFrame(loop);
      else raf = 0;
    }
    poke = (fx, fy, s) => {
      const x = Math.floor(fx * W);
      const y = Math.floor(fy * H);
      for (let dy = -2; dy <= 2; dy++)
        for (let dx = -2; dx <= 2; dx++) {
          const i = (y + dy) * W + (x + dx);
          if (i > 0 && i < a.length) a[i] += s;
        }
      if (!raf) raf = requestAnimationFrame(loop);
    };
    // A gentle drop now and then so it never looks frozen.
    const drip = setInterval(() => {
      if (!document.documentElement.dataset.hidden) poke(Math.random(), Math.random(), 60);
    }, 4000);
    $effect.root(() => {
      $effect(() => {
        void color;
        if (img) render();
      });
    });
    return () => {
      clearInterval(drip);
      cancelAnimationFrame(raf);
      ro.disconnect();
    };
  });
  let lastMove = 0;
  function move(e: PointerEvent) {
    const now = performance.now();
    if (now - lastMove < 30) return;
    lastMove = now;
    const r = canvas.getBoundingClientRect();
    poke((e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height, 25);
  }
  function down(e: PointerEvent) {
    const r = canvas.getBoundingClientRect();
    poke((e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height, 160);
  }
</script>

<canvas bind:this={canvas} data-interactive onpointermove={move} onpointerdown={down}></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    image-rendering: auto;
    cursor: crosshair;
  }
</style>
