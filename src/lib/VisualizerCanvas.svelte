<script lang="ts">
  // A live music visualizer. Takes the user's Visualizer Studio settings,
  // with optional per-widget overrides. Draws only while the page is on
  // screen and the canvas is visible; listens to sound only meanwhile.
  import { onMount } from "svelte";
  import { live } from "./live.svelte";
  import { audio } from "./audio.svelte";
  import { dominantColor } from "./color";
  import { drawScene, PALETTES, Smoother, type SceneOptions } from "./visualizer";
  import type { VisualizerScene, VisualizerSettings } from "./api";

  let {
    scene = "",
    palette = "",
    override = {},
    paused = false,
    showArt = true,
  }: { scene?: string; palette?: string; override?: Partial<VisualizerSettings>; paused?: boolean; showArt?: boolean } = $props();

  const DEFAULTS: VisualizerSettings = { scene: "bars", palette: "album", colors: [], sensitivity: 1.2, speed: 1, smoothing: 0.6, source: "system", background: "transparent", glow: true, mirror: false, opacity: 1 };
  const vs = $derived<VisualizerSettings>({ ...DEFAULTS, ...(live.settings?.visualizer ?? {}), ...override, ...(scene ? { scene: scene as VisualizerScene } : {}), ...(palette ? { palette: palette as any } : {}) });

  let canvas: HTMLCanvasElement;
  let albumColor = $state("#0a84ff");
  let artImg: HTMLImageElement | null = null;

  $effect(() => {
    const a = live.art;
    if (!a) {
      artImg = null;
      return;
    }
    dominantColor(a).then((c) => (albumColor = c));
    const img = new Image();
    img.src = a;
    artImg = img;
  });

  const accent = () => getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#0a84ff";
  const colors = $derived.by(() => {
    if (vs.palette === "custom" && vs.colors.length) return vs.colors;
    if (vs.palette === "album") return [albumColor, mix(albumColor), "#ffffff"];
    if (vs.palette === "accent") {
      const a = accent();
      return [a, mix(a), "#ffffff"];
    }
    return PALETTES[vs.palette] ?? PALETTES.ocean;
  });
  // A lighter companion color.
  function mix(c: string): string {
    const p = c.startsWith("rgb") ? (c.match(/[\d.]+/g) ?? []).map(Number) : [1, 3, 5].map((i) => parseInt(c.replace("#", "").slice(i - 1, i + 1), 16));
    const [r, g, b] = p.map((v) => Math.round(v + (255 - v) * 0.45));
    return `rgb(${r} ${g} ${b})`;
  }

  // The listening source follows the settings; re-subscribe on change.
  $effect(() => {
    const src = vs.source;
    if (paused) return;
    return audio.use(src);
  });

  onMount(() => {
    const ctx = canvas.getContext("2d")!;
    const s = new Smoother();
    const mem: any = {};
    let raf = 0;
    let last = performance.now();
    let t0 = last;
    let visible = true;
    let w = 0,
      h = 0;
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);

    const ro = new ResizeObserver(() => {
      const r = canvas.getBoundingClientRect();
      w = Math.max(1, Math.round(r.width));
      h = Math.max(1, Math.round(r.height));
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    });
    ro.observe(canvas);
    const io = new IntersectionObserver((e) => (visible = e[0]?.isIntersecting ?? true));
    io.observe(canvas);

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      const hidden = document.hidden || !!document.documentElement.dataset.hidden || !visible || paused;
      if (hidden || w < 2) {
        last = now;
        return;
      }
      const dt = Math.min(0.1, (now - last) / 1000);
      // ~60 fps cap on high refresh displays to save power.
      if (dt < 1 / 64) return;
      last = now;
      const o: SceneOptions = {
        scene: vs.scene,
        colors,
        sensitivity: vs.sensitivity,
        speed: vs.speed,
        glow: vs.glow,
        mirror: vs.mirror,
        dark: vs.background === "dark",
        art: showArt ? artImg : null,
      };
      s.step(audio.frame, audio.beats, dt * (1.6 - vs.smoothing), vs.sensitivity);
      drawScene(ctx, w, h, s, ((now - t0) / 1000) * 1, dt, o, mem);
    };
    raf = requestAnimationFrame(frame);
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      io.disconnect();
    };
  });
</script>

<div class="viz" style="opacity:{vs.opacity}" class:album={vs.background === "album" && live.art}>
  {#if vs.background === "album" && live.art}<div class="bg" style="background-image:url({live.art})"></div>{/if}
  <canvas bind:this={canvas}></canvas>
</div>

<style>
  .viz {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
  }
  .bg {
    position: absolute;
    inset: -20%;
    background-size: cover;
    background-position: center;
    filter: blur(28px) saturate(1.4) brightness(0.55);
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }
</style>
