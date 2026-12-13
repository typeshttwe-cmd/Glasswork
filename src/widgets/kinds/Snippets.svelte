<script lang="ts">
  import type { KindProps } from "../props";
  import { call } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  type Snip = { label: string; text: string };
  let { cfg, save }: KindProps = $props();
  const snips = $derived<Snip[]>(cfg.snippets ?? []);
  let copied = $state(-1);
  let adding = $state(false);
  let label = $state("");
  let text = $state("");
  async function copy(i: number) {
    await call("clipboard_set", { text: snips[i].text }).catch(() => navigator.clipboard?.writeText(snips[i].text));
    copied = i;
    setTimeout(() => (copied = copied === i ? -1 : copied), 1200);
  }
  function add() {
    if (!text.trim()) return;
    save({ snippets: [...snips, { label: label.trim() || text.trim().slice(0, 24), text }] });
    label = text = "";
    adding = false;
  }
  const remove = (i: number) => save({ snippets: snips.filter((_, k) => k !== i) });
</script>

<div class="sn">
  <div class="head"><span class="wlabel">Snippets</span><button class="addb" data-interactive onclick={() => (adding = !adding)} aria-label="Add snippet"><Icon name={adding ? "close" : "plus"} size={11} /></button></div>
  {#if adding}
    <form class="new" onsubmit={(e) => (e.preventDefault(), add())}>
      <input placeholder="Name (optional)" bind:value={label} />
      <textarea placeholder="Text to copy" bind:value={text} rows="2"></textarea>
      <button class="btn primary" type="submit">Save</button>
    </form>
  {:else}
    <div class="list">
      {#each snips as s, i}
        <div class="s">
          <button class="cp" data-interactive onclick={() => copy(i)} title={s.text}>
            <span class="l">{s.label}</span>
            <span class="state" class:ok={copied === i}><Icon name={copied === i ? "check" : "copy"} size={12} /></span>
          </button>
          <button class="x" data-interactive onclick={() => remove(i)} aria-label="Delete"><Icon name="close" size={9} /></button>
        </div>
      {:else}
        <span class="tertiary none">Save text you paste often — an address, a signature, a code — and copy it with one click.</span>
      {/each}
    </div>
  {/if}
</div>

<style>
  .sn {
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
  .list {
    flex: 1;
    overflow-y: auto;
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .s {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .cp {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    border: none;
    border-radius: 8px;
    background: var(--fill);
    color: var(--text);
    font: 12px var(--font);
    padding: 6px 9px;
    cursor: pointer;
    text-align: left;
  }
  .cp:hover {
    background: var(--fill-2);
  }
  .l {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .state {
    color: var(--text-3);
  }
  .state.ok {
    color: #30d158;
  }
  .x {
    border: none;
    background: none;
    color: var(--text-3);
    cursor: pointer;
    opacity: 0;
  }
  .s:hover .x {
    opacity: 1;
  }
  .none {
    font-size: 11.5px;
  }
  .new {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .new input,
  .new textarea {
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 4px 8px;
    resize: none;
  }
</style>
