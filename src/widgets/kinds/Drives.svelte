<script lang="ts">
  import type { KindProps } from "../props";
  import { call } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  let { height }: KindProps = $props();
  type Disk = { index: number; model: string; temperature: number | null; warning: number | null; critical: number | null };
  let disks = $state<Disk[] | null>(null);
  $effect(() => {
    const load = () => call<Disk[]>("disks_info").then((d) => (disks = d)).catch(() => (disks = []));
    load();
    const t = setInterval(load, 30000);
    return () => clearInterval(t);
  });
  const shown = $derived((disks ?? []).slice(0, Math.max(1, Math.floor((height - 40) / 46))));
  const color = (d: Disk) => {
    if (d.temperature == null) return "var(--text-3)";
    const warn = d.warning ?? 70;
    return d.temperature >= warn ? "#ff453a" : d.temperature >= warn - 12 ? "#ff9f0a" : "#30d158";
  };
</script>

<div class="dr">
  <span class="wlabel">Drives</span>
  {#if disks === null}
    <span class="tertiary">Reading drives…</span>
  {:else if !disks.length}
    <span class="tertiary">No drives could be read</span>
  {:else}
    {#each shown as d}
      <div class="row">
        <span class="ic"><Icon name="hdd" size={16} /></span>
        <div class="nm">
          <b>{d.model || `Disk ${d.index}`}</b>
          {#if d.temperature != null}
            <div class="bar"><i style="width:{Math.min(100, (d.temperature / (d.critical ?? 85)) * 100)}%;background:{color(d)}"></i></div>
          {:else}
            <span class="tertiary">Temperature not reported</span>
          {/if}
        </div>
        <b class="t" style="color:{color(d)}">{d.temperature != null ? `${Math.round(d.temperature)}°` : "–"}</b>
      </div>
    {/each}
  {/if}
</div>

<style>
  .dr {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 12px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .ic {
    color: var(--text-2);
  }
  .nm {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .nm b {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .nm .tertiary {
    font-size: 11px;
  }
  .bar {
    height: 5px;
    border-radius: 3px;
    background: var(--fill-2);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    border-radius: 3px;
  }
  .t {
    font-size: 17px;
    font-variant-numeric: tabular-nums;
  }
</style>
