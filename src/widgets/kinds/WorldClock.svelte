<script lang="ts">
  import type { KindProps } from "../props";
  import { tick, partsIn, timeIn, zoneCity, zoneOffset } from "../shared.svelte";
  let { cfg, width, height }: KindProps = $props();
  const zones = $derived<string[]>((cfg.zones?.length ? cfg.zones : ["America/New_York", "Europe/London", "Asia/Tokyo"]).slice(0, 8));
  const now = $derived(tick.now);
  const analog = $derived((cfg.analog ?? true) && height >= 150);
  // Small: one city. Medium: a row of faces. Large: a list.
  const list = $derived(height >= 300 || (!analog && height >= 150));
  const shown = $derived(width < 220 ? zones.slice(0, 1) : list ? zones.slice(0, Math.floor((height - 30) / 44)) : zones.slice(0, Math.max(1, Math.floor(width / 86))));
  const face = $derived(Math.min(70, (width - 20) / Math.max(1, shown.length) - 16, height - 76));
</script>

<div class="wc" class:list>
  {#if width < 220}
    {@const z = shown[0]}
    {@const p = partsIn(now, z)}
    <span class="wlabel">{zoneCity(z)}</span>
    <div class="big">{timeIn(now, z, !!cfg.h24)}</div>
    <div class="secondary small">{zoneOffset(now, z)} · {p.h >= 6 && p.h < 18 ? "Day" : "Night"}</div>
  {:else if list}
    {#each shown as z}
      {@const p = partsIn(now, z)}
      <div class="row">
        <div class="name"><b>{zoneCity(z)}</b><span class="tertiary">{zoneOffset(now, z)}</span></div>
        <div class="t">{timeIn(now, z, !!cfg.h24)}</div>
        <span class="dot" class:night={p.h < 6 || p.h >= 18}></span>
      </div>
    {/each}
  {:else}
    <div class="faces">
      {#each shown as z}
        {@const p = partsIn(now, z)}
        {@const night = p.h < 6 || p.h >= 18}
        <div class="city">
          {#if analog}
            <svg width={face} height={face} viewBox="-50 -50 100 100" class:night>
              <circle r="48" class="dial" />
              {#each Array(12) as _, i}<line y1="-42" y2="-38" transform="rotate({i * 30})" class="tickm" />{/each}
              <line y2="-24" class="hand" transform="rotate({(p.h % 12) * 30 + p.m * 0.5})" stroke-width="5" />
              <line y2="-36" class="hand" transform="rotate({p.m * 6})" stroke-width="3.5" />
              <line y1="8" y2="-38" class="sec" transform="rotate({p.s * 6})" />
              <circle r="3" class="pin" />
            </svg>
          {:else}
            <div class="t">{timeIn(now, z, !!cfg.h24)}</div>
          {/if}
          <b>{zoneCity(z)}</b>
          <span class="tertiary">{zoneOffset(now, z)}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .wc {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
  }
  .wc.list {
    justify-content: flex-start;
    gap: 0;
  }
  .big {
    font-size: 30px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .small {
    font-size: 11.5px;
  }
  .faces {
    display: flex;
    justify-content: space-around;
    align-items: center;
  }
  .city {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    font-size: 11.5px;
    min-width: 0;
  }
  .city b {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 90px;
  }
  .city .tertiary {
    font-size: 10.5px;
  }
  .dial {
    fill: #f5f5f7;
  }
  svg.night .dial {
    fill: #1c1c1e;
  }
  .tickm {
    stroke: #6e6e73;
    stroke-width: 2;
  }
  .hand {
    stroke: #1d1d1f;
    stroke-linecap: round;
  }
  svg.night .hand {
    stroke: #f5f5f7;
  }
  .sec {
    stroke: #ff9f0a;
    stroke-width: 1.4;
  }
  .pin {
    fill: #ff9f0a;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 0;
    border-bottom: 1px solid var(--sep);
  }
  .row:last-child {
    border-bottom: none;
  }
  .name {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: 12.5px;
  }
  .name .tertiary {
    font-size: 11px;
  }
  .t {
    font-size: 20px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #ffd60a;
  }
  .dot.night {
    background: #5e5ce6;
  }
</style>
