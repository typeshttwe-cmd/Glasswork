<script lang="ts">
  import type { Snippet } from "svelte";
  let { title = "", note = "", children }: { title?: string; note?: string; children: Snippet } = $props();
</script>

<section class="group">
  {#if title}<h3>{title}</h3>{/if}
  <div class="card">{@render children()}</div>
  {#if note}<p class="note">{note}</p>{/if}
</section>

<style>
  .group {
    margin-bottom: 22px;
  }
  h3 {
    margin: 0 0 7px 12px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-2);
  }
  .card {
    border-radius: 12px;
    background: var(--card);
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
    overflow: hidden;
  }
  .note {
    margin: 7px 12px 0;
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-3);
  }
</style>
