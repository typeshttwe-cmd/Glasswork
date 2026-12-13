<script lang="ts">
  import { live } from "../../lib/live.svelte";
  import { bytes, uptime } from "../../lib/format";
  import { history, sparkPath } from "../history.svelte";
  import Ring from "./Ring.svelte";

  let { cfg, width, height }: { cfg: any; width: number; height: number } = $props();
  const m = $derived(live.metrics);
  const mem = $derived(m && m.memTotal ? (m.memUsed / m.memTotal) * 100 : null);
  const disk = $derived(m && m.diskTotal ? (m.diskUsed / m.diskTotal) * 100 : null);
  const ringSize = $derived(Math.max(44, Math.min(78, (width - 60) / 4 - 10, height - 70)));
  const graph = $derived((cfg.graph ?? true) && height >= 230);
  const gw = $derived(width - 32);
</script>

<div class="sys">
  <div class="head">
    <span class="wlabel">System</span>
    {#if m}<span class="up tertiary">Up {uptime(m.uptimeSecs)}</span>{/if}
  </div>
  <div class="rings">
    <Ring value={m?.cpu ?? null} size={ringSize} color="#0a84ff" label="CPU" />
    <Ring value={m?.gpu ?? null} size={ringSize} color="#bf5af2" label="GPU" sub={m?.gpu === null ? "n/a" : ""} />
    <Ring value={mem} size={ringSize} color="#30d158" label="Memory" sub={m ? bytes(m.memUsed, 1) : ""} />
    <Ring value={disk} size={ringSize} color="#ff9f0a" label="Disk C:" sub={m ? `${bytes(m.diskTotal - m.diskUsed, 0)} free` : ""} />
  </div>
  {#if graph}
    <svg class="graph" width={gw} height="54" viewBox="0 0 {gw} 54" preserveAspectRatio="none">
      <path d={sparkPath(history.cpu, gw, 54, 100, true)} fill="rgb(10 132 255 / 0.18)" />
      <path d={sparkPath(history.cpu, gw, 54)} stroke="#0a84ff" />
      <path d={sparkPath(history.gpu, gw, 54)} stroke="#bf5af2" />
      <path d={sparkPath(history.mem, gw, 54)} stroke="#30d158" />
    </svg>
  {/if}
</div>

<style>
  .sys {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 16px 14px;
    gap: 8px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .up {
    font-size: 11px;
  }
  .rings {
    flex: 1;
    display: flex;
    justify-content: space-around;
    align-items: center;
  }
  .graph path {
    fill-opacity: 1;
    stroke-width: 1.6;
    fill: none;
  }
  .graph path:first-child {
    fill: rgb(10 132 255 / 0.16);
    stroke: none;
  }
</style>
