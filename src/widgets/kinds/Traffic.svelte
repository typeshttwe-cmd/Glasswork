<script lang="ts">
  import type { KindProps } from "../props";
  import { bytes, rate } from "../../lib/format";
  import { history, sparkPath } from "../history.svelte";
  import { tick } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { width, height }: KindProps = $props();
  const since = $derived((void tick.now, Math.round((Date.now() - history.since) / 60000)));
  const gw = $derived(width - 28);
  const top = $derived(Math.max(...history.down, ...history.up, 1));
</script>

<div class="tr">
  <div class="head"><span class="wlabel">Traffic</span><span class="tertiary">{since < 60 ? `${since} min` : `${Math.floor(since / 60)} h ${since % 60} min`}</span></div>
  <div class="tot" class:wide={width >= 300}>
    <div><span class="lab down"><Icon name="download" size={12} /> Received</span><b>{bytes(history.rx)}</b>{#if height >= 150}<small class="tertiary">Peak {rate(history.peakDown)}</small>{/if}</div>
    <div><span class="lab up"><Icon name="download" size={12} style="transform:rotate(180deg)" /> Sent</span><b>{bytes(history.tx)}</b>{#if height >= 150}<small class="tertiary">Peak {rate(history.peakUp)}</small>{/if}</div>
  </div>
  {#if height >= 150}
    <svg width={gw} height="34" viewBox="0 0 {gw} 34" preserveAspectRatio="none">
      <path d={sparkPath(history.down, gw, 34, top, true)} fill="#0a84ff" fill-opacity="0.18" />
      <path d={sparkPath(history.down, gw, 34, top)} stroke="#0a84ff" stroke-width="1.5" fill="none" />
      <path d={sparkPath(history.up, gw, 34, top)} stroke="#ff9f0a" stroke-width="1.5" fill="none" />
    </svg>
  {/if}
</div>

<style>
  .tr {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }
  .tot {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
    justify-content: center;
  }
  .tot.wide {
    flex-direction: row;
  }
  .tot > div {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  .lab {
    font-size: 11px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .lab.down {
    color: #0a84ff;
  }
  .lab.up {
    color: #ff9f0a;
  }
  b {
    font-size: 19px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  small {
    font-size: 10.5px;
  }
</style>
