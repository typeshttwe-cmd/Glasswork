<script lang="ts">
  import type { KindProps } from "../props";
  import { weather } from "../shared.svelte";
  import WeatherGate from "./WeatherGate.svelte";
  let { cfg, width, height }: KindProps = $props();
  const a = $derived(weather.air);
  const us = $derived(!!cfg.us);
  const v = $derived(a ? (us ? a.us : a.eu) : null);
  // European AQI bands 0-20-40-60-80-100+; US 0-50-100-150-200-300+.
  const bands = $derived(us ? [50, 100, 150, 200, 300] : [20, 40, 60, 80, 100]);
  const LABELS = ["Good", "Fair", "Moderate", "Poor", "Very poor", "Extremely poor"];
  const COLORS = ["#30d158", "#a3d930", "#ffd60a", "#ff9f0a", "#ff453a", "#bf5af2"];
  const level = $derived(v == null ? -1 : bands.findIndex((b) => v <= b) === -1 ? 5 : bands.findIndex((b) => v <= b));
  const max = $derived(us ? 300 : 100);
  const pollen = $derived(a && (a.grass != null || a.birch != null) ? Math.max(a.grass ?? 0, a.birch ?? 0) : null);
</script>

<div class="aq">
  <WeatherGate air small>
    <span class="wlabel">Air Quality</span>
    {#if !a}
      <span class="tertiary">Loading…</span>
    {:else}
      <div class="v"><b style="color:{COLORS[level] ?? 'var(--text)'}">{v != null ? Math.round(v) : "–"}</b><span>{LABELS[level] ?? ""}</span></div>
      <div class="scale"><i style="left:{Math.min(100, ((v ?? 0) / max) * 100)}%"></i></div>
      {#if height >= 150 || width >= 300}
        <div class="parts">
          <span>PM2.5 <b>{a.pm25 != null ? Math.round(a.pm25) : "–"}</b></span>
          <span>PM10 <b>{a.pm10 != null ? Math.round(a.pm10) : "–"}</b></span>
          {#if width >= 300}<span>O₃ <b>{a.ozone != null ? Math.round(a.ozone) : "–"}</b></span>{/if}
          {#if pollen != null && width >= 300}<span>Pollen <b>{pollen < 10 ? "Low" : pollen < 50 ? "Moderate" : "High"}</b></span>{/if}
        </div>
      {/if}
    {/if}
  </WeatherGate>
</div>

<style>
  .aq {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 6px;
  }
  .v {
    display: flex;
    flex-direction: column;
  }
  .v b {
    font-size: 34px;
    font-weight: 600;
    line-height: 1.1;
  }
  .v span {
    font-size: 13px;
    font-weight: 600;
  }
  .scale {
    position: relative;
    height: 6px;
    border-radius: 3px;
    background: linear-gradient(90deg, #30d158, #ffd60a, #ff9f0a, #ff453a, #bf5af2);
  }
  .scale i {
    position: absolute;
    top: -2px;
    width: 10px;
    height: 10px;
    margin-left: -5px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 0 2px rgb(0 0 0 / 0.3);
  }
  .parts {
    display: flex;
    gap: 12px;
    font-size: 11px;
    color: var(--text-2);
    flex-wrap: wrap;
  }
  .parts b {
    color: var(--text);
  }
</style>
