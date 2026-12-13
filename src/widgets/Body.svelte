<script lang="ts">
  import type { WidgetInstance } from "../lib/api";
  import Clock from "./kinds/Clock.svelte";
  import Calendar from "./kinds/Calendar.svelte";
  import Weather from "./kinds/Weather.svelte";
  import System from "./kinds/System.svelte";
  import Gauge from "./kinds/Gauge.svelte";
  import Network from "./kinds/Network.svelte";
  import Media from "./kinds/Media.svelte";
  import Battery from "./kinds/Battery.svelte";
  import Notes from "./kinds/Notes.svelte";
  import Todo from "./kinds/Todo.svelte";
  import Custom from "./kinds/Custom.svelte";
  import Disk from "./kinds/Disk.svelte";
  import SysInfo from "./kinds/SysInfo.svelte";

  let { w, width, height, setConfig }: { w: WidgetInstance; width: number; height: number; setConfig: (id: string, patch: Record<string, any>) => void } = $props();
  const cfg = $derived(w.config ?? {});
  const save = (patch: Record<string, any>) => setConfig(w.id, patch);
</script>

<div class="body">
  {#if w.kind === "clock"}
    <Clock {cfg} {width} {height} />
  {:else if w.kind === "calendar"}
    <Calendar {width} {height} />
  {:else if w.kind === "weather"}
    <Weather {width} {height} />
  {:else if w.kind === "system"}
    <System {cfg} {width} {height} />
  {:else if w.kind === "cpu" || w.kind === "gpu" || w.kind === "memory"}
    <Gauge kind={w.kind} {cfg} {width} {height} />
  {:else if w.kind === "network"}
    <Network {cfg} {width} {height} />
  {:else if w.kind === "media"}
    <Media {width} {height} />
  {:else if w.kind === "battery"}
    <Battery {width} {height} />
  {:else if w.kind === "notes"}
    <Notes {cfg} {save} />
  {:else if w.kind === "todo"}
    <Todo {cfg} {save} />
  {:else if w.kind === "disk"}
    <Disk {width} {height} />
  {:else if w.kind === "sysinfo"}
    <SysInfo {width} {height} />
  {:else}
    <Custom {cfg} />
  {/if}
</div>

<style>
  .body {
    position: relative;
    z-index: 3;
    width: 100%;
    height: 100%;
    font-size: calc(13px * var(--font-scale));
  }
  .body :global(.wlabel) {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: var(--text-2);
  }
</style>
