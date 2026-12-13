<script lang="ts">
  // Timed reminders. Rust checks them every 20 s and alerts through the
  // island and Notification Center, even when this widget is hidden.
  import type { KindProps } from "../props";
  import { tick, pad2 } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  type Item = { text: string; at: number | null; done: boolean; notified?: boolean };
  let { cfg, save, height }: KindProps = $props();
  const items = $derived<Item[]>(cfg.items ?? []);
  let text = $state("");
  let when = $state("");
  const now = $derived(tick.now.getTime());
  const sorted = $derived(
    items.map((it, i) => ({ it, i })).sort((a, b) => Number(a.it.done) - Number(b.it.done) || (a.it.at ?? Infinity) - (b.it.at ?? Infinity)),
  );
  const open = $derived(items.filter((i) => !i.done).length);
  const QUICK: [string, () => number][] = [
    ["In 1 hour", () => Date.now() + 3600000],
    ["Tonight", () => new Date().setHours(20, 0, 0, 0)],
    ["Tomorrow", () => {
      const d = new Date();
      d.setDate(d.getDate() + 1);
      return d.setHours(9, 0, 0, 0);
    }],
  ];
  function add(at: number | null = when ? new Date(when).getTime() : null) {
    if (!text.trim()) return;
    save({ items: [...items, { text: text.trim(), at, done: false }] });
    text = when = "";
  }
  const toggle = (i: number) => save({ items: items.map((x, k) => (k === i ? { ...x, done: !x.done } : x)) });
  const remove = (i: number) => save({ items: items.filter((_, k) => k !== i) });
  const clearDone = () => save({ items: items.filter((x) => !x.done) });
  function due(at: number | null) {
    if (!at) return "";
    const d = new Date(at);
    const t = `${d.getHours()}:${pad2(d.getMinutes())}`;
    const day = new Date(now);
    if (d.toDateString() === day.toDateString()) return `Today ${t}`;
    day.setDate(day.getDate() + 1);
    if (d.toDateString() === day.toDateString()) return `Tomorrow ${t}`;
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric" }) + ` ${t}`;
  }
</script>

<div class="rm">
  <div class="head">
    <span class="ic"><Icon name="bell" size={13} /></span>
    <b>Reminders</b>
    <span class="n">{open}</span>
    {#if items.some((i) => i.done)}<button class="clr" data-interactive onclick={clearDone}>Clear done</button>{/if}
  </div>
  <div class="list">
    {#each sorted as { it, i } (i)}
      <div class="it" class:done={it.done}>
        <button class="ck" data-interactive onclick={() => toggle(i)} aria-label="Done">{#if it.done}<Icon name="check" size={10} stroke={3} />{/if}</button>
        <div class="tx">
          <span>{it.text}</span>
          {#if it.at}<small class:late={!it.done && it.at < now}>{due(it.at)}</small>{/if}
        </div>
        <button class="x" data-interactive onclick={() => remove(i)} aria-label="Delete"><Icon name="close" size={10} /></button>
      </div>
    {:else}
      <span class="tertiary none">No reminders</span>
    {/each}
  </div>
  {#if height >= 150}
    <form class="new" onsubmit={(e) => (e.preventDefault(), add())}>
      <input placeholder="New reminder" bind:value={text} />
      {#if text}
        <div class="when">
          {#each QUICK as [l, f]}<button type="button" class="chip" data-interactive onclick={() => add(f())}>{l}</button>{/each}
          <input type="datetime-local" bind:value={when} />
        </div>
      {/if}
    </form>
  {/if}
</div>

<style>
  .rm {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .ic {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #ff9f0a;
    color: #fff;
    display: grid;
    place-items: center;
  }
  .n {
    margin-left: auto;
    font-size: 20px;
    font-weight: 600;
  }
  .clr {
    border: none;
    background: none;
    color: var(--accent);
    font: 11px var(--font);
    cursor: pointer;
    order: 3;
  }
  .list {
    flex: 1;
    overflow-y: auto;
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
  }
  .it {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    padding: 5px 0;
    border-bottom: 1px solid var(--sep);
  }
  .ck {
    flex: none;
    width: 16px;
    height: 16px;
    margin-top: 1px;
    border-radius: 50%;
    border: 1.5px solid var(--text-3);
    background: none;
    color: #fff;
    display: grid;
    place-items: center;
    cursor: pointer;
    padding: 0;
  }
  .done .ck {
    background: #ff9f0a;
    border-color: #ff9f0a;
  }
  .tx {
    flex: 1;
    display: flex;
    flex-direction: column;
    font-size: 12.5px;
    min-width: 0;
  }
  .done .tx span {
    color: var(--text-3);
    text-decoration: line-through;
  }
  .tx small {
    font-size: 11px;
    color: var(--text-2);
  }
  .tx small.late {
    color: #ff453a;
  }
  .x {
    border: none;
    background: none;
    color: var(--text-3);
    cursor: pointer;
    opacity: 0;
  }
  .it:hover .x {
    opacity: 1;
  }
  .none {
    font-size: 12px;
    padding-top: 4px;
  }
  .new {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .new input {
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 5px 8px;
    min-width: 0;
    color-scheme: inherit;
  }
  .when {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
    align-items: center;
  }
  .when input {
    flex: 1;
    padding: 3px 6px;
    font-size: 11px;
  }
  .chip {
    border: none;
    background: var(--fill-2);
    color: var(--text);
    border-radius: 999px;
    font: 11px var(--font);
    padding: 3px 8px;
    cursor: pointer;
  }
</style>
