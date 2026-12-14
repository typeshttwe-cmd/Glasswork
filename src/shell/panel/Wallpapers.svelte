<script lang="ts">
  // Wallpaper picker: images from Pictures\Wallpapers, Pictures and the
  // Windows wallpaper folder. "Everywhere" sets Glasswork's wallpaper
  // (and so the dynamic colour scheme); "This workspace" sets the Windows
  // wallpaper of the current virtual desktop only.
  import { onMount } from "svelte";
  import { call, imageUrl, type Settings } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { shell } from "../store.svelte";

  let { env, onclose }: { env: string; onclose: () => void } = $props();
  let list = $state<string[]>([]);
  let scope = $state<"all" | "ws">("all");
  let msg = $state("");
  const current = $derived(live.settings?.wallpaper.staticPath ?? "");

  async function setAll(p: string) {
    if (!live.settings) return;
    const s: Settings = JSON.parse(JSON.stringify(live.settings));
    s.wallpaper.staticPath = p;
    s.wallpaper.mode = "static";
    await call("save_settings", { settings: s }).catch((e) => (msg = String(e)));
  }
  async function setWs(p: string) {
    try {
      await call("workspace_wallpaper", { index: shell.ws.current, path: p });
      msg = `Set for workspace ${shell.ws.current + 1}`;
    } catch (e) {
      msg = String(e);
    }
  }
  async function browse() {
    const p = await call<string | null>("pick_path", { kind: "image" }).catch(() => null);
    if (p) (scope === "all" ? setAll : setWs)(p);
  }
  onMount(async () => {
    list = await call<string[]>("wallpapers_list").catch(() => []);
  });
</script>

<div class="wp {env}">
  <div class="head">
    <div class="seg">
      <button class:on={scope === "all"} onclick={() => (scope = "all")}>Everywhere</button>
      <button class:on={scope === "ws"} onclick={() => (scope = "ws")}>Workspace {shell.ws.current + 1}</button>
    </div>
    {#if msg}<span class="msg">{msg}</span>{/if}
    <button class="browse" onclick={browse}><Icon name="folder" size={14} /> Browse…</button>
    <button class="browse" aria-label="Close" onclick={onclose}><Icon name="close" size={14} /></button>
  </div>
  <div class="strip">
    {#each list as p (p)}
      <button class="th" class:cur={scope === "all" && p === current} title={p.split("\\").pop()} onclick={() => (scope === "all" ? setAll : setWs)(p)}>
        <img src={imageUrl(p)} alt="" loading="lazy" />
      </button>
    {:else}
      <div class="none">No images found in Pictures\Wallpapers or Pictures. Use Browse….</div>
    {/each}
  </div>
</div>

<style>
  .wp {
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: min(1100px, 88vw);
    --w-fg: rgb(var(--p-on-surface));
    --w-dim: rgb(var(--p-on-surface-variant));
    --w-acc: rgb(var(--p-primary));
    --w-on-acc: rgb(var(--p-on-primary));
    --w-cont: rgb(var(--p-surface-container));
    --w-r: 16px;
  }
  .wp.serpantinum {
    --w-fg: rgb(var(--p-text));
    --w-dim: rgb(var(--p-subtext0));
    --w-acc: rgb(var(--p-mauve));
    --w-on-acc: rgb(var(--p-crust));
    --w-cont: rgb(var(--p-surface0));
    --w-r: 8px;
  }
  .head {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .seg {
    display: flex;
    padding: 3px;
    border-radius: 999px;
    background: var(--w-cont);
  }
  .seg button {
    padding: 6px 14px;
    border-radius: 999px;
    font-size: 12.5px;
    color: var(--w-dim);
  }
  .seg button.on {
    background: var(--w-acc);
    color: var(--w-on-acc);
    font-weight: 600;
  }
  .msg {
    font-size: 12px;
    color: var(--w-dim);
  }
  .browse {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 6px 12px;
    border-radius: 999px;
    background: var(--w-cont);
    color: var(--w-fg);
    font-size: 12.5px;
  }
  .browse:first-of-type {
    margin-left: auto;
  }
  .strip {
    display: flex;
    gap: 10px;
    overflow-x: auto;
    padding-bottom: 6px;
    scrollbar-width: thin;
  }
  .th {
    flex: none;
    width: 200px;
    height: 120px;
    border-radius: var(--w-r);
    overflow: hidden;
    outline: 3px solid transparent;
    transition: transform 0.3s cubic-bezier(0.38, 1.21, 0.22, 1), outline-color 0.2s;
    background: var(--w-cont);
  }
  .th:hover {
    transform: translateY(-4px) scale(1.03);
  }
  .th.cur {
    outline-color: var(--w-acc);
  }
  .th img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .none {
    padding: 24px;
    color: var(--w-dim);
    font-size: 13px;
  }
</style>
