<script lang="ts">
  // Lyrics from LRCLIB, looked up only after the user turns it on.
  import type { KindProps } from "../props";
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { tick, album, mediaPosition } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, save, height }: KindProps = $props();
  const m = $derived(live.media);
  let data = $state<{ found: boolean; synced: [number, string][]; plain: string; instrumental: boolean } | null>(null);
  let loading = $state(false);
  let error = $state("");
  const key = $derived(m ? `${m.artist}|${m.title}` : "");
  $effect(() => {
    const k = key;
    data = null;
    error = "";
    if (!k || !cfg.online || !m) return;
    loading = true;
    call<any>("lyrics_get", { artist: m.artist, title: m.title, album: m.album, duration: m.duration })
      .then((d) => {
        if (k === key) data = d;
      })
      .catch((e) => (error = String(e)))
      .finally(() => (loading = false));
  });
  // Hurry the tick while synced lyrics play so lines change on time.
  $effect(() => {
    if (data?.synced.length && m?.playing) return tick.hurry();
  });
  const ms = $derived((void tick.now, mediaPosition(performance.now()) * 1000));
  const idx = $derived.by(() => {
    const s = data?.synced ?? [];
    let i = -1;
    for (let k = 0; k < s.length; k++) if (s[k][0] <= ms + 250) i = k;
    return i;
  });
  const lineH = 26;
  const offset = $derived(Math.max(0, idx) * lineH - (height - 60) / 2 + lineH / 2);
</script>

<div class="ly" style="--al:{album.color}">
  {#if !cfg.online}
    <div class="empty">
      <Icon name="quote" size={26} />
      <span>Show lyrics for the song that's playing?</span>
      <small class="tertiary">Glasswork looks them up on lrclib.net, sending only the artist and title.</small>
      <button class="btn primary" data-interactive onclick={() => save({ online: true })}>Turn On Lyrics</button>
    </div>
  {:else if !m}
    <div class="empty"><Icon name="music" size={26} /><span class="secondary">Nothing playing</span></div>
  {:else if loading}
    <div class="empty"><span class="tertiary">Finding lyrics…</span></div>
  {:else if error || !data?.found}
    <div class="empty">
      <b>{m.title}</b>
      <span class="tertiary">{data?.instrumental ? "Instrumental" : error ? "Lyrics are unavailable right now" : "No lyrics found for this song"}</span>
    </div>
  {:else if data.synced.length}
    <div class="head"><b>{m.title}</b><span>{m.artist}</span></div>
    <div class="win">
      <div class="lines" style="transform:translateY({-offset}px)">
        {#each data.synced as [, line], i}
          <div class="line" class:cur={i === idx} class:past={i < idx} style="height:{lineH}px">{line || "♪"}</div>
        {/each}
      </div>
    </div>
  {:else}
    <div class="head"><b>{m.title}</b><span>{m.artist}</span></div>
    <div class="plain">{data.plain}</div>
  {/if}
</div>

<style>
  .ly {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    background: radial-gradient(120% 100% at 100% 0%, color-mix(in srgb, var(--al) 30%, transparent), transparent 70%);
    overflow: hidden;
  }
  .head {
    display: flex;
    flex-direction: column;
    font-size: 11.5px;
    color: var(--text-2);
  }
  .head b {
    font-size: 13px;
    color: var(--text);
  }
  .win {
    flex: 1;
    overflow: hidden;
    -webkit-mask: linear-gradient(transparent, #000 22%, #000 78%, transparent);
    mask: linear-gradient(transparent, #000 22%, #000 78%, transparent);
  }
  .lines {
    transition: transform 0.5s cubic-bezier(0.3, 0.7, 0.3, 1);
  }
  .line {
    font-size: 15px;
    font-weight: 700;
    line-height: 26px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text-3);
    transition:
      color 0.3s,
      transform 0.3s;
    transform-origin: left center;
  }
  .line.past {
    color: color-mix(in srgb, var(--text) 30%, transparent);
  }
  .line.cur {
    color: var(--text);
    transform: scale(1.04);
  }
  .plain {
    flex: 1;
    overflow-y: auto;
    white-space: pre-line;
    font-size: 13px;
    line-height: 1.5;
    scrollbar-width: none;
  }
  .empty {
    margin: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-2);
    max-width: 280px;
  }
  .empty small {
    font-size: 11px;
  }
</style>
