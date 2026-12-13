<script lang="ts">
  import { onMount } from "svelte";

  let { width, height }: { width: number; height: number } = $props();
  let today = $state(new Date());
  let offset = $state(0);

  onMount(() => {
    const t = setInterval(() => (today = new Date()), 60_000);
    return () => clearInterval(t);
  });

  const view = $derived(new Date(today.getFullYear(), today.getMonth() + offset, 1));
  // Monday-first weeks, as Windows does by default in most locales.
  const cells = $derived.by(() => {
    const first = (view.getDay() + 6) % 7;
    const days = new Date(view.getFullYear(), view.getMonth() + 1, 0).getDate();
    const out: (number | null)[] = Array(first).fill(null);
    for (let d = 1; d <= days; d++) out.push(d);
    while (out.length % 7) out.push(null);
    return out;
  });
  const isToday = (d: number | null) =>
    d !== null && offset === 0 && d === today.getDate();
  const weekdays = $derived(
    Array.from({ length: 7 }, (_, i) => new Date(2024, 0, 1 + i).toLocaleDateString(undefined, { weekday: "narrow" })),
  );
  const big = $derived(width >= 300);
</script>

<div class="cal" class:big>
  {#if big}
    <div class="today">
      <div class="dow">{today.toLocaleDateString(undefined, { weekday: "long" })}</div>
      <div class="day">{today.getDate()}</div>
    </div>
  {/if}
  <div class="month">
    <div class="head">
      <span class="name">{view.toLocaleDateString(undefined, { month: big ? "long" : "short", year: offset ? "numeric" : undefined })}</span>
      {#if height > 170}
        <span class="nav" data-interactive>
          <button aria-label="Previous month" onclick={() => offset--}>‹</button>
          <button aria-label="Next month" onclick={() => offset++}>›</button>
        </span>
      {/if}
    </div>
    <div class="grid" style="--rows:{cells.length / 7 + 1}">
      {#each weekdays as d}<span class="wd">{d}</span>{/each}
      {#each cells as d}
        <span class:now={isToday(d)}>{d ?? ""}</span>
      {/each}
    </div>
  </div>
</div>

<style>
  .cal {
    display: flex;
    gap: 14px;
    height: 100%;
    padding: 14px 14px 12px;
  }
  .today {
    display: flex;
    flex-direction: column;
    min-width: 96px;
  }
  .dow {
    color: #ff453a;
    font-weight: 600;
    font-size: 13px;
    text-transform: uppercase;
  }
  .day {
    font-size: 54px;
    font-weight: 300;
    line-height: 1.05;
  }
  .month {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 4px;
  }
  .name {
    font-weight: 700;
    font-size: 12px;
    text-transform: uppercase;
    color: #ff453a;
    letter-spacing: 0.02em;
  }
  .big .name {
    color: var(--text);
  }
  .nav button {
    border: 0;
    background: transparent;
    color: var(--text-2);
    font-size: 16px;
    width: 20px;
    line-height: 1;
    border-radius: 5px;
  }
  .nav button:hover {
    background: var(--fill);
  }
  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    grid-template-rows: repeat(var(--rows), 1fr);
    text-align: center;
    font-size: 11px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .grid span {
    display: grid;
    place-items: center;
    border-radius: 50%;
    aspect-ratio: 1;
    max-height: 100%;
    margin: auto;
    min-width: 18px;
  }
  .wd {
    color: var(--text-3);
    font-weight: 600;
  }
  .now {
    background: #ff453a;
    color: #fff;
    font-weight: 700;
  }
</style>
