<script lang="ts">
  // Digital watch faces. "Activity rings" shows real progress through the
  // day, the hour and the battery instead of fitness data.
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import { tick, pad2 } from "../shared.svelte";
  let { variant, width, height }: KindProps = $props();
  const now = $derived(tick.now);
  const hh = $derived(now.getHours());
  const mm = $derived(pad2(now.getMinutes()));
  const day = $derived((hh * 60 + now.getMinutes()) / 1440);
  const hour = $derived(now.getMinutes() / 60);
  const batt = $derived(live.battery?.present ? live.battery.percent / 100 : (now.getSeconds() / 60));
  const size = $derived(Math.min(width, height) - 20);
  const ring = (r: number, f: number) => ({ c: 2 * Math.PI * r, o: 2 * Math.PI * r * (1 - f) });
</script>

<div class="wf {variant || 'rings'}">
  {#if variant === "lcd"}
    <div class="lcd" style="font-size:{Math.min(width / 4.2, height / 2.2)}px">
      <span class="ghost">88:88</span>
      <span class="real">{pad2(hh % 12 || 12)}:{mm}</span>
      <small>{now.toLocaleDateString(undefined, { weekday: "short" }).toUpperCase()} {now.getDate()} · {pad2(now.getSeconds())}</small>
    </div>
  {:else if variant === "modular"}
    <div class="mod">
      <div class="t">{hh}:{mm}</div>
      <div class="cells">
        <div><span>{now.toLocaleDateString(undefined, { weekday: "short" })}</span><b>{now.getDate()}</b></div>
        <div><span>Battery</span><b>{live.battery?.present ? `${Math.round(live.battery.percent)}%` : "AC"}</b></div>
        <div><span>CPU</span><b>{live.metrics ? `${Math.round(live.metrics.cpu)}%` : "–"}</b></div>
      </div>
    </div>
  {:else if variant === "bold"}
    <div class="bold" style="font-size:{Math.min(width / 2.4, height / 2.3)}px"><span>{pad2(hh)}</span><span class="m">{mm}</span></div>
  {:else}
    <svg width={size} height={size} viewBox="-50 -50 100 100">
      {#each [[44, day, "#ff375f"], [35, hour, "#a3f74a"], [26, batt, "#5ac8fa"]] as [r, f, c]}
        {@const g = ring(r as number, f as number)}
        <circle r={r as number} fill="none" stroke={c as string} stroke-opacity="0.2" stroke-width="7.5" />
        <circle r={r as number} fill="none" stroke={c as string} stroke-width="7.5" stroke-linecap="round" stroke-dasharray={g.c} stroke-dashoffset={g.o} transform="rotate(-90)" class="arc" />
      {/each}
      <text y="6" text-anchor="middle" class="tm">{hh}:{mm}</text>
    </svg>
  {/if}
</div>

<style>
  .wf {
    height: 100%;
    display: grid;
    place-items: center;
    background: #000;
    border-radius: inherit;
    color: #fff;
    overflow: hidden;
  }
  .arc {
    transition: stroke-dashoffset 1s;
  }
  .tm {
    fill: #fff;
    font: 600 15px var(--font);
  }
  .lcd {
    position: relative;
    background: #9fb08a;
    color: #1f2a17;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    font-family: "Cascadia Mono", Consolas, monospace;
    font-weight: 700;
    box-shadow: inset 0 0 20px rgb(0 0 0 / 0.25);
  }
  .lcd .ghost {
    position: absolute;
    opacity: 0.08;
    transform: translateY(-0.18em);
  }
  .lcd .real {
    transform: translateY(-0.18em);
  }
  .lcd small {
    font-size: 11px;
    letter-spacing: 0.1em;
  }
  .mod {
    width: 100%;
    height: 100%;
    padding: 12px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .mod .t {
    font-size: 34px;
    font-weight: 600;
    color: #5ac8fa;
  }
  .cells {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .cells div {
    display: flex;
    flex-direction: column;
    font-size: 10px;
    color: #a1a1a6;
  }
  .cells b {
    color: #fff;
    font-size: 14px;
  }
  .bold {
    display: flex;
    flex-direction: column;
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.04em;
  }
  .bold .m {
    color: #ff9f0a;
  }
</style>
