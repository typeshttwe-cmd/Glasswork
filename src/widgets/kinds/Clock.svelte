<script lang="ts">
  import { onMount } from "svelte";

  let { cfg, width, height }: { cfg: any; width: number; height: number } = $props();
  let now = $state(new Date());

  onMount(() => {
    // Tick on the second boundary so the hand never drifts against the system clock.
    let t: ReturnType<typeof setTimeout>;
    const loop = () => {
      now = new Date();
      t = setTimeout(loop, 1000 - (Date.now() % 1000) + 5);
    };
    loop();
    return () => clearTimeout(t);
  });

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
  <div class="wrap">
    <svg width={size} height={size} viewBox="0 0 200 200">
      <circle cx="100" cy="100" r="96" class="face" />
      {#each Array(60) as _, i}
        {@const major = i % 5 === 0}
        <line
          x1="100"
          y1={major ? 12 : 10}
          x2="100"
          y2={major ? 24 : 16}
          transform="rotate({i * 6} 100 100)"
          class={major ? "tick major" : "tick"}
        />
      {/each}
      {#each [12, 3, 6, 9] as n, i}
        {@const a = (i * Math.PI) / 2}
        <text x={100 + Math.sin(a) * 63} y={100 - Math.cos(a) * 63 + 9} class="num">{n}</text>
      {/each}
      <line x1="100" y1="110" x2="100" y2="54" class="hand hour" transform="rotate({hr * 30} 100 100)" />
      <line x1="100" y1="112" x2="100" y2="30" class="hand minute" transform="rotate({min * 6} 100 100)" />
      <g class="second" style="transform: rotate({sec * 6}deg)">
        <line x1="100" y1="122" x2="100" y2="22" />
        <circle cx="100" cy="100" r="4.2" />
      </g>
      <circle cx="100" cy="100" r="1.6" fill="var(--glass-bg, #fff)" />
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
