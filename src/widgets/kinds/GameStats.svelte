<script lang="ts">
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { bytes } from "../../lib/format";
  import { gpu, ping } from "../shared.svelte";
  let { cfg, width }: KindProps = $props();
  $effect(() => gpu.use());
  const host = $derived((cfg.host ?? "1.1.1.1").trim() || "1.1.1.1");
  $effect(() => ping.use(host, 3));
  const m = $derived(live.metrics);
  const pings = $derived(ping.results[host] ?? []);
  const last = $derived(pings.length ? pings[pings.length - 1] : null);
  const tiles = $derived([
    { l: "CPU", v: m ? `${Math.round(m.cpu)}%` : "–", f: (m?.cpu ?? 0) / 100, c: "#0a84ff" },
    { l: "GPU", v: m?.gpu != null ? `${Math.round(m.gpu)}%` : "–", f: (m?.gpu ?? 0) / 100, c: "#bf5af2" },
    { l: "GPU °C", v: gpu.data?.temperature != null ? `${Math.round(gpu.data.temperature)}°` : "–", f: (gpu.data?.temperature ?? 0) / (gpu.data?.temperatureMax ?? 90), c: "#ff9f0a" },
    { l: "RAM", v: m ? bytes(m.memUsed, 1) : "–", f: m?.memTotal ? m.memUsed / m.memTotal : 0, c: "#30d158" },
    { l: "VRAM", v: m?.gpuMemUsed != null ? bytes(m.gpuMemUsed, 1) : "–", f: m?.gpuMemUsed && gpu.data?.vramTotal ? m.gpuMemUsed / gpu.data.vramTotal : 0, c: "#64d2ff" },
    { l: "Ping", v: last != null ? `${last} ms` : pings.length ? "Lost" : "–", f: last != null ? Math.min(1, last / 150) : 0, c: last == null ? "#ff453a" : last < 50 ? "#30d158" : last < 100 ? "#ff9f0a" : "#ff453a" },
  ]);
  const cols = $derived(width >= 600 ? 6 : 3);
</script>

<div class="gs" style="grid-template-columns:repeat({cols}, 1fr)">
  {#each tiles as t}
    <div class="t" style="--c:{t.c}">
      <span class="l">{t.l}</span>
      <b>{t.v}</b>
      <div class="bar"><i style="width:{Math.min(100, t.f * 100)}%"></i></div>
    </div>
  {/each}
</div>

<style>
  .gs {
    height: 100%;
    padding: 12px;
    display: grid;
    gap: 8px;
    align-content: center;
  }
  .t {
    display: flex;
    flex-direction: column;
    gap: 2px;
    background: var(--fill);
    border-radius: 10px;
    padding: 7px 9px;
    min-width: 0;
  }
  .l {
    font-size: 10px;
    font-weight: 700;
    color: var(--c);
    letter-spacing: 0.04em;
  }
  b {
    font-size: 15px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .bar {
    height: 3px;
    border-radius: 2px;
    background: var(--fill-2);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--c);
    transition: width 0.6s;
  }
</style>
