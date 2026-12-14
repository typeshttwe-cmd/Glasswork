<script lang="ts">
  // Clipboard history (kept by Glasswork while "Clipboard history" is on).
  import { onMount } from "svelte";
  import { call, type Settings } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";

  let { env, onclose }: { env: string; onclose: () => void } = $props();
  let list = $state<string[]>([]);
  let q = $state("");
  let sel = $state(0);
  let input: HTMLInputElement;
  const on = $derived(live.settings?.spotlight.clipboardHistory ?? false);
  const shown = $derived(list.filter((t) => !q || t.toLowerCase().includes(q.toLowerCase())).slice(0, 60));

  async function load() {
    list = await call<string[]>("clipboard_list").catch(() => []);
  }
  async function enable() {
    if (!live.settings) return;
    const s: Settings = JSON.parse(JSON.stringify(live.settings));
    s.spotlight.clipboardHistory = true;
    await call("save_settings", { settings: s }).catch(() => {});
  }
  async function pick(t: string) {
    await call("clipboard_set", { text: t }).catch(() => {});
    onclose();
  }
  function key(e: KeyboardEvent) {
    if (e.key === "ArrowDown") sel = Math.min(shown.length - 1, sel + 1);
    else if (e.key === "ArrowUp") sel = Math.max(0, sel - 1);
    else if (e.key === "Enter" && shown[sel]) pick(shown[sel]);
    else return;
    e.preventDefault();
  }
  onMount(() => {
    load();
    setTimeout(() => input?.focus(), 30);
  });
</script>

<div class="clip {env}">
  <div class="lfield">
    <Icon name="copy" size={16} />
    <input bind:this={input} bind:value={q} onkeydown={key} placeholder="Search clipboard history" spellcheck="false" />
    {#if list.length}<button class="clr" onclick={() => call("clipboard_clear").then(load)}>Clear</button>{/if}
  </div>
  <div class="list">
    {#if !on}
      <div class="none">
        Clipboard history is off.
        <button class="en" onclick={enable}>Turn on clipboard history</button>
        <span class="small">Glasswork then remembers the last 50 texts you copy, in memory only.</span>
      </div>
    {:else}
      {#each shown as t, i (i + t)}
        <button class="it" class:sel={sel === i} onmouseenter={() => (sel = i)} onclick={() => pick(t)}>{t}</button>
      {:else}
        <div class="none">Nothing copied yet</div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .clip {
    display: flex;
    flex-direction: column;
    gap: 8px;
    --c-fg: rgb(var(--p-on-surface));
    --c-dim: rgb(var(--p-on-surface-variant));
    --c-sel: rgb(var(--p-on-surface) / 0.08);
    --c-field: rgb(var(--p-surface-container));
    --c-acc: rgb(var(--p-primary));
    --c-r: 18px;
  }
  .clip.serpantinum {
    --c-fg: rgb(var(--p-text));
    --c-dim: rgb(var(--p-subtext0));
    --c-sel: rgb(var(--p-surface0));
    --c-field: rgb(var(--p-mantle));
    --c-acc: rgb(var(--p-mauve));
    --c-r: 8px;
  }
  .lfield {
    display: flex;
    gap: 10px;
    align-items: center;
    height: 44px;
    padding: 0 14px;
    border-radius: var(--c-r);
    background: var(--c-field);
    color: var(--c-dim);
  }
  input {
    flex: 1;
    border: 0;
    outline: 0;
    background: none;
    color: var(--c-fg);
    font: inherit;
    font-size: 14px;
  }
  .clr {
    font-size: 12px;
    color: var(--c-acc);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 380px;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .it {
    text-align: left;
    padding: 9px 12px;
    border-radius: calc(var(--c-r) - 6px);
    color: var(--c-fg);
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex: none;
  }
  .it.sel {
    background: var(--c-sel);
  }
  .none {
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: center;
    color: var(--c-dim);
    font-size: 13px;
  }
  .en {
    padding: 8px 16px;
    border-radius: 999px;
    background: var(--c-acc);
    color: #000;
    font-weight: 600;
  }
  .small {
    font-size: 11.5px;
  }
</style>
