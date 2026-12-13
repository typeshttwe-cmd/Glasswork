<script lang="ts">
  type Item = { id: string; text: string; done: boolean };
  let { cfg, save }: { cfg: any; save: (patch: Record<string, any>) => void } = $props();
  let draft = $state("");
  const items = $derived<Item[]>(cfg.items ?? []);
  const left = $derived(items.filter((i) => !i.done).length);

  const put = (next: Item[]) => save({ items: next });

  function add() {
    const text = draft.trim();
    if (!text) return;
    put([...items, { id: Math.random().toString(36).slice(2, 9), text, done: false }]);
    draft = "";
  }
</script>

<div class="todo">
  <div class="head">
    <span class="wlabel">Reminders</span>
    <span class="count" class:zero={!left}>{left}</span>
  </div>
  <ul class="scroll">
    {#each items as it (it.id)}
      <li class:done={it.done}>
        <button
          class="check"
          aria-label={it.done ? "Mark as not done" : "Mark as done"}
          onclick={() => put(items.map((x) => (x.id === it.id ? { ...x, done: !x.done } : x)))}
        ></button>
        <span class="text">{it.text}</span>
        <button class="del" aria-label="Delete" onclick={() => put(items.filter((x) => x.id !== it.id))}>×</button>
      </li>
    {:else}
      <li class="empty tertiary">No reminders</li>
    {/each}
  </ul>
  <input
    class="new"
    placeholder="New reminder"
    bind:value={draft}
    onkeydown={(e) => e.key === "Enter" && add()}
  />
</div>

<style>
  .todo {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 14px 10px;
    gap: 6px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .head .wlabel {
    color: var(--accent);
  }
  .count {
    font-size: 22px;
    font-weight: 700;
    line-height: 1;
  }
  .count.zero {
    color: var(--text-3);
  }
  ul {
    flex: 1;
    list-style: none;
    margin: 0;
    padding: 0;
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 28px;
    border-bottom: 1px solid var(--sep);
  }
  .check {
    flex: none;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 1.5px solid var(--text-3);
    background: transparent;
    padding: 0;
    transition: all 0.15s;
  }
  li.done .check {
    border-color: var(--accent);
    background: var(--accent) radial-gradient(circle, #fff 0 3px, transparent 3.5px);
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  li.done .text {
    color: var(--text-3);
    text-decoration: line-through;
  }
  .del {
    border: 0;
    background: transparent;
    color: var(--text-3);
    font-size: 16px;
    opacity: 0;
  }
  li:hover .del {
    opacity: 1;
  }
  .empty {
    border: 0;
    justify-content: center;
    font-size: 12px;
  }
  .new {
    border: 0;
    outline: none;
    background: var(--fill);
    border-radius: 7px;
    padding: 6px 9px;
    color: var(--text);
    font: inherit;
  }
</style>
