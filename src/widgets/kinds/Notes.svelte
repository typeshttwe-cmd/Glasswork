<script lang="ts">
  let { cfg, save }: { cfg: any; save: (patch: Record<string, any>) => void } = $props();
  let text = $state("");
  let editing = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  // Take the saved text unless the user is typing (their copy wins).
  $effect(() => {
    const saved = cfg.text ?? "";
    if (!editing) text = saved;
  });

  function input() {
    editing = true;
    clearTimeout(timer);
    timer = setTimeout(flush, 600);
  }

  function flush() {
    clearTimeout(timer);
    if ((cfg.text ?? "") !== text) save({ text });
  }

  const COLORS = ["#ffd60a", "#ff9f0a", "#30d158", "#64d2ff", "#bf5af2", "#ff375f"];
  const color = $derived(cfg.color ?? COLORS[0]);
</script>

<div class="notes" style="--note:{color}">
  <div class="head">
    <span class="wlabel">Notes</span>
    <span class="dots" data-interactive>
      {#each COLORS as c}
        <button aria-label="Note color" class:on={c === color} style="background:{c}" onclick={() => save({ color: c })}></button>
      {/each}
    </span>
  </div>
  <textarea
    bind:value={text}
    oninput={input}
    onblur={() => {
      flush();
      editing = false;
    }}
    placeholder="Write something…"
    spellcheck="false"
  ></textarea>
</div>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 14px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--note) 26%, transparent), color-mix(in srgb, var(--note) 12%, transparent));
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
  }
  .dots {
    display: flex;
    gap: 4px;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .notes:hover .dots {
    opacity: 1;
  }
  .dots button {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    border: 0;
    padding: 0;
  }
  .dots button.on {
    box-shadow: 0 0 0 2px var(--text-2);
  }
  textarea {
    flex: 1;
    resize: none;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 13.5px;
    line-height: 1.45;
  }
  textarea::placeholder {
    color: var(--text-3);
  }
</style>
