<script lang="ts">
  // Running state lives in the widget's config (a start time and the time
  // banked before it), so it keeps counting across restarts.
  import type { KindProps } from "../props";
  import { tick, pad2 } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, save, width, height }: KindProps = $props();
  const running = $derived(!!cfg.startedAt);
  $effect(() => {
    if (running) return tick.hurry();
  });
  const elapsed = $derived((cfg.banked ?? 0) + (running ? tick.now.getTime() - cfg.startedAt : 0));
  const laps = $derived<number[]>(cfg.laps ?? []);
  function fmt(ms: number, cs = true) {
    const h = Math.floor(ms / 3600000);
    const m = Math.floor((ms % 3600000) / 60000);
    const s = Math.floor((ms % 60000) / 1000);
    const c = Math.floor((ms % 1000) / 10);
    return (h ? `${h}:${pad2(m)}` : pad2(m)) + `:${pad2(s)}` + (cs ? `.${pad2(c)}` : "");
  }
  const start = () => save({ startedAt: Date.now() });
  const stop = () => save({ startedAt: null, banked: elapsed });
  const reset = () => save({ startedAt: null, banked: 0, laps: [] });
  const lap = () => save({ laps: [elapsed, ...laps].slice(0, 30) });
  const showLaps = $derived(height >= 260 && laps.length > 0);
  const analog = $derived(width < 200 && height >= 150);
</script>

<div class="sw">
  {#if analog}
    <svg viewBox="-50 -50 100 100" class="dial">
      <circle r="47" class="face" />
      {#each Array(60) as _, i}<line y1="-44" y2={i % 5 ? -41 : -38} transform="rotate({i * 6})" class:major={i % 5 === 0} />{/each}
      <line y1="8" y2="-40" class="hand" transform="rotate({((elapsed / 1000) % 60) * 6})" />
      <circle r="2.6" class="pin" />
    </svg>
  {/if}
  <div class="time" style="font-size:{Math.min(width / 6.4, 40)}px">{fmt(elapsed)}</div>
  <div class="btns">
    {#if running}
      <button class="b" data-interactive onclick={lap}>Lap</button>
      <button class="b stop" data-interactive onclick={stop}>Stop</button>
    {:else}
      <button class="b" data-interactive onclick={reset} disabled={!elapsed}>Reset</button>
      <button class="b go" data-interactive onclick={start}><Icon name="play" size={11} /> {elapsed ? "Resume" : "Start"}</button>
    {/if}
  </div>
  {#if showLaps}
    <div class="laps">
      {#each laps as l, i}
        <div class="lap"><span class="tertiary">Lap {laps.length - i}</span><span>{fmt(l - (laps[i + 1] ?? 0))}</span></div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .sw {
    height: 100%;
    padding: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .dial {
    width: 70px;
    height: 70px;
  }
  .face {
    fill: var(--fill);
  }
  .dial line {
    stroke: var(--text-3);
    stroke-width: 1;
  }
  .dial line.major {
    stroke: var(--text-2);
    stroke-width: 1.6;
  }
  .dial .hand {
    stroke: #ff9f0a;
    stroke-width: 1.6;
  }
  .pin {
    fill: #ff9f0a;
  }
  .time {
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }
  .btns {
    display: flex;
    gap: 8px;
  }
  .b {
    border: none;
    border-radius: 999px;
    padding: 5px 13px;
    font: 600 12px var(--font);
    background: var(--fill-2);
    color: var(--text);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .b:disabled {
    opacity: 0.4;
  }
  .b.go {
    background: rgb(48 209 88 / 0.25);
    color: #30d158;
  }
  .b.stop {
    background: rgb(255 69 58 / 0.25);
    color: #ff453a;
  }
  .laps {
    align-self: stretch;
    flex: 1;
    overflow-y: auto;
    scrollbar-width: none;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .lap {
    display: flex;
    justify-content: space-between;
    padding: 4px 2px;
    border-top: 1px solid var(--sep);
  }
</style>
