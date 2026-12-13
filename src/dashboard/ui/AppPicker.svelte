<script lang="ts">
  import { onMount } from "svelte";
  import { call, iconUrl } from "../../lib/api";

  type App = { name: string; id: string; target: string; exe: string | null };
  let { onpick, onclose }: { onpick: (a: App) => void; onclose: () => void } = $props();
  let apps = $state<App[]>([]);
  let q = $state("");
  let input: HTMLInputElement | undefined = $state();

  onMount(async () => {
    input?.focus();
    apps = await call<App[]>("apps_list");
  });

  const shown = $derived(q ? apps.filter((a) => a.name.toLowerCase().includes(q.toLowerCase())) : apps);
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" onclick={onclose}>
  <div class="sheet glass" onclick={(e) => e.stopPropagation()}>
    <div class="top">
      <input class="field" placeholder="Search apps" bind:value={q} bind:this={input} onkeydown={(e) => e.key === "Escape" && onclose()} />
      <button class="btn" onclick={onclose}>Cancel</button>
    </div>
    <div class="grid scroll">
      {#each shown as a (a.id)}
        <button class="app" onclick={() => onpick(a)} title={a.name}>
          <img src={iconUrl(a.target, 64)} alt="" loading="lazy" />
          <span>{a.name}</span>
        </button>
      {:else}
        <p class="tertiary">{apps.length ? "No matches" : "Loading apps…"}</p>
      {/each}
    </div>
  </div>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.25);
    animation: fade-up 0.2s var(--ease-out);
  }
  .sheet {
    width: 620px;
    max-width: calc(100vw - 60px);
    height: 520px;
    max-height: calc(100vh - 80px);
    display: flex;
    flex-direction: column;
    --radius: 16px;
    --glass-a: 0.94;
  }
  .sheet > * {
    position: relative;
    z-index: 3;
  }
  .top {
    display: flex;
    gap: 8px;
    padding: 14px;
    border-bottom: 1px solid var(--sep);
  }
  .top input {
    flex: 1;
  }
  .grid {
    flex: 1;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    align-content: start;
    gap: 4px;
    padding: 12px;
  }
  .app {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 10px 4px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
  }
  .app:hover {
    background: var(--fill-2);
  }
  .app img {
    width: 44px;
    height: 44px;
  }
  .app span {
    font-size: 11.5px;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
