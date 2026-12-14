<script lang="ts">
  import { MONTHS, monthGrid, shell } from "../store.svelte";
  import Icon from "../../lib/Icon.svelte";

  let { compact = false }: { compact?: boolean } = $props();
  let offset = $state(0);
  const view = $derived(new Date(shell.now.getFullYear(), shell.now.getMonth() + offset, 1));
  const cells = $derived(monthGrid(view.getFullYear(), view.getMonth()));
  const isToday = (d: number) =>
    d > 0 && offset === 0 && d === shell.now.getDate();
</script>

<div class="cal" class:compact>
  <div class="head">
    <button class="nav" aria-label="Previous month" onclick={() => offset--}><Icon name="chevron-left" size={14} /></button>
    <button class="title" onclick={() => (offset = 0)}>{MONTHS[view.getMonth()]} {view.getFullYear()}</button>
    <button class="nav" aria-label="Next month" onclick={() => offset++}><Icon name="chevron-right" size={14} /></button>
  </div>
  <div class="grid">
    {#each ["M", "T", "W", "T", "F", "S", "S"] as d, i (i)}<span class="dow" class:we={i > 4}>{d}</span>{/each}
    {#each cells as d, i (i)}
      <span class="day" class:today={isToday(d)} class:we={i % 7 > 4} class:blank={!d}>{d || ""}</span>
    {/each}
  </div>
</div>

<style>
  .cal {
    width: 100%;
    font-variant-numeric: tabular-nums;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 8px;
  }
  .title {
    flex: 1;
    font-weight: 600;
    font-size: 13.5px;
    color: var(--cal-fg, inherit);
    text-align: center;
  }
  .nav {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: var(--cal-radius, 999px);
    color: var(--cal-dim, inherit);
  }
  .nav:hover {
    background: var(--cal-hover, rgb(255 255 255 / 0.08));
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
    text-align: center;
    font-size: 12px;
  }
  .compact .grid {
    font-size: 11px;
  }
  .dow {
    font-weight: 600;
    color: var(--cal-dim, inherit);
    padding-bottom: 4px;
    font-size: 11px;
  }
  .day {
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: var(--cal-radius, 999px);
    color: var(--cal-fg, inherit);
  }
  .compact .day {
    height: 22px;
  }
  .we {
    color: var(--cal-weekend, var(--cal-dim, inherit));
  }
  .today {
    background: var(--cal-accent, #9bd0cc);
    color: var(--cal-on-accent, #000);
    font-weight: 700;
  }
</style>
