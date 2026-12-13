<script lang="ts">
  import type { KindProps } from "../props";
  import { tick, pad2 } from "../shared.svelte";
  let { cfg, width, height, animate }: KindProps = $props();
  const now = $derived(tick.now);
  const h24 = $derived(!!cfg.h24);
  const secs = $derived(!!cfg.seconds && width >= 260);
  const hh = $derived(pad2(h24 ? now.getHours() : now.getHours() % 12 || 12));
  const digits = $derived([...(hh + pad2(now.getMinutes()) + (secs ? pad2(now.getSeconds()) : ""))]);
  const cells = $derived(digits.length);
  const size = $derived(Math.min((width - 28 - (cells / 2 - 1) * 12) / cells / 0.78, height * (height < 150 ? 0.62 : 0.5)));
  const ampm = $derived(h24 ? "" : now.getHours() < 12 ? "AM" : "PM");
</script>

<div class="flip" style="--d:{size}px">
  <div class="row">
    {#each digits as d, i (i)}
      {#if i > 0 && i % 2 === 0}<span class="colon"><i></i><i></i></span>{/if}
      {#key d}
        <span class="card" class:anim={animate}>
          <span class="top">{d}</span>
          <span class="bottom">{d}</span>
        </span>
      {/key}
    {/each}
  </div>
  {#if height >= 140}
    <div class="sub secondary">{now.toLocaleDateString(undefined, { weekday: "long", month: "short", day: "numeric" })}{ampm ? ` · ${ampm}` : ""}</div>
  {/if}
</div>

<style>
  .flip {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .card {
    position: relative;
    width: calc(var(--d) * 0.74);
    height: var(--d);
    border-radius: calc(var(--d) * 0.12);
    background: linear-gradient(180deg, rgb(40 40 46) 0 49.5%, rgb(30 30 34) 50.5% 100%);
    color: #f5f5f7;
    font: 700 calc(var(--d) * 0.78) / var(--d) var(--font-display, var(--font));
    font-variant-numeric: tabular-nums;
    text-align: center;
    box-shadow:
      0 6px 16px -6px rgb(0 0 0 / 0.6),
      inset 0 1px 0 rgb(255 255 255 / 0.08);
    overflow: hidden;
  }
  .card::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 50%;
    height: 1px;
    background: rgb(0 0 0 / 0.55);
  }
  .top,
  .bottom {
    position: absolute;
    inset: 0;
  }
  .top {
    clip-path: inset(0 0 50% 0);
  }
  .bottom {
    clip-path: inset(50% 0 0 0);
  }
  .card.anim .top {
    animation: fold 0.5s cubic-bezier(0.3, 0.7, 0.4, 1);
    transform-origin: 50% 50%;
  }
  @keyframes fold {
    from {
      transform: perspective(300px) rotateX(70deg);
      filter: brightness(1.6);
    }
  }
  .colon {
    display: flex;
    flex-direction: column;
    gap: calc(var(--d) * 0.18);
    margin: 0 3px;
  }
  .colon i {
    width: calc(var(--d) * 0.08);
    height: calc(var(--d) * 0.08);
    border-radius: 50%;
    background: var(--text-2);
  }
  .sub {
    font-size: 12px;
  }
</style>
