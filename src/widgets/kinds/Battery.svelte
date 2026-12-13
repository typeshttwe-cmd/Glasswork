<script lang="ts">
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import Ring from "./Ring.svelte";

  let { width, height }: { width: number; height: number } = $props();
  const b = $derived(live.battery);
  const color = $derived(!b ? "var(--text-3)" : b.charging || b.pluggedIn ? "#30d158" : b.percent <= 20 ? "#ff453a" : b.saver ? "#ffd60a" : "#30d158");
  const left = $derived.by(() => {
    if (!b?.secondsLeft || b.pluggedIn) return "";
    const h = Math.floor(b.secondsLeft / 3600), m = Math.floor((b.secondsLeft % 3600) / 60);
    return h ? `${h} h ${m} min left` : `${m} min left`;
  });
  const size = $derived(Math.max(60, Math.min(width - 40, height - 70, 120)));
</script>

<div class="bat">
  <span class="wlabel">Battery</span>
  {#if !b?.present}
    <div class="none">
      <Icon name="bolt" size={28} />
      <span>On AC power</span>
      <small class="tertiary">This PC has no battery.</small>
    </div>
  {:else}
    <div class="mid">
      <Ring value={b.percent} {size} stroke={Math.max(6, size / 11)} {color} />
    </div>
    <div class="state secondary">
      {#if b.charging}<Icon name="bolt" size={12} /> Charging{:else if b.pluggedIn}<Icon name="bolt" size={12} /> Plugged in{:else}{left || "On battery"}{/if}
      {#if b.saver}<span class="saver">Saver</span>{/if}
    </div>
  {/if}
</div>

<style>
  .bat {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 14px;
    gap: 6px;
  }
  .mid {
    flex: 1;
    display: grid;
    place-items: center;
  }
  .state {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    font-size: 12px;
  }
  .saver {
    margin-left: 6px;
    padding: 1px 6px;
    border-radius: 6px;
    background: #ffd60a;
    color: #000;
    font-size: 10px;
    font-weight: 700;
  }
  .none {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    font-weight: 600;
  }
  .none small {
    font-weight: 400;
    font-size: 11px;
  }
</style>
