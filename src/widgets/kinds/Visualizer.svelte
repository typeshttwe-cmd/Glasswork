<script lang="ts">
  import type { KindProps } from "../props";
  import VisualizerCanvas from "../../lib/VisualizerCanvas.svelte";
  import { live } from "../../lib/live.svelte";
  let { cfg, height, width }: KindProps = $props();
  const m = $derived(live.media);
</script>

<div class="vz">
  <VisualizerCanvas scene={cfg.scene ?? ""} palette={cfg.palette ?? ""} />
  {#if cfg.caption !== false && m && height >= 150 && width >= 220}
    <div class="cap"><b>{m.title}</b> <span>{m.artist}</span></div>
  {/if}
</div>

<style>
  .vz {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
  }
  .cap {
    position: absolute;
    left: 12px;
    top: 10px;
    right: 12px;
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text-2);
  }
  .cap b {
    color: var(--text);
  }
</style>
