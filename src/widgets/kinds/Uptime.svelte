<script lang="ts">
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { tick } from "../shared.svelte";
  let { width, height }: KindProps = $props();
  // Metrics arrive every few seconds; count up between them.
  let base = $state({ secs: 0, at: 0 });
  $effect(() => {
    const u = live.metrics?.uptimeSecs;
    if (u != null) base = { secs: u, at: Date.now() };
  });
  const secs = $derived((void tick.now, base.secs + (base.at ? (Date.now() - base.at) / 1000 : 0)));
  const d = $derived(Math.floor(secs / 86400));
  const h = $derived(Math.floor((secs % 86400) / 3600));
  const m = $derived(Math.floor((secs % 3600) / 60));
  const s = $derived(Math.floor(secs % 60));
  const booted = $derived(new Date(Date.now() - secs * 1000));
</script>

<div class="up">
  <span class="wlabel">Uptime</span>
  <div class="v">
    {#if d}<span><b>{d}</b>d</span>{/if}
    <span><b>{h}</b>h</span>
    <span><b>{m}</b>m</span>
    {#if width >= 260 || !d}<span><b>{String(s).padStart(2, "0")}</b>s</span>{/if}
  </div>
  {#if height >= 120 && base.at}<span class="tertiary small">Since {booted.toLocaleString(undefined, { weekday: "short", hour: "numeric", minute: "2-digit" })}</span>{/if}
</div>

<style>
  .up {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .v {
    display: flex;
    gap: 6px;
    align-items: baseline;
    color: var(--text-2);
    font-size: 14px;
    flex-wrap: wrap;
  }
  .v b {
    font-size: 30px;
    font-weight: 600;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .small {
    font-size: 11px;
  }
</style>
