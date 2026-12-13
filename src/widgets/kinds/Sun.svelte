<script lang="ts">
  // Today's sun arc, using sunrise/sunset in the city's own time and the
  // city's current local time from the forecast.
  import type { KindProps } from "../props";
  import { weather, tick } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  import WeatherGate from "./WeatherGate.svelte";
  let { width, height }: KindProps = $props();
  const wx = $derived(weather.data);
  const mins = (s: string | null | undefined) => (s ? +s.slice(0, 2) * 60 + +s.slice(3, 5) : null);
  const rise = $derived(mins(wx?.sunrise));
  const set = $derived(mins(wx?.sunset));
  // City local time: the forecast's "now" plus time since it was fetched.
  const fetchedAt = $derived.by(() => (void wx, Date.now()));
  const nowMin = $derived.by(() => {
    const base = mins(wx?.now);
    if (base == null) return tick.now.getHours() * 60 + tick.now.getMinutes();
    return (base + Math.floor((tick.now.getTime() - fetchedAt) / 60000)) % 1440;
  });
  const frac = $derived(rise != null && set != null ? (nowMin - rise) / Math.max(1, set - rise) : 0.5);
  const up = $derived(frac >= 0 && frac <= 1);
  const daylight = $derived(rise != null && set != null ? set - rise : 0);
  const W = 100;
  const H = 46;
  const sx = $derived(Math.max(0, Math.min(1, frac)) * W);
  const sy = $derived(H - Math.sin(Math.max(0, Math.min(1, frac)) * Math.PI) * (H - 6));
</script>

<div class="sn" class:night={!up}>
  <WeatherGate small>
    <div class="head">
      <span class="wlabel">{up ? "Sunset" : "Sunrise"}</span>
      <b>{up ? wx.sunset : wx.sunrise}</b>
    </div>
    <svg viewBox="-4 -4 {W + 8} {H + 10}" class="arc" preserveAspectRatio="none">
      <path d="M0 {H} Q {W / 2} {-H + 12} {W} {H}" class="path" />
      <line x1="-4" x2={W + 4} y1={H} y2={H} class="hz" />
      {#if up}<circle cx={sx} cy={sy} r="4.5" class="sun" />{/if}
    </svg>
    {#if height >= 140}
      <div class="foot">
        <span><Icon name="sunrise" size={12} /> {wx.sunrise}</span>
        {#if width >= 260}<span class="tertiary">{Math.floor(daylight / 60)}h {daylight % 60}m of light</span>{/if}
        <span><Icon name="sunset" size={12} /> {wx.sunset}</span>
      </div>
    {/if}
  </WeatherGate>
</div>

<style>
  .sn {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 4px;
    background: linear-gradient(180deg, rgb(255 159 10 / 0.18), transparent 70%);
  }
  .sn.night {
    background: linear-gradient(180deg, rgb(94 92 230 / 0.22), transparent 70%);
  }
  .head {
    display: flex;
    flex-direction: column;
  }
  .head b {
    font-size: 24px;
    font-weight: 600;
  }
  .arc {
    width: 100%;
    flex: 1;
    min-height: 30px;
    overflow: visible;
  }
  .path {
    fill: none;
    stroke: var(--text-3);
    stroke-width: 1.2;
    stroke-dasharray: 2 3;
    vector-effect: non-scaling-stroke;
  }
  .hz {
    stroke: var(--sep);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .sun {
    fill: #ffd60a;
    filter: drop-shadow(0 0 4px #ff9f0a);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    gap: 6px;
  }
  .foot span {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }
</style>
