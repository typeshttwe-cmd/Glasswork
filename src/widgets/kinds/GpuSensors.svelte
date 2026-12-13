<script lang="ts">
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { bytes } from "../../lib/format";
  import { gpu } from "../shared.svelte";
  import { sparkPath } from "../history.svelte";
  let { cfg, width, height }: KindProps = $props();
  $effect(() => gpu.use());
  const d = $derived(gpu.data);
  const f = $derived(!!cfg.fahrenheit);
  const conv = (c: number) => (f ? c * 1.8 + 32 : c);
  const temp = $derived(d?.temperature != null ? Math.round(conv(d.temperature)) : null);
  const max = $derived(d?.temperatureMax ?? 90);
  const frac = $derived(d?.temperature != null ? Math.min(1, d.temperature / max) : 0);
  const color = $derived(frac > 0.85 ? "#ff453a" : frac > 0.7 ? "#ff9f0a" : "#30d158");
  const vramUsed = $derived(live.metrics?.gpuMemUsed ?? null);
  const vramTotal = $derived(d?.vramTotal ?? null);
  const wide = $derived(width >= 300);
  const R = 40;
  const ARC = Math.PI * R * 1.5;
  const gw = $derived(width - 28);
</script>

<div class="gs">
  <span class="wlabel">GPU</span>
  <div class="main" class:wide>
    <div class="gauge">
      <svg viewBox="-50 -50 100 92">
        <circle r={R} class="track" stroke-dasharray="{ARC} 999" transform="rotate(135)" />
        <circle r={R} class="val" stroke={color} stroke-dasharray="{ARC * frac} 999" transform="rotate(135)" />
      </svg>
      <div class="v">
        <b>{temp ?? "–"}<small>{f ? "°F" : "°C"}</small></b>
        <span class="tertiary">{temp == null ? "No sensor" : "Temperature"}</span>
      </div>
    </div>
    {#if wide || height >= 260}
      <div class="stats">
        <div><span class="tertiary">Load</span><b>{live.metrics?.gpu != null ? `${Math.round(live.metrics.gpu)}%` : "–"}</b></div>
        <div><span class="tertiary">Memory</span><b>{vramUsed != null ? bytes(vramUsed) : "–"}{vramTotal ? ` / ${bytes(vramTotal, 0)}` : ""}</b></div>
        <div><span class="tertiary">Fan</span><b>{d?.fanRpm == null ? "–" : d.fanRpm > 0 ? `${d.fanRpm} rpm` : "Stopped"}</b></div>
        <div><span class="tertiary">Power</span><b>{d?.power != null ? `${Math.round(d.power)}%` : "–"}</b></div>
      </div>
    {/if}
  </div>
  {#if height >= 260 && gpu.history.length > 1}
    <svg width={gw} height="36" viewBox="0 0 {gw} 36" preserveAspectRatio="none">
      <path d={sparkPath(gpu.history, gw, 36, max)} stroke={color} stroke-width="1.6" fill="none" />
    </svg>
  {/if}
</div>

<style>
  .gs {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
  }
  .main.wide {
    flex-direction: row;
    justify-content: space-around;
  }
  .gauge {
    position: relative;
    width: min(120px, 100%);
    aspect-ratio: 100 / 92;
  }
  svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .track,
  .val {
    fill: none;
    stroke-width: 8;
    stroke-linecap: round;
  }
  .track {
    stroke: var(--fill-2);
  }
  .val {
    transition: stroke-dasharray 0.8s;
  }
  .v {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    font-size: 10.5px;
  }
  .v b {
    font-size: 26px;
    font-weight: 600;
  }
  .v small {
    font-size: 13px;
    color: var(--text-2);
  }
  .stats {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 14px;
    font-size: 11px;
  }
  .stats div {
    display: flex;
    flex-direction: column;
  }
  .stats b {
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>
