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
    ["showTimer", "Timer and stopwatch", "Countdown or stopwatch in the island; start a timer from Spotlight (\"timer 5m\")."],
    ["showNetwork", "Network", "Wi-Fi name and live download and upload speed."],
    ["showPrivacy", "Microphone and camera", "An orange (microphone) or green (camera) dot while an app uses them. Read from Windows' privacy records; best-effort."],
    ["showFocus", "Focus", "A moon while Focus is on. Focus keeps the island quiet; turn it on in Notification Center."],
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
  <Row label="Expanded width" disabled={!d.island.enabled}>
    <Slider bind:value={d.island.expandedWidth} min={360} max={560} step={10} format={(v) => `${v} px`} />
  </Row>
  <Row label="Color" desc="Replaces the style's background. Clear it to go back." disabled={!d.island.enabled}>
    <input type="color" class="swatch" value={d.island.color || "#000000"} oninput={(e) => (d.island.color = (e.currentTarget as HTMLInputElement).value)} />
    {#if d.island.color}<button class="btn ghost" onclick={() => (d.island.color = "")}>Clear</button>{/if}
  </Row>
  {#if d.island.color}
    <Row label="Opacity"><Slider bind:value={d.island.opacity} min={0.2} max={1} /></Row>
  {/if}
  <Row label="Animation" disabled={!d.island.enabled}>
    <Seg bind:value={d.island.animation} options={[{ value: "spring", label: "Spring" }, { value: "smooth", label: "Smooth" }, { value: "snappy", label: "Snappy" }]} />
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

<style>
  .swatch {
    width: 34px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
  }
</style>
