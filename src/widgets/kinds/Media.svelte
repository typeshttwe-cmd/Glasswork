<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { clock } from "../../lib/format";
  import { dominantColor } from "../../lib/color";
  import Icon from "../../lib/Icon.svelte";

  let { width, height }: { width: number; height: number } = $props();
  let now = $state(performance.now());
  let tint = $state("rgb(255 255 255)");

  onMount(() => {
    const t = setInterval(() => (now = performance.now()), 500);
    return () => clearInterval(t);
  });

  $effect(() => {
    if (live.art) dominantColor(live.art).then((c) => (tint = c));
  });

  const m = $derived(live.media);
  const pos = $derived(
    m ? Math.min(m.duration || Infinity, m.position + (m.playing ? (now - live.mediaAt) / 1000 : 0)) : 0,
  );
  const art = $derived(Math.min(height - 28, width * 0.42, 140));
  const cmd = (action: string, value?: number) => call("media_command", { action, value });

  function seek(e: MouseEvent) {
    if (!m?.canSeek || !m.duration) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    cmd("seek", ((e.clientX - r.left) / r.width) * m.duration);
  }
</script>

<div class="media" style="--tint:{tint}">
  {#if live.art}<div class="wash" style="background-image:url({live.art})"></div>{/if}
  {#if !m}
    <div class="empty">
      <Icon name="music" size={26} />
      <span>Not Playing</span>
      <small class="tertiary">Media from Spotify, browsers and other apps shows here.</small>
    </div>
  {:else}
    <div class="art" style="width:{art}px;height:{art}px">
      {#if live.art}<img src={live.art} alt="" />{:else}<Icon name="music" size={art * 0.4} />{/if}
    </div>
    <div class="info">
      <div class="src tertiary">{m.source}</div>
      <div class="title">{m.title || "Unknown"}</div>
      <div class="artist secondary">{m.artist}</div>
      {#if m.duration > 0}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="bar" data-interactive onclick={seek}>
          <div class="fill" style="width:{(pos / m.duration) * 100}%"></div>
        </div>
        <div class="times tabular tertiary"><span>{clock(pos)}</span><span>-{clock(m.duration - pos)}</span></div>
      {/if}
      <div class="ctrl" data-interactive>
        <button aria-label="Previous" disabled={!m.canPrevious} onclick={() => cmd("previous")}><Icon name="prev" size={18} /></button>
        <button aria-label={m.playing ? "Pause" : "Play"} class="main" onclick={() => cmd("toggle")}>
          <Icon name={m.playing ? "pause" : "play"} size={24} />
        </button>
        <button aria-label="Next" disabled={!m.canNext} onclick={() => cmd("next")}><Icon name="next" size={18} /></button>
      </div>
    </div>
  {/if}
</div>

<style>
  .media {
    position: relative;
    display: flex;
    align-items: center;
    gap: 14px;
    height: 100%;
    padding: 14px;
    overflow: hidden;
  }
  .wash {
    position: absolute;
    inset: -30%;
    background-size: cover;
    background-position: center;
    filter: blur(40px) saturate(1.6);
    opacity: 0.35;
    z-index: -1;
  }
  .art {
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 10px;
    overflow: hidden;
    background: var(--fill-2);
    box-shadow: 0 8px 22px -8px rgb(0 0 0 / 0.5);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .src {
    font-size: 10.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }
  .title,
  .artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-weight: 600;
    font-size: 14px;
  }
  .artist {
    font-size: 12.5px;
  }
  .bar {
    height: 5px;
    margin-top: 8px;
    border-radius: 3px;
    background: var(--fill-2);
    overflow: hidden;
    cursor: pointer;
  }
  .fill {
    height: 100%;
    background: var(--tint);
    border-radius: inherit;
    transition: width 0.5s linear;
  }
  .times {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    margin-top: 2px;
  }
  .ctrl {
    display: flex;
    justify-content: center;
    gap: 14px;
    margin-top: 4px;
  }
  .ctrl button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    transition: transform 0.15s, background 0.15s;
  }
  .ctrl button:hover {
    background: var(--fill);
  }
  .ctrl button:active {
    transform: scale(0.88);
  }
  .ctrl button:disabled {
    opacity: 0.35;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    width: 100%;
    text-align: center;
    font-weight: 600;
  }
  .empty small {
    font-weight: 400;
    font-size: 11px;
    max-width: 240px;
  }
</style>
