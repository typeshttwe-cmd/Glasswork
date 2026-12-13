<script lang="ts">
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { clock } from "../../lib/format";
  import { tick, album, mediaPosition, mediaCmd } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { width, height, variant }: KindProps = $props();
  const m = $derived(live.media);
  const pos = $derived((void tick.now, mediaPosition(performance.now())));
  const vinyl = $derived(variant === "vinyl");
  const minimal = $derived(variant === "minimal");
  const tall = $derived(height >= 300);
  const art = $derived(tall ? Math.min(width - 40, height - 150) : Math.min(height - 24, width * 0.4, 150));
  function seek(e: MouseEvent) {
    if (!m?.canSeek || !m.duration) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    mediaCmd("seek", ((e.clientX - r.left) / r.width) * m.duration);
  }
</script>

<div class="pl" class:tall class:minimal style="--al:{album.color}">
  {#if live.art && !minimal}<div class="wash" style="background-image:url({live.art})"></div>{/if}
  {#if !m}
    <div class="empty"><Icon name="disc" size={30} /><span class="secondary">Nothing playing</span><small class="tertiary">Play music in Spotify, a browser or any media app</small></div>
  {:else}
    {#if width >= 200 && !minimal}
      <div class="cover" class:vinyl class:spin={vinyl && m.playing} style="width:{art}px;height:{art}px">
        {#if vinyl}<div class="disc"></div>{/if}
        {#if live.art}<img src={live.art} alt="" />{:else}<div class="ph"><Icon name="music" size={art / 3} /></div>{/if}
      </div>
    {/if}
    <div class="info">
      <div class="meta">
        <div class="title">{m.title || "Unknown"}</div>
        <div class="artist">{m.artist}{m.album && width >= 300 ? ` — ${m.album}` : ""}</div>
      </div>
      {#if height >= 120 && m.duration > 0}
        <div class="seek">
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="bar" data-interactive onclick={seek}><i style="width:{(pos / m.duration) * 100}%"></i></div>
          <div class="times"><span>{clock(pos)}</span><span>-{clock(Math.max(0, m.duration - pos))}</span></div>
        </div>
      {/if}
      <div class="ctl">
        <button data-interactive aria-label="Previous" disabled={!m.canPrevious} onclick={() => mediaCmd("previous")}><Icon name="prev" size={18} /></button>
        <button data-interactive class="main" aria-label={m.playing ? "Pause" : "Play"} onclick={() => mediaCmd("toggle")}><Icon name={m.playing ? "pause" : "play"} size={24} /></button>
        <button data-interactive aria-label="Next" disabled={!m.canNext} onclick={() => mediaCmd("next")}><Icon name="next" size={18} /></button>
      </div>
      {#if width >= 300 && height >= 150}<div class="src tertiary">{m.source}</div>{/if}
    </div>
  {/if}
</div>

<style>
  .pl {
    position: relative;
    height: 100%;
    padding: 12px;
    display: flex;
    gap: 14px;
    align-items: center;
    overflow: hidden;
  }
  .pl.tall {
    flex-direction: column;
    justify-content: center;
  }
  .wash {
    position: absolute;
    inset: -30%;
    background-size: cover;
    background-position: center;
    filter: blur(40px) saturate(1.5);
    opacity: 0.45;
    z-index: 0;
  }
  .pl > * {
    position: relative;
    z-index: 1;
  }
  .cover {
    flex: none;
    position: relative;
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 10px 26px -8px rgb(0 0 0 / 0.55);
  }
  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .cover.vinyl {
    border-radius: 50%;
    overflow: visible;
  }
  .cover.vinyl img {
    border-radius: 50%;
    clip-path: circle(50%);
    -webkit-mask: radial-gradient(circle, transparent 7%, #000 7.5%);
    mask: radial-gradient(circle, transparent 7%, #000 7.5%);
  }
  .disc {
    position: absolute;
    inset: -6%;
    border-radius: 50%;
    background: repeating-radial-gradient(circle, #111 0 2px, #1c1c1c 2px 4px);
    z-index: -1;
  }
  .cover.spin {
    animation: spin 8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .ph {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--text-3);
  }
  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    justify-content: center;
  }
  .tall .info {
    flex: none;
    width: 100%;
    text-align: center;
  }
  .title {
    font-weight: 600;
    font-size: 14px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .artist {
    color: var(--text-2);
    font-size: 12.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bar {
    height: 5px;
    border-radius: 3px;
    background: var(--fill-2);
    cursor: pointer;
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--al);
    border-radius: 3px;
  }
  .times {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
    margin-top: 3px;
  }
  .ctl {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 16px;
  }
  .ctl button {
    border: none;
    background: none;
    color: var(--text);
    cursor: pointer;
    display: grid;
    place-items: center;
    padding: 2px;
  }
  .ctl button:disabled {
    opacity: 0.3;
  }
  .ctl .main {
    width: 40px;
    height: 40px;
    border-radius: 50%;
    background: var(--fill-2);
  }
  .src {
    font-size: 10.5px;
    text-align: center;
  }
  .empty {
    margin: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    text-align: center;
    color: var(--text-3);
    font-size: 12px;
  }
</style>
