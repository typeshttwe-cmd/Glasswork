<script lang="ts">
  // Serpantinum's system panel: quick actions, sliders, media and the
  // notification list.
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { shell } from "../store.svelte";

  let { onclose }: { onclose: () => void } = $props();
  let dnd = $state(false);
  let bright = $state(70);
  call<boolean>("focus_get").then((v) => (dnd = v)).catch(() => {});
  const vol = $derived(live.volume ? Math.round(live.volume.level * 100) : 0);
  const wifi = $derived(shell.radios?.wifi);

  const quick = $derived([
    { id: "wifi", icon: shell.radio("wifi") ? "wifi" : "wifi-off", label: "Wi-Fi", sub: wifi?.connected ? wifi.ssid ?? "Connected" : "Off", on: shell.radio("wifi"), run: () => shell.toggleRadio("wifi") },
    { id: "bt", icon: "bluetooth", label: "Bluetooth", sub: shell.radio("bluetooth") ? "On" : "Off", on: shell.radio("bluetooth"), run: () => shell.toggleRadio("bluetooth") },
    { id: "dnd", icon: dnd ? "bell-off" : "bell", label: "Silence", sub: dnd ? "On" : "Off", on: dnd, run: () => call("focus_set", { on: !dnd }).then(() => (dnd = !dnd)) },
    { id: "tile", icon: "layers", label: "Tiling", sub: shell.wm.on ? shell.wm.layout : "Floating", on: shell.wm.on, run: () => shell.action("toggletiling") },
    { id: "wall", icon: "image", label: "Wallpaper", sub: "Pick", on: false, run: () => { onclose(); call("shell_open", { drawer: "wallpapers" }); } },
    { id: "clip", icon: "copy", label: "Clipboard", sub: "History", on: false, run: () => { onclose(); call("shell_open", { drawer: "clipboard" }); } },
  ]);
</script>

<div class="sys">
  <div class="quick">
    {#each quick as q (q.id)}
      <button class="q" class:on={q.on} onclick={q.run}>
        <span class="qi"><Icon name={q.icon} size={16} /></span>
        <span class="qt"><b>{q.label}</b><span>{q.sub}</span></span>
      </button>
    {/each}
  </div>

  <div class="slider">
    <button aria-label="Mute" onclick={() => call("set_mute", { muted: !live.volume?.muted })}><Icon name={live.volume?.muted ? "volume-mute" : "volume"} size={16} /></button>
    <input type="range" min="0" max="100" value={vol} oninput={(e) => call("set_volume", { level: +(e.currentTarget as HTMLInputElement).value / 100 })} />
    <span>{vol}</span>
  </div>
  <div class="slider">
    <span class="ic"><Icon name="sun" size={16} /></span>
    <input type="range" min="0" max="100" bind:value={bright} onchange={() => call("set_brightness", { level: bright / 100 }).catch(() => {})} />
    <span>{bright}</span>
  </div>

  {#if live.media}
    <div class="media">
      {#if live.art}<img src={live.art} alt="" />{:else}<span class="ph"><Icon name="music" size={18} /></span>{/if}
      <div class="mi"><b>{live.media.title}</b><span>{live.media.artist}</span></div>
      <button aria-label="Previous" onclick={() => call("media_command", { action: "previous" })}><Icon name="prev" size={13} /></button>
      <button class="pp" aria-label="Play or pause" onclick={() => call("media_command", { action: "toggle" })}><Icon name={live.media.playing ? "pause" : "play"} size={14} /></button>
      <button aria-label="Next" onclick={() => call("media_command", { action: "next" })}><Icon name="next" size={13} /></button>
    </div>
  {/if}

  <div class="nh">
    <b>Notifications</b>
    {#if shell.notices.length}<button onclick={() => call("notices_dismiss", {})}>clear</button>{/if}
  </div>
  <div class="nlist">
    {#each shell.notices.slice(0, 30) as n (n.id)}
      <div class="n">
        <span class="src">{n.source}</span>
        <b>{n.title}</b>
        {#if n.body}<span class="body">{n.body}</span>{/if}
      </div>
    {:else}
      <span class="empty">all quiet</span>
    {/each}
  </div>
</div>

<style>
  .sys {
    width: 380px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    color: rgb(var(--p-text));
  }
  .quick {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .q {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgb(var(--p-surface0));
    text-align: left;
    color: rgb(var(--p-text));
    transition: background 0.2s;
  }
  .q:hover {
    background: rgb(var(--p-surface1));
  }
  .qi {
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 6px;
    display: grid;
    place-items: center;
    background: rgb(var(--p-surface1));
  }
  .q.on .qi {
    background: rgb(var(--p-mauve));
    color: rgb(var(--p-crust));
  }
  .qt {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .qt b {
    font-size: 12.5px;
  }
  .qt span {
    font-size: 11px;
    color: rgb(var(--p-subtext0));
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .slider {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 6px 10px;
    border-radius: 8px;
    background: rgb(var(--p-mantle));
  }
  .slider button,
  .slider .ic {
    color: rgb(var(--p-mauve));
    display: grid;
  }
  .slider input {
    flex: 1;
    accent-color: rgb(var(--p-mauve));
  }
  .slider span:last-child {
    width: 26px;
    text-align: right;
    font-size: 11.5px;
    color: rgb(var(--p-subtext0));
  }
  .media {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 8px;
    border-radius: 8px;
    background: rgb(var(--p-surface0));
  }
  .media img,
  .ph {
    width: 38px;
    height: 38px;
    border-radius: 6px;
    object-fit: cover;
    display: grid;
    place-items: center;
    background: rgb(var(--p-surface1));
  }
  .mi {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .mi b,
  .mi span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 12px;
  }
  .mi span {
    color: rgb(var(--p-subtext0));
  }
  .media button {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: 6px;
    color: rgb(var(--p-text));
  }
  .media .pp {
    background: rgb(var(--p-mauve));
    color: rgb(var(--p-crust));
  }
  .nh {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .nh button {
    color: rgb(var(--p-mauve));
    font-size: 12px;
  }
  .nlist {
    max-height: 240px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    scrollbar-width: none;
  }
  .n {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: 8px;
    border-left: 3px solid rgb(var(--p-mauve));
    background: rgb(var(--p-mantle));
    font-size: 12px;
  }
  .src {
    font-size: 10.5px;
    color: rgb(var(--p-subtext0));
  }
  .body {
    color: rgb(var(--p-subtext0));
  }
  .empty {
    color: rgb(var(--p-overlay0));
    font-size: 12px;
    padding: 8px 0;
    text-align: center;
  }
</style>
