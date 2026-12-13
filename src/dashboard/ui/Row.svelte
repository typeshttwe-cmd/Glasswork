<script lang="ts">
  import type { Snippet } from "svelte";
  let { label, desc = "", disabled = false, children, stack = false }: { label: string; desc?: string; disabled?: boolean; children?: Snippet; stack?: boolean } = $props();
</script>

<div class="row" class:disabled class:stack>
  <div class="text">
    <div class="label">{label}</div>
    {#if desc}<div class="desc">{desc}</div>{/if}
  </div>
  {#if children}<div class="ctl">{@render children()}</div>{/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 44px;
    padding: 8px 14px;
  }
  .row + :global(.row) {
    border-top: 1px solid var(--sep);
  }
  .row.stack {
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .label {
    font-size: 13px;
  }
  .desc {
    margin-top: 2px;
    font-size: 11.5px;
    line-height: 1.4;
    color: var(--text-2);
  }
  .ctl {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }
  .stack .ctl {
    flex: auto;
  }
  .disabled {
    opacity: 0.45;
    pointer-events: none;
  }
</style>
