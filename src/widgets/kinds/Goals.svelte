<script lang="ts">
  // Daily counters that reset each day; yesterday's result is kept.
  import type { KindProps } from "../props";
  import { tick, today } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  type Goal = { name: string; target: number; unit: string; color: string };
  let { cfg, save, width, height }: KindProps = $props();
  const DEFAULT: Goal[] = [
    { name: "Water", target: 8, unit: "glasses", color: "#64d2ff" },
    { name: "Read", target: 20, unit: "pages", color: "#ff9f0a" },
    { name: "Move", target: 30, unit: "min", color: "#30d158" },
  ];
  const goals = $derived<Goal[]>(cfg.goals ?? DEFAULT);
  const day = $derived(today(tick.now));
  const counts = $derived<number[]>(cfg.day === day ? cfg.counts ?? [] : []);
  let editing = $state(false);
  function bump(i: number, by: number) {
    const c = goals.map((_, k) => counts[k] ?? 0);
    c[i] = Math.max(0, c[i] + by);
    save({ day, counts: c, goals });
  }
  const shown = $derived(goals.slice(0, Math.max(1, Math.floor((height - 34) / (width < 220 ? 70 : 38)))));
  let name = $state("");
  let target = $state(10);
  let unit = $state("");
  const COLORS = ["#64d2ff", "#ff9f0a", "#30d158", "#ff375f", "#bf5af2", "#ffd60a"];
  function addGoal() {
    if (!name.trim()) return;
    save({ goals: [...goals, { name: name.trim(), target: Math.max(1, target), unit: unit.trim(), color: COLORS[goals.length % COLORS.length] }] });
    name = unit = "";
  }
  const removeGoal = (i: number) => save({ goals: goals.filter((_, k) => k !== i), counts: counts.filter((_, k) => k !== i), day });
</script>

<div class="gl">
  <div class="head"><span class="wlabel">Today's Goals</span><button class="ed" data-interactive onclick={() => (editing = !editing)}>{editing ? "Done" : "Edit"}</button></div>
  {#if editing}
    <div class="edit">
      {#each goals as g, i}
        <div class="er"><span style="color:{g.color}">●</span> {g.name} · {g.target} {g.unit}<button class="x" data-interactive onclick={() => removeGoal(i)} aria-label="Remove"><Icon name="close" size={10} /></button></div>
      {/each}
      <form class="add" onsubmit={(e) => (e.preventDefault(), addGoal())}>
        <input placeholder="Goal" bind:value={name} />
        <input type="number" min="1" bind:value={target} style="width:52px" />
        <input placeholder="unit" bind:value={unit} style="width:60px" />
        <button class="btn" type="submit">Add</button>
      </form>
    </div>
  {:else}
    <div class="list" class:compact={width < 220}>
      {#each shown as g, i}
        {@const c = counts[i] ?? 0}
        {@const f = Math.min(1, c / g.target)}
        <div class="g" style="--c:{g.color}">
          <div class="top"><span class="nm">{g.name}</span><span class="ct"><b>{c}</b>/{g.target} {g.unit}</span></div>
          <div class="row">
            <div class="bar"><i style="width:{f * 100}%"></i></div>
            <button class="pm" data-interactive onclick={() => bump(i, -1)} aria-label="Less" disabled={!c}><Icon name="minus" size={10} /></button>
            <button class="pm add1" data-interactive onclick={() => bump(i, 1)} aria-label="More"><Icon name={f >= 1 ? "check" : "plus"} size={10} /></button>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .gl {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .ed {
    border: none;
    background: none;
    color: var(--accent);
    font: 11.5px var(--font);
    cursor: pointer;
  }
  .list {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-around;
    gap: 4px;
  }
  .g {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .top {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    gap: 6px;
  }
  .nm {
    font-weight: 600;
  }
  .ct {
    color: var(--text-2);
    white-space: nowrap;
  }
  .ct b {
    color: var(--c);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .bar {
    flex: 1;
    height: 7px;
    border-radius: 4px;
    background: var(--fill-2);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--c);
    border-radius: 4px;
    transition: width 0.35s cubic-bezier(0.3, 0.7, 0.3, 1);
  }
  .pm {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: none;
    background: var(--fill-2);
    color: var(--text);
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .pm:disabled {
    opacity: 0.35;
  }
  .add1 {
    background: color-mix(in srgb, var(--c) 30%, transparent);
    color: var(--c);
  }
  .edit {
    flex: 1;
    overflow-y: auto;
    font-size: 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .er {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .x {
    margin-left: auto;
    border: none;
    background: none;
    color: var(--text-3);
    cursor: pointer;
  }
  .add {
    display: flex;
    gap: 4px;
  }
  .add input {
    flex: 1;
    min-width: 0;
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 6px;
    color: var(--text);
    font: 11.5px var(--font);
    padding: 3px 6px;
  }
</style>
