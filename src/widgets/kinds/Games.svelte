<script lang="ts">
  import type { KindProps } from "../props";
  import { call, iconUrl, imageUrl, inApp } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  type Game = { id: string; name: string; store: string; cover: string | null; icon: string | null; lastPlayed: number | null };
  let { cfg, width, height }: KindProps = $props();
  let games = $state<Game[] | null>(null);
  let q = $state("");
  let launching = $state("");
  $effect(() => {
    call<Game[]>("games_list").then((g) => (games = g)).catch(() => (games = []));
  });
  const list = $derived((games ?? []).filter((g) => (!cfg.store || g.store === cfg.store) && (!q || g.name.toLowerCase().includes(q.toLowerCase()))));
  const tile = $derived(width >= 500 ? 96 : 78);
  const cols = $derived(Math.max(2, Math.floor((width - 24) / (tile + 8))));
  const rows = $derived(Math.max(1, Math.floor((height - (height >= 220 ? 70 : 40)) / (tile * 1.33 + 8))));
  const shown = $derived(list.slice(0, cols * rows));
  async function play(g: Game) {
    launching = g.id;
    await call("games_launch", { id: g.id }).catch(() => {});
    setTimeout(() => (launching = ""), 2500);
  }
  const art = (g: Game) => (g.cover ? (inApp ? imageUrl(g.cover) : g.cover) : null);
</script>

<div class="gm">
  <div class="head">
    <span class="wlabel">Games</span>
    {#if height >= 220}<input placeholder="Search" bind:value={q} />{/if}
    <span class="tertiary n">{list.length}</span>
  </div>
  {#if games === null}
    <span class="tertiary">Looking for games…</span>
  {:else if !list.length}
    <div class="empty"><Icon name="gamepad" size={28} /><span>{q ? "No matches" : "No Steam or Epic games found"}</span></div>
  {:else}
    <div class="grid" style="grid-template-columns:repeat({cols}, 1fr)">
      {#each shown as g (g.id)}
        <button class="g" class:busy={launching === g.id} data-interactive onclick={() => play(g)} title="Play {g.name}">
          <div class="cv" style="height:{tile * 1.33}px">
            {#if art(g)}<img src={art(g)} alt="" loading="lazy" />{:else if g.icon}<img class="ico" src={iconUrl(g.icon, 64)} alt="" /><span class="nm">{g.name}</span>{:else}<span class="nm">{g.name}</span>{/if}
            <span class="play"><Icon name="play" size={14} /></span>
            <span class="badge">{g.store === "steam" ? "Steam" : "Epic"}</span>
          </div>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .gm {
    height: 100%;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .head input {
    flex: 1;
    min-width: 0;
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 3px 8px;
  }
  .n {
    margin-left: auto;
    font-size: 11px;
  }
  .grid {
    display: grid;
    gap: 8px;
  }
  .g {
    all: unset;
    cursor: pointer;
  }
  .cv {
    position: relative;
    border-radius: 9px;
    overflow: hidden;
    background: linear-gradient(160deg, var(--fill-3), var(--fill));
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    box-shadow: 0 6px 14px -8px rgb(0 0 0 / 0.6);
    transition: transform 0.2s;
  }
  .g:hover .cv {
    transform: translateY(-2px) scale(1.03);
  }
  .g.busy .cv {
    animation: pulse 0.8s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    to {
      opacity: 0.5;
    }
  }
  .cv img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .cv img.ico {
    position: static;
    width: 36px;
    height: 36px;
  }
  .nm {
    font-size: 11px;
    text-align: center;
    padding: 0 6px;
    font-weight: 600;
  }
  .play {
    position: absolute;
    right: 6px;
    bottom: 6px;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.9);
    color: #000;
    display: grid;
    place-items: center;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .g:hover .play {
    opacity: 1;
  }
  .badge {
    position: absolute;
    left: 5px;
    top: 5px;
    font-size: 9px;
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgb(0 0 0 / 0.5);
    color: #fff;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: var(--text-2);
    font-size: 12px;
  }
</style>
