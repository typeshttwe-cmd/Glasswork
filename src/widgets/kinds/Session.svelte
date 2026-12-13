<script lang="ts">
  import type { KindProps } from "../props";
  import { call } from "../../lib/api";
  import { tick } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  type S = { active: boolean; game: string; started: number; today: number; last: number; lastGame: string };
  let { cfg, height }: KindProps = $props();
  let s = $state<S | null>(null);
  $effect(() => {
    const load = () => call<S>("gaming_session").then((x) => (s = x)).catch(() => {});
    load();
    const t = setInterval(load, 5000);
    return () => clearInterval(t);
  });
  const cur = $derived(s?.active && s.started ? (tick.now.getTime() - s.started) / 1000 : 0);
  const fmt = (secs: number) => {
    const h = Math.floor(secs / 3600);
    const m = Math.floor((secs % 3600) / 60);
    return h ? `${h}h ${m}m` : `${m}m`;
  };
  const limit = $derived((cfg.limit ?? 0) * 60);
  const frac = $derived(limit ? Math.min(1, (s?.today ?? 0) / limit) : 0);
</script>

<div class="ss" class:on={s?.active}>
  <div class="head"><span class="dot"></span><span class="wlabel">{s?.active ? "Playing" : "Gaming"}</span></div>
  {#if s?.active}
    <b class="big">{fmt(cur)}</b>
    <span class="secondary g">{s.game || "Fullscreen app"}</span>
  {:else}
    <b class="big">{fmt(s?.today ?? 0)}</b>
    <span class="secondary g">today{s?.lastGame ? ` · last: ${s.lastGame} (${fmt(s.last)})` : ""}</span>
  {/if}
  {#if limit && height >= 120}
    <div class="bar"><i style="width:{frac * 100}%" class:over={frac >= 1}></i></div>
    <span class="tertiary sm"><Icon name="target" size={10} /> {fmt(s?.today ?? 0)} of {fmt(limit)} today</span>
  {/if}
</div>

<style>
  .ss {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 3px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--text-3);
  }
  .on .dot {
    background: #30d158;
    box-shadow: 0 0 8px #30d158;
  }
  .big {
    font-size: 28px;
    font-weight: 600;
  }
  .g {
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bar {
    height: 5px;
    border-radius: 3px;
    background: var(--fill-2);
    overflow: hidden;
    margin-top: 4px;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  .bar i.over {
    background: #ff453a;
  }
  .sm {
    font-size: 10.5px;
    display: inline-flex;
    gap: 3px;
    align-items: center;
  }
</style>
