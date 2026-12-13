<script lang="ts">
  import type { KindProps } from "../props";
  import { call, wallpaperUrl, inApp } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  let { width }: KindProps = $props();
  let walls = $state<{ path: string; width: number; height: number }[]>([]);
  $effect(() => {
    call<any[]>("wallpaper_info").then((w) => (walls = w ?? []));
  });
  const w = $derived(walls[0]);
  const name = $derived(w?.path.split(/[\\/]/).pop() ?? "");
  const folder = $derived(w?.path.replace(/[\\/][^\\/]*$/, "") ?? "");
</script>

<div class="wi">
  {#if width >= 280 && inApp}<div class="thumb" style="background-image:url({wallpaperUrl()})"></div>{/if}
  <div class="tx">
    <span class="wlabel">Wallpaper</span>
    {#if w}
      <b title={w.path}>{name.replace(/\.[^.]+$/, "") || "Solid color"}</b>
      <span class="secondary">{w.width} × {w.height}{walls.length > 1 ? ` · ${walls.length} displays` : ""}</span>
      <button class="lnk" data-interactive onclick={() => call("open_target", { target: folder })}><Icon name="folder" size={11} /> Show in folder</button>
    {:else}
      <span class="tertiary">No wallpaper image</span>
    {/if}
  </div>
</div>

<style>
  .wi {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    gap: 12px;
    align-items: center;
  }
  .thumb {
    flex: none;
    width: 40%;
    height: 100%;
    border-radius: 10px;
    background-size: cover;
    background-position: center;
  }
  .tx {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
  }
  b {
    font-size: 14px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .lnk {
    align-self: flex-start;
    border: none;
    background: none;
    color: var(--accent);
    font: 11.5px var(--font);
    cursor: pointer;
    padding: 0;
    display: inline-flex;
    gap: 4px;
    align-items: center;
  }
</style>
