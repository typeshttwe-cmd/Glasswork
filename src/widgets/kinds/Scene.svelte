<script lang="ts">
  // A music scene: blurred album backdrop, a visualizer, the cover and the
  // track with controls.
  import type { KindProps } from "../props";
  import VisualizerCanvas from "../../lib/VisualizerCanvas.svelte";
  import { live } from "../../lib/live.svelte";
  import { mediaCmd } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, width, height }: KindProps = $props();
  const m = $derived(live.media);
  const art = $derived(Math.min(height * 0.42, 120));
</script>

<div class="sc">
  {#if live.art}<div class="bg" style="background-image:url({live.art})"></div>{/if}
  <div class="viz"><VisualizerCanvas scene={cfg.scene ?? "aurora"} palette="album" showArt={false} /></div>
  <div class="fg">
    {#if live.art && width >= 260}<img class="cover" src={live.art} alt="" style="width:{art}px;height:{art}px" />{/if}
    <div class="meta">
      <b>{m?.title || "Nothing playing"}</b>
      <span>{m?.artist ?? "Play something to start the scene"}</span>
      {#if m}
        <div class="ctl">
          <button data-interactive aria-label="Previous" onclick={() => mediaCmd("previous")}><Icon name="prev" size={15} /></button>
          <button data-interactive aria-label="Play or pause" onclick={() => mediaCmd("toggle")}><Icon name={m.playing ? "pause" : "play"} size={19} /></button>
          <button data-interactive aria-label="Next" onclick={() => mediaCmd("next")}><Icon name="next" size={15} /></button>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .sc {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
    color: #fff;
  }
  .bg {
    position: absolute;
    inset: -25%;
    background-size: cover;
    background-position: center;
    filter: blur(36px) saturate(1.5) brightness(0.5);
  }
  .viz {
    position: absolute;
    inset: 0;
  }
  .fg {
    position: absolute;
    left: 16px;
    bottom: 16px;
    right: 16px;
    display: flex;
    align-items: flex-end;
    gap: 14px;
  }
  .cover {
    border-radius: 10px;
    object-fit: cover;
    box-shadow: 0 12px 30px -8px rgb(0 0 0 / 0.6);
  }
  .meta {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-shadow: 0 1px 8px rgb(0 0 0 / 0.5);
  }
  .meta b {
    font-size: 16px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta span {
    font-size: 12.5px;
    opacity: 0.8;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ctl {
    display: flex;
    gap: 12px;
    margin-top: 6px;
  }
  .ctl button {
    border: none;
    background: rgb(255 255 255 / 0.16);
    color: #fff;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    cursor: pointer;
  }
</style>
