<script lang="ts">
  // A week grid per habit; `done` holds the dates (YYYY-MM-DD) checked off.
  import type { KindProps } from "../props";
  import { tick, today } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  type Habit = { name: string; color: string; done: string[] };
  let { cfg, save, width, height }: KindProps = $props();
  const habits = $derived<Habit[]>(cfg.habits ?? [
    { name: "Exercise", color: "#30d158", done: [] },
    { name: "Meditate", color: "#bf5af2", done: [] },
    { name: "No sugar", color: "#ff9f0a", done: [] },
  ]);
  const ndays = $derived(width >= 330 ? 7 : 5);
  const days = $derived(Array.from({ length: ndays }, (_, i) => {
    const d = new Date(tick.now);
    d.setDate(d.getDate() - (ndays - 1 - i));
    return d;
  }));
  function toggle(h: number, key: string) {
    save({
      habits: habits.map((x, i) => {
        if (i !== h) return x;
        const set = new Set(x.done);
        if (set.has(key)) set.delete(key);
        else set.add(key);
        // Keep a year of history.
        return { ...x, done: [...set].sort().slice(-370) };
      }),
    });
  }
  function streak(h: Habit) {
    const set = new Set(h.done);
    let n = 0;
    const d = new Date(tick.now);
    if (!set.has(today(d))) d.setDate(d.getDate() - 1);
    while (set.has(today(d))) {
      n++;
      d.setDate(d.getDate() - 1);
    }
    return n;
  }
  let adding = $state(false);
  let name = $state("");
  const COLORS = ["#30d158", "#bf5af2", "#ff9f0a", "#64d2ff", "#ff375f", "#ffd60a"];
  function add() {
    if (!name.trim()) return;
    save({ habits: [...habits, { name: name.trim(), color: COLORS[habits.length % COLORS.length], done: [] }] });
    name = "";
    adding = false;
  }
  const removeHabit = (i: number) => save({ habits: habits.filter((_, k) => k !== i) });
  const shown = $derived(habits.slice(0, Math.max(1, Math.floor((height - (adding ? 70 : 44)) / 30))));
</script>

<div class="hb">
  <div class="grid" style="grid-template-columns:minmax(60px, 1fr) repeat({ndays}, 24px) 34px">
    <span class="wlabel">Habits</span>
    {#each days as d}<span class="dh" class:today={today(d) === today(tick.now)}>{d.toLocaleDateString(undefined, { weekday: "narrow" })}</span>{/each}
    <button class="addb" data-interactive onclick={() => (adding = !adding)} aria-label="Add habit"><Icon name={adding ? "close" : "plus"} size={11} /></button>
    {#each shown as h, hi}
      <span class="nm" title={h.name}>{h.name}<button class="rm" data-interactive onclick={() => removeHabit(hi)} aria-label="Remove"><Icon name="close" size={9} /></button></span>
      {#each days as d}
        {@const k = today(d)}
        {@const on = h.done.includes(k)}
        <button class="cell" data-interactive class:on style="--c:{h.color}" onclick={() => toggle(hi, k)} aria-label="{h.name} {k}">{#if on}<Icon name="check" size={11} stroke={3} />{/if}</button>
      {/each}
      <span class="sk" style="color:{h.color}">{#if streak(h)}<Icon name="flame" size={11} />{streak(h)}{/if}</span>
    {/each}
  </div>
  {#if adding}
    <form class="new" onsubmit={(e) => (e.preventDefault(), add())}>
      <input placeholder="New habit" bind:value={name} />
      <button class="btn" type="submit">Add</button>
    </form>
  {/if}
</div>

<style>
  .hb {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .grid {
    display: grid;
    gap: 6px 4px;
    align-items: center;
    justify-items: center;
  }
  .grid > .wlabel,
  .nm {
    justify-self: start;
  }
  .dh {
    font-size: 10.5px;
    color: var(--text-3);
    font-weight: 600;
  }
  .dh.today {
    color: var(--accent);
  }
  .nm {
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
    display: flex;
    align-items: center;
    gap: 3px;
  }
  .rm {
    border: none;
    background: none;
    color: var(--text-3);
    cursor: pointer;
    opacity: 0;
    padding: 0;
  }
  .nm:hover .rm {
    opacity: 1;
  }
  .cell {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    border: none;
    background: var(--fill-2);
    color: #fff;
    display: grid;
    place-items: center;
    cursor: pointer;
    padding: 0;
    transition: background 0.2s;
  }
  .cell.on {
    background: var(--c);
  }
  .sk {
    font-size: 11px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    gap: 1px;
  }
  .addb {
    border: none;
    background: var(--fill);
    color: var(--text-2);
    width: 20px;
    height: 20px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .new {
    display: flex;
    gap: 5px;
  }
  .new input {
    flex: 1;
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 4px 8px;
  }
</style>
