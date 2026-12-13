<script lang="ts">
  import type { KindProps } from "../props";
  import { studio } from "../shared.svelte";
  import StudioView from "../StudioView.svelte";
  let { cfg, width, height }: KindProps = $props();
  const entry = $derived(studio.get(cfg.id ?? ""));
</script>

{#if entry}
  <StudioView def={entry.widget} {width} {height} />
{:else}
  <div class="gone">
    <b>Custom widget not found</b>
    <span>It may have been deleted in the Widget Studio.</span>
  </div>
{/if}

<style>
  .gone {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    text-align: center;
    font-size: 12px;
    color: var(--text-2);
    padding: 10px;
  }
</style>
