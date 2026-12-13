<script lang="ts">
  import type { KindProps } from "../props";
  import { ping } from "../shared.svelte";
  let { cfg, width, height }: KindProps = $props();
  const host = $derived((cfg.host ?? "1.1.1.1").trim() || "1.1.1.1");
  $effect(() => ping.use(host, cfg.every ?? 3));
  const vals = $derived(ping.results[host] ?? []);
  const ok = $derived(vals.filter((v): v is number => v != null));
  const last = $derived(vals.length ? vals[vals.length - 1] : undefined);
  const avg = $derived(ok.length ? Math.round(ok.reduce((a, b) => a + b, 0) / ok.length) : null);
  const jitter = $derived(ok.length > 1 ? Math.round(ok.slice(1).reduce((a, v, i) => a + Math.abs(v - ok[i]), 0) / (ok.length - 1)) : null);
  const loss = $derived(vals.length ? Math.round(((vals.length - ok.length) / vals.length) * 100) : 0);
  const color = $derived(last == null ? "#ff453a" : last < 50 ? "#30d158" : last < 100 ? "#ff9f0a" : "#ff453a");
  const top = $derived(Math.max(50, ...ok));
  const gw = $derived(width - 28);
  const bars = $derived(vals.slice(-Math.floor(gw / 5)));
</script>

<div class="lt" style="--c:{color}">
  <div class="head"><span class="wlabel">Ping</span><span class="tertiary host">{host}</span></div>
  <div class="v"><b>{last === undefined ? "–" : last === null ? "Lost" : last}</b>{#if last != null}<span>ms</span>{/if}</div>
  {#if height >= 140}
    <div class="g" style="width:{gw}px">
      {#each bars as b}<i style="height:{b == null ? 100 : Math.max(4, (b / top) * 100)}%;background:{b == null ? '#ff453a' : 'var(--c)'};opacity:{b == null ? 0.6 : 0.85}"></i>{/each}
    </div>
    <div class="stats tertiary"><span>avg {avg ?? "–"}</span><span>jitter {jitter ?? "–"}</span>{#if width >= 220}<span>loss {loss}%</span>{/if}</div>
  {/if}
</div>

<style>
  .lt {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 6px;
  }
  .host {
    font-size: 11px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .v {
    display: flex;
    align-items: baseline;
    gap: 3px;
  }
  .v b {
    font-size: 32px;
    font-weight: 600;
    color: var(--c);
    font-variant-numeric: tabular-nums;
  }
  .v span {
    color: var(--text-2);
  }
  .g {
    flex: 1;
    display: flex;
    align-items: flex-end;
    gap: 2px;
    min-height: 20px;
  }
  .g i {
    flex: 0 0 3px;
    border-radius: 1.5px;
  }
  .stats {
    display: flex;
    gap: 10px;
    font-size: 10.5px;
  }
</style>
