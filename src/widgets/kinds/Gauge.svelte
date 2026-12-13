<script lang="ts">
  import { onMount } from "svelte";
  import { call, inApp } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { bytes } from "../../lib/format";
  import { history, sparkPath } from "../history.svelte";
  import Ring from "./Ring.svelte";

  let { kind, cfg, width, height }: { kind: "cpu" | "gpu" | "memory"; cfg: any; width: number; height: number } = $props();
  let names = $state<{ cpu: string; gpu: string; cores: number } | null>(null);

  onMount(async () => {
    const r = await call<any>("get_runtime");
    names = { cpu: r?.cpu ?? "", gpu: r?.gpu ?? "", cores: r?.cores ?? 0 };
  });

  const m = $derived(live.metrics);
  const COLORS = { cpu: "#0a84ff", gpu: "#bf5af2", memory: "#30d158" };
  const color = $derived(COLORS[kind]);
  const value = $derived(
    !m ? null : kind === "cpu" ? m.cpu : kind === "gpu" ? m.gpu : m.memTotal ? (m.memUsed / m.memTotal) * 100 : null,
  );
  const series = $derived(kind === "cpu" ? history.cpu : kind === "gpu" ? history.gpu : history.mem);
  const title = $derived(kind === "cpu" ? "CPU" : kind === "gpu" ? "GPU" : "Memory");
  const detail = $derived.by(() => {
    if (kind === "memory") return m ? `${bytes(m.memUsed)} of ${bytes(m.memTotal, 0)}` : "";
    if (kind === "gpu") return m?.gpuMemUsed != null ? `${bytes(m.gpuMemUsed)} VRAM` : names?.gpu ?? "";
    return names ? `${names.cores} threads` : "";
  });
  const model = $derived(kind === "cpu" ? names?.cpu : kind === "gpu" ? names?.gpu : "");
  const graph = $derived((cfg.graph ?? true) && height >= 150);
  const gw = $derived(width - 28);
  const ring = $derived(Math.max(56, Math.min(width - 40, height - (graph ? 110 : 64), 110)));
  void inApp;
</script>

<div class="g">
  <div class="head">
    <span class="wlabel">{title}</span>
    {#if model && width >= 220}<span class="model tertiary" title={model}>{model}</span>{/if}
  </div>
  <div class="mid">
    <Ring {value} size={ring} stroke={Math.max(6, ring / 10)} {color} />
    {#if kind === "gpu" && value === null}<span class="tertiary na">No GPU counters</span>{/if}
  </div>
  <div class="detail secondary">{detail}</div>
  {#if graph}
    <svg width={gw} height="34" viewBox="0 0 {gw} 34" preserveAspectRatio="none">
      <path d={sparkPath(series, gw, 34, 100, true)} fill={color} fill-opacity="0.16" />
      <path d={sparkPath(series, gw, 34)} stroke={color} stroke-width="1.6" fill="none" />
    </svg>
  {/if}
</div>

<style>
  .g {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 14px;
    gap: 6px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    align-items: baseline;
  }
  .model {
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mid {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }
  .na {
    font-size: 11px;
  }
  .detail {
    text-align: center;
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
