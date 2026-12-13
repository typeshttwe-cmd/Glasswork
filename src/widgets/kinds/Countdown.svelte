<script lang="ts">
  import type { KindProps } from "../props";
  import { tick } from "../shared.svelte";
  let { cfg, width, height }: KindProps = $props();
  const now = $derived(tick.now);
  // Default target: next New Year.
  const target = $derived(cfg.at ? new Date(cfg.at) : new Date(now.getFullYear() + 1, 0, 1));
  const left = $derived(Math.max(0, target.getTime() - now.getTime()));
  const d = $derived(Math.floor(left / 86400000));
  const h = $derived(Math.floor((left % 86400000) / 3600000));
  const m = $derived(Math.floor((left % 3600000) / 60000));
  const s = $derived(Math.floor((left % 60000) / 1000));
  const color = $derived(cfg.color || "#ff375f");
  const done = $derived(left === 0);
  const wide = $derived(width >= 300);
</script>

<div class="cd" style="--c:{color}">
  <span class="wlabel title">{cfg.title || "New Year"}</span>
  {#if done}
    <div class="done">It's here 🎉</div>
  {:else if wide}
    <div class="units">
      {#each [[d, "days"], [h, "hours"], [m, "min"], [s, "sec"]] as [v, l]}
        <div class="u"><b>{v}</b><span>{l}</span></div>
      {/each}
    </div>
  {:else}
    <div class="big"><b>{d}</b><span>{d === 1 ? "day" : "days"}</span></div>
    {#if height >= 130}<div class="secondary small">{h}h {m}m left</div>{/if}
  {/if}
  {#if height >= 140}<div class="tertiary date">{target.toLocaleDateString(undefined, { weekday: "short", month: "short", day: "numeric", year: target.getFullYear() !== now.getFullYear() ? "numeric" : undefined })}</div>{/if}
</div>

<style>
  .cd {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    background: radial-gradient(120% 90% at 0% 0%, color-mix(in srgb, var(--c) 28%, transparent), transparent 70%);
  }
  .title {
    color: var(--c);
  }
  .big {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }
  .big b {
    font-size: 44px;
    font-weight: 700;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .big span {
    color: var(--text-2);
    font-weight: 500;
  }
  .units {
    display: flex;
    gap: 8px;
  }
  .u {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    background: var(--fill);
    border-radius: 10px;
    padding: 6px 0;
  }
  .u b {
    font-size: 26px;
    font-variant-numeric: tabular-nums;
  }
  .u span {
    font-size: 10.5px;
    color: var(--text-2);
    text-transform: uppercase;
  }
  .small,
  .date {
    font-size: 11.5px;
  }
  .done {
    font-size: 22px;
    font-weight: 600;
  }
</style>
