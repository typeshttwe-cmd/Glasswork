<script lang="ts">
  // The environment shell's bar overlay: Caelestia or Serpantinum.
  import { onMount } from "svelte";
  import { shell } from "./store.svelte";
  import CaelestiaBar from "./caelestia/CaelestiaBar.svelte";
  import SerpBar from "./serpantinum/SerpBar.svelte";

  onMount(() => {
    shell.init();
  });
</script>

{#if shell.env === "serpantinum"}
  {#key shell.env}<SerpBar />{/key}
{:else if shell.env === "caelestia"}
  {#key shell.env}<CaelestiaBar />{/key}
{/if}

<style>
  :global(html:not([data-preview])),
  :global(html:not([data-preview]) body) {
    background: transparent !important;
    margin: 0;
    overflow: hidden;
  }
</style>
