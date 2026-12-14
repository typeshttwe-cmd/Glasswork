<script lang="ts">
  // Picks the menu bar for the current desktop style. Only one bar is
  // mounted at a time, so only one reports its clickable areas.
  import { live } from "../lib/live.svelte";
  import MenuBar from "./MenuBar.svelte";
  import StyledBar from "./StyledBar.svelte";

  const style = $derived(live.effective?.appearance.style ?? "");
</script>

{#if style === "caelestia" || style === "serpantinum"}
  {#key style}<StyledBar variant={style} />{/key}
{:else}
  <MenuBar />
{/if}
