<script lang="ts">
  import type { KindProps } from "../props";
  import { weather } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  import WeatherGate from "./WeatherGate.svelte";
  import { skyFor } from "./sky";
  let { width, height }: KindProps = $props();
  const wx = $derived(weather.data);
  const n = $derived(Math.max(3, Math.min(24, Math.floor((width - 24) / 46))));
  const hours = $derived<any[]>((wx?.hourly ?? []).slice(0, n));
  const lo = $derived(Math.min(...hours.map((h) => h.temp)));
  const hi = $derived(Math.max(...hours.map((h) => h.temp)));
  const graph = $derived(height >= 190);
  const gh = 34;
  const points = $derived(hours.map((h, i) => `${(i + 0.5) * ((width - 24) / n)},${gh - 4 - ((h.temp - lo) / Math.max(1, hi - lo)) * (gh - 8)}`).join(" "));
</script>

<div class="hr" style="background:{skyFor(wx?.icon)}">
  <WeatherGate>
    <div class="head"><b>{wx.city}</b><span>{wx.desc} · {wx.temp}°</span></div>
    {#if graph}
      <svg width={width - 24} height={gh}><polyline points={points} fill="none" stroke="rgb(255 255 255 / 0.85)" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round" /></svg>
    {/if}
    <div class="row" style="grid-template-columns:repeat({n}, 1fr)">
      {#each hours as h, i}
        <div class="h">
          <span class="t">{i === 0 ? "Now" : h.time.replace(/:00$/, "")}</span>
          <Icon name={h.icon} size={18} />
          {#if h.rain != null && h.rain >= 20}<span class="rain">{Math.round(h.rain)}%</span>{/if}
          <b>{h.temp}°</b>
        </div>
      {/each}
    </div>
  </WeatherGate>
</div>

<style>
  .hr {
    height: 100%;
    padding: 12px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    color: #fff;
    border-radius: inherit;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 12.5px;
  }
  .head span {
    opacity: 0.85;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .row {
    display: grid;
  }
  .h {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
  }
  .t {
    opacity: 0.8;
  }
  .rain {
    font-size: 10px;
    color: #8fd3ff;
    margin-top: -3px;
  }
  b {
    font-weight: 600;
    font-size: 13px;
  }
</style>
