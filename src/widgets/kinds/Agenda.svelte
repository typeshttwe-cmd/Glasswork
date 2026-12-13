<script lang="ts">
  import type { KindProps } from "../props";
  import { tick, today, allEvents, type CalEvent } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, save, width, height }: KindProps = $props();
  let adding = $state(false);
  let title = $state("");
  let date = $state("");
  let time = $state("");
  const now = $derived(tick.now);
  const own = $derived<CalEvent[]>(cfg.events ?? []);
  const days = $derived.by(() => {
    const all = allEvents();
    const out: { key: string; date: Date; items: CalEvent[] }[] = [];
    for (let i = 0; i < 7; i++) {
      const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() + i);
      const k = today(d);
      const items = all.filter((e) => e.date === k);
      if (items.length || i === 0) out.push({ key: k, date: d, items });
    }
    return out;
  });
  function add() {
    if (!title.trim()) return;
    const ev: CalEvent = { title: title.trim(), date: date || today(now), time: time || undefined };
    // Drop events older than a month as new ones are added.
    const cutoff = today(new Date(now.getTime() - 30 * 86400000));
    save({ events: [...own.filter((e) => e.date >= cutoff), ev] });
    title = time = "";
    adding = false;
  }
  function remove(e: CalEvent) {
    save({ events: own.filter((x) => !(x.title === e.title && x.date === e.date && x.time === e.time)) });
  }
  const label = (d: Date, i: number) => (i === 0 ? "Today" : i === 1 ? "Tomorrow" : d.toLocaleDateString(undefined, { weekday: "long" }));

</script>

<div class="ag">
  <div class="head">
    <span class="day">{now.toLocaleDateString(undefined, { weekday: "long" })}</span>
    <span class="num">{now.getDate()}</span>
    <span class="sp"></span>
    <button class="add" data-interactive onclick={() => (adding = !adding)} aria-label="Add event"><Icon name={adding ? "close" : "plus"} size={13} /></button>
  </div>
  {#if adding}
    <form class="form" onsubmit={(e) => (e.preventDefault(), add())}>
      <!-- svelte-ignore a11y_autofocus -->
      <input placeholder="Event" bind:value={title} autofocus />
      <div class="row2">
        <input type="date" bind:value={date} />
        <input type="time" bind:value={time} />
        <button class="btn primary" type="submit">Add</button>
      </div>
    </form>
  {/if}
  <div class="list">
    {#each days as d, i}
      {#if i > 0 || d.items.length || days.length === 1}
        <div class="dh">{label(d.date, Math.round((d.date.getTime() - new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime()) / 86400000))}</div>
        {#each d.items as e}
          <div class="ev" style="--c:{e.color ?? 'var(--accent)'}">
            <span class="bar"></span>
            <div class="tx"><span class="ti">{e.title}</span><span class="tt">{e.time ?? "All day"}{e.source === "reminder" ? " · Reminder" : ""}</span></div>
            {#if !e.source && width >= 220}<button class="x" data-interactive onclick={() => remove(e)} aria-label="Delete"><Icon name="close" size={10} /></button>{/if}
          </div>
        {:else}
          <div class="none tertiary">No events</div>
        {/each}
      {/if}
    {/each}
  </div>
  
</div>

<style>
  .ag {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }
  .day {
    color: #ff453a;
    font-weight: 600;
    font-size: 12px;
    text-transform: uppercase;
  }
  .num {
    font-size: 24px;
    font-weight: 600;
  }
  .sp {
    flex: 1;
  }
  .add,
  .x {
    border: none;
    background: var(--fill);
    color: var(--text-2);
    width: 22px;
    height: 22px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .x {
    width: 18px;
    height: 18px;
    opacity: 0;
    background: none;
  }
  .ev:hover .x {
    opacity: 1;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .form input {
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 4px 7px;
    min-width: 0;
    color-scheme: inherit;
  }
  .row2 {
    display: flex;
    gap: 5px;
  }
  .row2 input {
    flex: 1;
  }
  .list {
    flex: 1;
    overflow-y: auto;
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .dh {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-2);
    text-transform: uppercase;
    margin-top: 4px;
  }
  .ev {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .bar {
    width: 3px;
    align-self: stretch;
    border-radius: 2px;
    background: var(--c);
  }
  .tx {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .ti {
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tt {
    font-size: 11px;
    color: var(--text-2);
  }
  .none {
    font-size: 12px;
  }
</style>
