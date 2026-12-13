<script lang="ts">
  import { tick } from "../shared.svelte";

  let { cfg, width, height, variant = "" }: { cfg: any; width: number; height: number; variant?: string } = $props();
  // One shared tick on the second boundary for every clock.
  const now = $derived(tick.now);
  const showSec = $derived(cfg.seconds ?? true);
  const nums = $derived(variant === "numerals" ? [12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] : variant === "minimal" || variant === "orbit" ? [] : [12, 3, 6, 9]);

  const size = $derived(Math.min(width, height) - 20);
  const sec = $derived(now.getSeconds());
  const min = $derived(now.getMinutes() + sec / 60);
  const hr = $derived((now.getHours() % 12) + min / 60);
  const time = $derived(
    now.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit", hour12: !cfg.h24 }).replace(/\s?[AP]M$/i, ""),
  );
  const ampm = $derived(cfg.h24 ? "" : now.getHours() < 12 ? "AM" : "PM");
  const date = $derived(now.toLocaleDateString(undefined, { weekday: "long", month: "long", day: "numeric" }));
</script>

{#if cfg.digital}
  <div class="digital" style="--fs:{Math.min(width / 4.2, height / 2.2)}px">
    <div class="time tabular">{time}<span class="ap">{ampm}</span></div>
    <div class="date">{date}</div>
  </div>
{:else}
  <div class="wrap v-{variant || 'classic'}">
    <svg width={size} height={size} viewBox="0 0 200 200">
      <circle cx="100" cy="100" r="96" class="face" />
      {#if variant === "orbit"}
        <circle cx="100" cy="100" r="80" class="orbit-track" />
        <circle cx={100 + Math.sin((min / 60) * Math.PI * 2) * 80} cy={100 - Math.cos((min / 60) * Math.PI * 2) * 80} r="9" class="orbit-min" />
        <circle cx={100 + Math.sin((hr / 12) * Math.PI * 2) * 50} cy={100 - Math.cos((hr / 12) * Math.PI * 2) * 50} r="13" class="orbit-hr" />
        <text x="100" y="108" class="num orbit-t">{time}</text>
      {/if}
      {#each variant === "orbit" ? [] : Array(variant === "minimal" ? 12 : 60) as _, i}
        {@const major = variant === "minimal" || i % 5 === 0}
        <line
          x1="100"
          y1={major ? 12 : 10}
          x2="100"
          y2={major ? 24 : 16}
          transform="rotate({i * (variant === "minimal" ? 30 : 6)} 100 100)"
          class={major ? "tick major" : "tick"}
        />
      {/each}
      {#each nums as n}
        {@const a = ((n % 12) / 12) * Math.PI * 2}
        <text x={100 + Math.sin(a) * 63} y={100 - Math.cos(a) * 63 + 9} class="num">{n}</text>
      {/each}
      {#if variant !== "orbit"}
      <line x1="100" y1="110" x2="100" y2="54" class="hand hour" transform="rotate({hr * 30} 100 100)" />
      <line x1="100" y1="112" x2="100" y2="30" class="hand minute" transform="rotate({min * 6} 100 100)" />
      {#if showSec}
        <g class="second" style="transform: rotate({sec * 6}deg)">
          <line x1="100" y1="122" x2="100" y2="22" />
          <circle cx="100" cy="100" r="4.2" />
        </g>
      {/if}
      <circle cx="100" cy="100" r="1.6" fill="var(--glass-bg, #fff)" />
      {/if}
    </svg>
  </div>
{/if}

<style>
  .wrap {
    display: grid;
    place-items: center;
    height: 100%;
  }
  .face {
    fill: rgb(255 255 255 / 0.92);
  }
  :global(:root[data-theme="dark"]) .face {
    fill: rgb(20 20 24 / 0.82);
  }
  .tick {
    stroke: var(--text-3);
    stroke-width: 1.2;
  }
  .tick.major {
    stroke: var(--text);
    stroke-width: 3;
    stroke-linecap: round;
  }
  .num {
    font-size: 24px;
    font-weight: 600;
    fill: var(--text);
    text-anchor: middle;
  }
  .hand {
    stroke: var(--text);
    stroke-linecap: round;
  }
  .hour {
    stroke-width: 7;
  }
  .minute {
    stroke-width: 5;
  }
  .second {
    transform-origin: 100px 100px;
    /* Ticks once a second with no tween: one repaint per second. */
  }
  .second line {
    stroke: var(--accent);
    stroke-width: 1.8;
  }
  .second circle {
    fill: var(--accent);
  }
  .v-numerals .num {
    font-size: 17px;
  }
  .orbit-track {
    fill: none;
    stroke: var(--fill-3);
    stroke-width: 2;
    stroke-dasharray: 2 6;
  }
  .orbit-min {
    fill: var(--accent);
  }
  .orbit-hr {
    fill: var(--text);
  }
  .orbit-t {
    font-size: 26px;
  }
  .v-neon .face {
    fill: #07070c;
    stroke: var(--accent);
    stroke-width: 2;
    filter: drop-shadow(0 0 6px var(--accent));
  }
  .v-neon .tick,
  .v-neon .tick.major,
  .v-neon .hand {
    stroke: var(--accent);
    filter: drop-shadow(0 0 3px var(--accent));
  }
  .v-neon .num {
    fill: var(--accent);
  }
  .v-neon .second line {
    stroke: #fff;
  }
  .digital {
    display: flex;
    flex-direction: column;
    justify-content: center;
    height: 100%;
    padding: 0 18px;
  }
  .time {
    font-size: var(--fs);
    font-weight: 300;
    line-height: 1;
    letter-spacing: -0.03em;
  }
  .ap {
    font-size: 0.28em;
    font-weight: 600;
    margin-left: 6px;
    color: var(--text-2);
    letter-spacing: 0;
  }
  .date {
    margin-top: 8px;
    color: var(--text-2);
    font-weight: 500;
  }
</style>
