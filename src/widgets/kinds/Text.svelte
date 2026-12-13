<script lang="ts">
  import type { KindProps } from "../props";
  import { tick, tokens } from "../shared.svelte";
  let { cfg }: KindProps = $props();
  const text = $derived(tokens(cfg.text ?? "Good {daypart}", tick.now));
</script>

<div class="tx" style="text-align:{cfg.align ?? 'center'};font-size:{cfg.size ?? 32}px;font-weight:{cfg.weight ?? 600};justify-content:{cfg.align === 'left' ? 'flex-start' : cfg.align === 'right' ? 'flex-end' : 'center'}">
  <span>{text}</span>
</div>

<style>
  .tx {
    height: 100%;
    padding: 10px 16px;
    display: flex;
    align-items: center;
    white-space: pre-wrap;
    line-height: 1.15;
    overflow: hidden;
    letter-spacing: -0.01em;
  }
  span {
    width: 100%;
  }
</style>
