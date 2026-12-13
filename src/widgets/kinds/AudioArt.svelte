<script lang="ts">
  // The album cover breathing with the music: scale and glow follow the
  // bass, read straight from the shared audio feed each frame.
  import { onMount } from "svelte";
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { audio } from "../../lib/audio.svelte";
  import { album } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { width, height }: KindProps = $props();
  let el: HTMLDivElement;
  onMount(() => {
    const stop = audio.use(live.settings?.visualizer.source ?? "system");
    let raf = 0;
    let lo = 0;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      if (document.hidden || document.documentElement.dataset.hidden) return;
      lo += (audio.frame.lo / 255 - lo) * 0.25;
      el.style.setProperty("--p", lo.toFixed(3));
    };
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      stop();
    };
  });
  const size = $derived(Math.min(width, height) * 0.62);
</script>

<div class="aa" bind:this={el} style="--al:{album.color};--s:{size}px">
  <div class="halo"></div>
  {#if live.art}<img src={live.art} alt="" />{:else}<div class="ph"><Icon name="music" size={size / 3} /></div>{/if}
</div>

<style>
  .aa {
    --p: 0;
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
    border-radius: inherit;
  }
  .halo {
    position: absolute;
    width: var(--s);
    height: var(--s);
    border-radius: 50%;
    background: var(--al);
    filter: blur(calc(20px + var(--p) * 30px));
    opacity: calc(0.35 + var(--p) * 0.6);
    transform: scale(calc(1 + var(--p) * 0.45));
  }
  img,
  .ph {
    position: relative;
    width: var(--s);
    height: var(--s);
    border-radius: 18%;
    object-fit: cover;
    transform: scale(calc(1 + var(--p) * 0.08));
    box-shadow: 0 10px 30px -10px rgb(0 0 0 / 0.6);
  }
  .ph {
    display: grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--text-3);
  }
</style>
