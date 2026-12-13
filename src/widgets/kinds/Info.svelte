<script lang="ts">
  // A quiet line of facts: date, weather, battery, next reminder or event.
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { tick, weather, allEvents, today } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { width, height }: KindProps = $props();
  $effect(() => weather.use());
  const wx = $derived(weather.data?.configured ? weather.data : null);
  const next = $derived.by(() => {
    const k = today(tick.now);
    const t = `${String(tick.now.getHours()).padStart(2, "0")}:${String(tick.now.getMinutes()).padStart(2, "0")}`;
    return allEvents().find((e) => e.date > k || (e.date === k && (e.time ?? "99") >= t));
  });
  const stacked = $derived(height >= 120);
</script>

<div class="in" class:stacked>
  <div class="date">
    <b>{tick.now.toLocaleDateString(undefined, { weekday: "long" })}</b>
    <span>{tick.now.toLocaleDateString(undefined, { month: "long", day: "numeric" })}</span>
  </div>
  <div class="facts">
    {#if wx}<span><Icon name={wx.icon} size={14} /> {wx.temp}°</span>{/if}
    {#if live.battery?.present && width >= 260}<span><Icon name={live.battery.charging ? "bolt" : "battery"} size={14} /> {Math.round(live.battery.percent)}%</span>{/if}
    {#if next && (stacked || width >= 420)}<span class="ev"><Icon name="calendar" size={13} /> {next.time ?? ""} {next.title}</span>{/if}
  </div>
</div>

<style>
  .in {
    height: 100%;
    padding: 10px 16px;
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .in.stacked {
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    gap: 8px;
  }
  .date {
    display: flex;
    flex-direction: column;
  }
  .date b {
    font-size: 17px;
  }
  .date span {
    color: var(--text-2);
    font-size: 12.5px;
  }
  .facts {
    display: flex;
    gap: 12px;
    font-size: 12.5px;
    color: var(--text-2);
    flex-wrap: wrap;
    min-width: 0;
  }
  .facts span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
  }
  .ev {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
