<script lang="ts">
  // Shared states for weather widgets: loading, error, no city yet.
  import type { Snippet } from "svelte";
  import { call } from "../../lib/api";
  import { weather } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { air = false, small = false, children }: { air?: boolean; small?: boolean; children: Snippet } = $props();
  $effect(() => weather.use(air));
  $effect(() => weather.watch());
  const wx = $derived(weather.data);
</script>

{#if weather.error && !wx}
  <div class="empty"><Icon name="cloud" size={24} /><span>Weather unavailable</span>{#if !small}<small class="tertiary">{weather.error}</small>{/if}</div>
{:else if !wx}
  <div class="empty"><span class="tertiary">Loading…</span></div>
{:else if !wx.configured}
  <div class="empty">
    <Icon name="pin" size={24} />
    <span>Choose a city</span>
    <button class="btn" data-interactive onclick={() => call("open_panel", { name: "dashboard", section: "widgets" })}>Set Location</button>
  </div>
{:else}
  {@render children()}
{/if}

<style>
  .empty {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    text-align: center;
    font-size: 12px;
    color: var(--text-2);
    padding: 10px;
  }
  .empty small {
    font-size: 10.5px;
  }
</style>
