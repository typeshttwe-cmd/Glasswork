<script lang="ts">
  import type { KindProps } from "../props";
  import { tick, today, allEvents } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, width, height }: KindProps = $props();
  let offset = $state(0);
  let picked = $state<string | null>(null);
  const now = $derived(tick.now);
  const monday = $derived(cfg.mondayFirst ?? true);
  const view = $derived(new Date(now.getFullYear(), now.getMonth() + offset, 1));
  const todayKey = $derived(today(now));
  const events = $derived(allEvents());
  const byDay = $derived(events.reduce<Record<string, number>>((m, e) => ((m[e.date] = (m[e.date] ?? 0) + 1), m), {}));
  const weeks = $derived.by(() => {
    const first = view.getDay();
    const lead = monday ? (first + 6) % 7 : first;
    const start = new Date(view.getFullYear(), view.getMonth(), 1 - lead);
    const out: Date[][] = [];
    for (let w = 0; w < 6; w++) {
      const row: Date[] = [];
      for (let d = 0; d < 7; d++) row.push(new Date(start.getFullYear(), start.getMonth(), start.getDate() + w * 7 + d));
      if (w >= 4 && row[0].getMonth() !== view.getMonth()) break;
      out.push(row);
    }
    return out;
  });
  const isoWeek = (d: Date) => {
    const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
    const day = t.getUTCDay() || 7;
    t.setUTCDate(t.getUTCDate() + 4 - day);
    const y = new Date(Date.UTC(t.getUTCFullYear(), 0, 1));
    return Math.ceil(((t.getTime() - y.getTime()) / 86400000 + 1) / 7);
  };
  const names = $derived.by(() => {
    const base = new Date(2024, 0, monday ? 1 : 7);
    return Array.from({ length: 7 }, (_, i) => new Date(base.getFullYear(), 0, base.getDate() + i).toLocaleDateString(undefined, { weekday: "narrow" }));
  });
  const showWeeks = $derived((cfg.weekNumbers ?? true) && width >= 260);
  const side = $derived(width >= 520);
  const dayEvents = $derived(events.filter((e) => e.date === (picked ?? todayKey)));
</script>

<div class="mc" class:side>
  <div class="cal">
    <div class="head">
      <b>{view.toLocaleDateString(undefined, { month: "long" })}</b>
      <span class="tertiary">{view.getFullYear()}</span>
      <span class="sp"></span>
      <button class="nav" data-interactive onclick={() => (offset -= 1)} aria-label="Previous month"><Icon name="prev" size={10} /></button>
      {#if offset !== 0}<button class="nav today" data-interactive onclick={() => (offset = 0)}>Today</button>{/if}
      <button class="nav" data-interactive onclick={() => (offset += 1)} aria-label="Next month"><Icon name="next" size={10} /></button>
    </div>
    <div class="grid" style="grid-template-columns:{showWeeks ? '22px ' : ''}repeat(7, 1fr)">
      {#if showWeeks}<span></span>{/if}
      {#each names as n}<span class="dn tertiary">{n}</span>{/each}
      {#each weeks as row}
        {#if showWeeks}<span class="wk tertiary">{isoWeek(row[0])}</span>{/if}
        {#each row as d}
          {@const k = today(d)}
          <button
            class="d"
            data-interactive
            class:other={d.getMonth() !== view.getMonth()}
            class:now={k === todayKey}
            class:sel={k === picked}
            onclick={() => (picked = picked === k ? null : k)}
          >
            {d.getDate()}
            {#if byDay[k]}<i></i>{/if}
          </button>
        {/each}
      {/each}
    </div>
  </div>
  {#if side || (height >= 330 && dayEvents.length)}
    <div class="events">
      <span class="wlabel">{picked ? new Date(picked + "T12:00").toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "short" }) : "Today"}</span>
      {#each dayEvents as e}
        <div class="ev" style="--c:{e.color ?? 'var(--accent)'}"><span class="bar"></span><span class="tt">{e.time ?? "All day"}</span><span class="ti">{e.title}</span></div>
      {:else}
        <span class="tertiary none">No events</span>
      {/each}
    </div>
  {/if}
</div>

<style>
  .mc {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .mc.side {
    flex-direction: row;
  }
  .cal {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-bottom: 6px;
  }
  .head b {
    font-size: 15px;
    color: #ff453a;
  }
  .sp {
    flex: 1;
  }
  .nav {
    border: none;
    background: var(--fill);
    color: var(--text-2);
    border-radius: 6px;
    height: 20px;
    min-width: 20px;
    display: inline-grid;
    place-items: center;
    font-size: 11px;
    cursor: pointer;
  }
  .nav.today {
    padding: 0 7px;
  }
  .grid {
    flex: 1;
    display: grid;
    align-content: space-between;
    row-gap: 2px;
    text-align: center;
  }
  .dn,
  .wk {
    font-size: 10.5px;
    font-weight: 600;
    align-self: center;
  }
  .d {
    position: relative;
    border: none;
    background: none;
    color: var(--text);
    font: 500 12px var(--font);
    aspect-ratio: 1;
    max-height: 30px;
    border-radius: 50%;
    cursor: pointer;
    justify-self: center;
    width: 100%;
    max-width: 30px;
  }
  .d.other {
    color: var(--text-3);
  }
  .d.now {
    background: #ff453a;
    color: #fff;
    font-weight: 700;
  }
  .d.sel:not(.now) {
    background: var(--fill-2);
  }
  .d i {
    position: absolute;
    bottom: 2px;
    left: 50%;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--accent);
  }
  .d.now i {
    background: #fff;
  }
  .events {
    flex: 0 0 auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 160px;
    max-width: 45%;
    overflow: hidden;
  }
  .mc:not(.side) .events {
    max-width: none;
  }
  .ev {
    display: flex;
    gap: 7px;
    align-items: center;
    font-size: 12px;
  }
  .bar {
    width: 3px;
    align-self: stretch;
    border-radius: 2px;
    background: var(--c);
  }
  .tt {
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    min-width: 42px;
  }
  .ti {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .none {
    font-size: 12px;
  }
</style>
