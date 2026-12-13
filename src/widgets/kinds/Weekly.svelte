<script lang="ts">
  import type { KindProps } from "../props";
  import { weather, dayName } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  import WeatherGate from "./WeatherGate.svelte";
  import { skyFor } from "./sky";
  let { height }: KindProps = $props();
  const wx = $derived(weather.data);
  const days = $derived<any[]>((wx?.daily ?? []).slice(0, Math.max(3, Math.min(7, Math.floor((height - 50) / 30)))));
  const lo = $derived(Math.min(...days.map((d) => d.min)));
  const hi = $derived(Math.max(...days.map((d) => d.max)));
  const span = $derived(Math.max(1, hi - lo));
</script>

<div class="wk" style="background:{skyFor(wx?.icon)}">
  <WeatherGate>
    <div class="head"><b>{wx.city}</b><span>{wx.temp}° · {wx.desc}</span></div>
    <div class="list">
      {#each days as d, i}
        <div class="d">
          <span class="n">{i === 0 ? "Today" : dayName(d.date)}</span>
          <span class="ic"><Icon name={d.icon} size={17} />{#if d.rain != null && d.rain >= 30}<small>{Math.round(d.rain)}%</small>{/if}</span>
          <span class="lo">{d.min}°</span>
          <span class="range"><i style="left:{((d.min - lo) / span) * 100}%;right:{100 - ((d.max - lo) / span) * 100}%"></i></span>
          <span class="hi">{d.max}°</span>
        </div>
      {/each}
    </div>
  </WeatherGate>
</div>

<style>
  .wk {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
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
  .list {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-around;
  }
  .d {
    display: grid;
    grid-template-columns: 52px 40px 30px 1fr 30px;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    border-top: 1px solid rgb(255 255 255 / 0.12);
    padding-top: 4px;
  }
  .d:first-child {
    border-top: none;
  }
  .ic {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .ic small {
    font-size: 9.5px;
    color: #8fd3ff;
  }
  .lo {
    opacity: 0.65;
    text-align: right;
  }
  .hi {
    font-weight: 600;
  }
  .range {
    position: relative;
    height: 4px;
    border-radius: 2px;
    background: rgb(0 0 0 / 0.2);
  }
  .range i {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: 2px;
    background: linear-gradient(90deg, #5ac8fa, #ffd60a, #ff9f0a);
  }
</style>
