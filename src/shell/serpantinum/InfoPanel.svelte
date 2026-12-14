<script lang="ts">
  // Serpantinum's info panel under the clock: calendar, weather and
  // system resources.
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import Calendar from "../common/Calendar.svelte";
  import { DAYS, shell } from "../store.svelte";

  const met = $derived(live.metrics);
  const wx = $derived(shell.weather);
  const gb = (b: number) => (b / 1024 ** 3).toFixed(1);
  const rows = $derived([
    { k: "cpu", v: met?.cpu ?? 0, t: `${Math.round(met?.cpu ?? 0)}%`, c: "--p-blue" },
    { k: "gpu", v: met?.gpu ?? 0, t: met?.gpu == null ? "n/a" : `${Math.round(met.gpu)}%`, c: "--p-green" },
    { k: "ram", v: met ? (met.memUsed / met.memTotal) * 100 : 0, t: met ? `${gb(met.memUsed)}G` : "", c: "--p-peach" },
    { k: "disk", v: met ? (met.diskUsed / Math.max(1, met.diskTotal)) * 100 : 0, t: met ? `${gb(met.diskUsed)}G` : "", c: "--p-teal" },
  ]);
</script>

<div class="info">
  <div class="cal"><Calendar /></div>
  <div class="side">
    <div class="wx">
      {#if wx?.configured}
        <div class="now"><Icon name={wx.icon || "cloud"} size={30} /><b>{wx.temp}{wx.unit}</b></div>
        <span class="d">{wx.desc} · {wx.city}</span>
        <div class="days">
          {#each (wx.daily ?? []).slice(1, 5) as d (d.date)}
            <span><i>{DAYS[new Date(d.date).getDay()].slice(0, 2)}</i><Icon name={d.icon || "cloud"} size={14} />{d.max}°</span>
          {/each}
        </div>
      {:else}
        <span class="d">weather: set a city in Glasswork</span>
      {/if}
    </div>
    <div class="res">
      {#each rows as r (r.k)}
        <div class="r">
          <span class="k">{r.k}</span>
          <div class="track"><i style="width:{Math.min(100, r.v)}%; background:rgb(var({r.c}))"></i></div>
          <span class="t">{r.t}</span>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .info {
    display: flex;
    gap: 14px;
    color: rgb(var(--p-text));
  }
  .cal {
    width: 250px;
    padding: 10px;
    border-radius: 8px;
    background: rgb(var(--p-mantle));
    --cal-accent: rgb(var(--p-mauve));
    --cal-on-accent: rgb(var(--p-crust));
    --cal-dim: rgb(var(--p-subtext0));
    --cal-weekend: rgb(var(--p-peach));
    --cal-radius: 6px;
    --cal-hover: rgb(var(--p-surface0));
  }
  .side {
    width: 250px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .wx {
    padding: 10px;
    border-radius: 8px;
    background: rgb(var(--p-mantle));
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .now {
    display: flex;
    gap: 10px;
    align-items: center;
    color: rgb(var(--p-peach));
  }
  .now b {
    font-size: 22px;
    color: rgb(var(--p-text));
  }
  .d {
    font-size: 11.5px;
    color: rgb(var(--p-subtext0));
  }
  .days {
    display: flex;
    justify-content: space-between;
    font-size: 11.5px;
  }
  .days span {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    color: rgb(var(--p-yellow));
  }
  .days i {
    font-style: normal;
    color: rgb(var(--p-subtext0));
  }
  .res {
    padding: 10px;
    border-radius: 8px;
    background: rgb(var(--p-mantle));
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .r {
    display: grid;
    grid-template-columns: 36px 1fr 44px;
    gap: 8px;
    align-items: center;
    font-size: 11.5px;
  }
  .k {
    color: rgb(var(--p-subtext0));
  }
  .t {
    text-align: right;
  }
  .track {
    height: 6px;
    border-radius: 3px;
    background: rgb(var(--p-surface0));
    overflow: hidden;
  }
  .track i {
    display: block;
    height: 100%;
    border-radius: 3px;
    transition: width 0.6s cubic-bezier(0.22, 1, 0.36, 1);
  }
</style>
