<script lang="ts">
  // About this PC: names that never change, plus live uptime.
  import { onMount } from "svelte";
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { bytes, uptime } from "../../lib/format";

  let { width }: { width: number; height: number } = $props();
  let info = $state<any>(null);
  onMount(() => {
    call<any>("system_info").then((i) => (info = i));
  });
  const m = $derived(live.metrics);
</script>

<div class="sys">
  <div class="head">
    <div class="logo"></div>
    <div class="col">
      <span class="os">{info?.os ?? "Windows"}</span>
      <span class="secondary small">{info ? `Version ${info.version || "—"} · Build ${info.build}` : ""}</span>
    </div>
  </div>
  {#if info}
    <dl class:wide={width >= 300}>
      <dt>Name</dt><dd>{info.computer}</dd>
      <dt>Processor</dt><dd title={info.cpu}>{info.cpu} <span class="tertiary">· {info.cores} threads</span></dd>
      {#if info.gpu}<dt>Graphics</dt><dd title={info.gpu}>{info.gpu}</dd>{/if}
      {#if m}<dt>Memory</dt><dd>{bytes(m.memTotal, 0)}</dd>
      <dt>Up</dt><dd>{uptime(m.uptimeSecs)}</dd>{/if}
    </dl>
  {/if}
</div>

<style>
  .sys {
    display: flex;
    flex-direction: column;
    gap: 10px;
    height: 100%;
    padding: 14px 16px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .logo {
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 7px;
    background:
      linear-gradient(#0000 calc(50% - 1px), rgb(255 255 255 / 0.85) 0 calc(50% + 1px), #0000 0),
      linear-gradient(90deg, #0000 calc(50% - 1px), rgb(255 255 255 / 0.85) 0 calc(50% + 1px), #0000 0),
      linear-gradient(135deg, #3aa0ff, #0058d6);
  }
  .col {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .os {
    font-weight: 650;
    font-size: 14px;
  }
  .small {
    font-size: 11.5px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    margin: 0;
    font-size: 12px;
  }
  dt {
    color: var(--text-2);
  }
  dd {
    margin: 0;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
