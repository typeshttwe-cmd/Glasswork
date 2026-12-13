<script lang="ts">
  // A live, scaled-down widget for the gallery. Rendered only while on
  // screen; edits inside a preview are ignored.
  import { onMount } from "svelte";
  import type { WidgetInstance } from "../lib/api";
  import Body from "./Body.svelte";

  let { kind, config = {}, w, h, maxW, maxH, style }: { kind: string; config?: any; w: number; h: number; maxW: number; maxH: number; style?: any } = $props();
  const scale = $derived(Math.min(1, maxW / w, maxH / h));
  const inst = $derived<WidgetInstance>({ id: `preview-${kind}`, kind, x: 0, y: 0, w, h, config, style });
  let el: HTMLDivElement;
  let shown = $state(false);
  onMount(() => {
    const io = new IntersectionObserver((e) => (shown = e[0]?.isIntersecting ?? false), { rootMargin: "120px" });
    io.observe(el);
    return () => io.disconnect();
  });
</script>

<div class="pv" bind:this={el} style="width:{w * scale}px;height:{h * scale}px">
  {#if shown}
    <div class="card glass" style="width:{w}px;height:{h}px;transform:scale({scale})" inert>
      <Body w={inst} width={w} height={h} setConfig={() => {}} />
    </div>
  {/if}
</div>

<style>
  .pv {
    position: relative;
    flex: none;
  }
  .card {
    position: absolute;
    left: 0;
    top: 0;
    transform-origin: 0 0;
    overflow: hidden;
    --glass-a: 0.55;
    pointer-events: none;
  }
</style>
