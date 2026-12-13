<script lang="ts">
  // Space on every local drive. Drive sizes change slowly: refreshed every
  // five minutes and when the widget mounts.
  import { onMount } from "svelte";
  import { call } from "../../lib/api";
  import { bytes } from "../../lib/format";
  import Icon from "../../lib/Icon.svelte";

  type Drive = { root: string; label: string; total: number; free: number; removable: boolean };
  let { width, height }: { width: number; height: number } = $props();
  let drives = $state<Drive[]>([]);

  const load = () => call<Drive[]>("drives_list").then((d) => (drives = d));
  onMount(() => {
    load();
    const t = setInterval(load, 5 * 60 * 1000);
    return () => clearInterval(t);
  });

  const rows = $derived(Math.max(1, Math.floor((height - 40) / 42)));
  const color = (p: number) => (p >= 90 ? "#ff453a" : p >= 75 ? "#ff9f0a" : "var(--accent)");
</script>

<div class="disk">
  <span class="wlabel">Storage</span>
  <div class="list" class:wide={width >= 300}>
    {#each drives.slice(0, rows) as d (d.root)}
      {@const used = d.total ? ((d.total - d.free) / d.total) * 100 : 0}
      <div class="drive">
        <div class="top">
          <Icon name="hdd" size={13} />
          <span class="name">{d.root.slice(0, 2)}{d.label ? ` ${d.label}` : ""}</span>
          <span class="free tabular secondary">{bytes(d.free, 0)} free</span>
        </div>
        <div class="bar"><div style="width:{used}%;background:{color(used)}"></div></div>
      </div>
    {/each}
    {#if !drives.length}<span class="tertiary">Reading drives…</span>{/if}
  </div>
</div>

<style>
  .disk {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: 100%;
    padding: 12px 14px;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
  }
  .name {
    flex: 1;
    min-width: 0;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .free {
    font-size: 11.5px;
  }
  .bar {
    height: 6px;
    margin-top: 5px;
    border-radius: 3px;
    background: var(--fill-2);
    overflow: hidden;
  }
  .bar div {
    height: 100%;
    border-radius: 3px;
    transition: width calc(0.6s * var(--speed)) var(--ease);
  }
</style>
