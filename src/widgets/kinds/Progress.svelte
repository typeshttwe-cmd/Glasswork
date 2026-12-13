<script lang="ts">
  import type { KindProps } from "../props";
  import Icon from "../../lib/Icon.svelte";
  type Task = { name: string; value: number; color: string };
  let { cfg, save, width, height }: KindProps = $props();
  const tasks = $derived<Task[]>(cfg.tasks ?? [
    { name: "Website redesign", value: 65, color: "#0a84ff" },
    { name: "Report", value: 30, color: "#ff9f0a" },
  ]);
  let editing = $state(false);
  let name = $state("");
  const COLORS = ["#0a84ff", "#ff9f0a", "#30d158", "#bf5af2", "#ff375f", "#64d2ff"];
  const set = (i: number, v: number) => save({ tasks: tasks.map((t, k) => (k === i ? { ...t, value: Math.max(0, Math.min(100, Math.round(v))) } : t)) });
  function drag(e: PointerEvent, i: number) {
    const el = e.currentTarget as HTMLElement;
    const r = el.getBoundingClientRect();
    set(i, ((e.clientX - r.left) / r.width) * 100);
  }
  function add() {
    if (!name.trim()) return;
    save({ tasks: [...tasks, { name: name.trim(), value: 0, color: COLORS[tasks.length % COLORS.length] }] });
    name = "";
  }
  const remove = (i: number) => save({ tasks: tasks.filter((_, k) => k !== i) });
  const overall = $derived(tasks.length ? Math.round(tasks.reduce((a, t) => a + t.value, 0) / tasks.length) : 0);
  const shown = $derived(tasks.slice(0, Math.max(1, Math.floor((height - (editing ? 70 : 40)) / 40))));
</script>

<div class="pg">
  <div class="head">
    <span class="wlabel">Progress</span>
    {#if width >= 200}<span class="ov">{overall}%</span>{/if}
    <button class="ed" data-interactive onclick={() => (editing = !editing)}>{editing ? "Done" : "Edit"}</button>
  </div>
  <div class="list">
    {#each shown as t, i}
      <div class="t" style="--c:{t.color}">
        <div class="top"><span class="nm">{t.name}</span>{#if editing}<button class="x" data-interactive onclick={() => remove(i)} aria-label="Remove"><Icon name="close" size={10} /></button>{:else}<span class="v">{t.value}%</span>{/if}</div>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="bar" data-interactive onpointerdown={(e) => drag(e, i)} title="Click to set progress"><i style="width:{t.value}%"></i></div>
      </div>
    {/each}
  </div>
  {#if editing}
    <form class="new" onsubmit={(e) => (e.preventDefault(), add())}>
      <input placeholder="New task" bind:value={name} />
      <button class="btn" type="submit">Add</button>
    </form>
  {/if}
</div>

<style>
  .pg {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ov {
    margin-left: auto;
    font-weight: 600;
    font-size: 13px;
  }
  .ed {
    border: none;
    background: none;
    color: var(--accent);
    font: 11.5px var(--font);
    cursor: pointer;
  }
  .head .ed:first-of-type:last-child {
    margin-left: auto;
  }
  .list {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-around;
    gap: 6px;
  }
  .top {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    margin-bottom: 3px;
  }
  .nm {
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .v {
    color: var(--c);
    font-weight: 600;
  }
  .bar {
    height: 9px;
    border-radius: 5px;
    background: var(--fill-2);
    overflow: hidden;
    cursor: pointer;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--c);
    border-radius: 5px;
    transition: width 0.3s;
  }
  .x {
    border: none;
    background: none;
    color: var(--text-3);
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
