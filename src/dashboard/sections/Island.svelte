<script lang="ts">
  import { onMount } from "svelte";
  import { call, type Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Seg from "../ui/Seg.svelte";
  import Preview from "../ui/Preview.svelte";
  import MonitorSelect from "../ui/MonitorSelect.svelte";

  let { d = $bindable(), rt }: { d: Settings; rt: any } = $props();
  let modules = $state<{ id: string; title: string; ext: string }[]>([]);

  onMount(async () => {
    const list = await call<any[]>("extensions_list");
    modules = list.flatMap((e) =>
      e.enabled && e.manifest ? (e.manifest.islandModules ?? []).map((m: any) => ({ id: m.id, title: m.title, ext: e.manifest.name })) : [],
    );
  });

  const ACT = [
    ["showMedia", "Now playing", "Album art, equalizer and controls for any app using Windows media controls."],
    ["showVolume", "Volume", "A volume HUD when the level changes."],
    ["showBrightness", "Brightness", "A brightness HUD when the level changes."],
    ["showBattery", "Battery & power", "Plugged in, unplugged and low battery alerts."],
    ["showDownloads", "Downloads", "Progress of browser downloads into your Downloads folder."],
    ["showTimer", "Timer", "Countdown in the island; set one from Spotlight (\"timer 5m\")."],
    ["showNotifications", "Glasswork alerts", "Toggles and events from Glasswork itself."],
    ["showSystem", "System activity", "CPU, memory and GPU gauges in the expanded island."],
  ] as const;

  function toggleModule(id: string, on: boolean) {
    const set = new Set(d.island.modules);
    on ? set.add(id) : set.delete(id);
    d.island.modules = [...set];
  }
</script>

<Preview {d} focus="island" height={150} />

<Group>
  <Row label="Dynamic Island" desc="A live activity pill at the top of the screen. Hover or click to expand.">
    <Toggle bind:value={d.island.enabled} />
  </Row>
</Group>

<Group title="Look">
  <Row label="Style" disabled={!d.island.enabled}>
    <Seg bind:value={d.island.style} options={[{ value: "black", label: "Black" }, { value: "glass", label: "Glass" }]} />
  </Row>
  <Row label="Width" disabled={!d.island.enabled}>
    <Slider bind:value={d.island.width} min={140} max={300} step={2} format={(v) => `${v} px`} />
  </Row>
  <Row label="Distance from top" disabled={!d.island.enabled}>
    <Slider bind:value={d.island.offsetY} min={0} max={40} step={1} format={(v) => `${v} px`} />
  </Row>
  <Row label="Display" disabled={!d.island.enabled}>
    <MonitorSelect bind:value={d.island.monitor} {rt} />
  </Row>
</Group>

<Group title="Behavior">
  <Row label="Expand on hover" desc="Otherwise click to expand." disabled={!d.island.enabled}>
    <Toggle bind:value={d.island.expandOnHover} />
  </Row>
  <Row label="Alert duration" desc="How long volume, brightness and other alerts stay up." disabled={!d.island.enabled}>
    <Slider bind:value={d.island.activitySeconds} min={1} max={8} step={0.5} format={(v) => `${v} s`} />
  </Row>
</Group>

<Group title="Live activities">
  {#each ACT as [key, label, desc]}
    <Row {label} {desc} disabled={!d.island.enabled}>
      <Toggle bind:value={d.island[key]} />
    </Row>
  {/each}
</Group>

<Group title="Custom modules" note="Modules come from extensions: a program Glasswork runs on an interval whose output appears in the expanded island. See Extensions.">
  {#each modules as m}
    <Row label={m.title} desc={`From ${m.ext}`} disabled={!d.island.enabled}>
      <Toggle value={d.island.modules.includes(m.id)} onchange={(v) => toggleModule(m.id, v)} />
    </Row>
  {:else}
    <Row label="No modules installed" desc="Enable an extension that defines islandModules." />
  {/each}
</Group>
