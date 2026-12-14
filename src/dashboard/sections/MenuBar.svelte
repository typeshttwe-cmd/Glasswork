<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";

  let { d = $bindable(), rt = null }: { d: Settings; rt?: any } = $props();
</script>

<Group>
  <Row label="Menu bar" desc="A glass bar across the top of the screen with the app in front, status and the clock.">
    <Toggle bind:value={d.menubar.enabled} />
  </Row>
  <Row label="Display" disabled={!d.menubar.enabled}>
    <select class="field" bind:value={d.menubar.monitor}>
      <option value={-1}>Same as the Dynamic Island</option>
      {#each rt?.monitors ?? [] as m}
        <option value={m.index}>Display {m.index + 1} — {m.width}×{m.height}</option>
      {/each}
    </select>
  </Row>
  <Row label="Reserve space" desc="Maximized windows stop below the bar instead of under it, like the taskbar." disabled={!d.menubar.enabled}>
    <Toggle bind:value={d.menubar.reserveSpace} />
  </Row>
  <Row label="Height" disabled={!d.menubar.enabled}>
    <Slider bind:value={d.menubar.height} min={24} max={44} step={1} format={(v) => `${v} px`} />
  </Row>
  <Row label="Opacity" disabled={!d.menubar.enabled}>
    <Slider bind:value={d.menubar.opacity} />
  </Row>
</Group>

<Group title="Style" note="Themes & Presets › Caelestia or Serpantinum sets the style together with its colors and glass. Choosing it here keeps your colors.">
  <Row label="Desktop style" desc="Reshapes the menu bar, Control Center, Dock, island and widget cards.">
    <select class="field" bind:value={d.appearance.style}>
      <option value="">Classic</option>
      <option value="caelestia">Caelestia — floating pastel pill</option>
      <option value="serpantinum">Serpantinum — segmented smoked glass</option>
    </select>
  </Row>
  <Row label="Workspaces" desc="Your virtual desktops; click one to switch to it (Windows' own Ctrl+Win+arrow shortcut)." disabled={!d.appearance.style}>
    <Toggle bind:value={d.menubar.showWorkspaces} />
  </Row>
  <Row label="Telemetry" desc="Processor, memory and graphics load." disabled={!d.appearance.style}>
    <Toggle bind:value={d.menubar.showTelemetry} />
  </Row>
</Group>

<Group title="Items">
  <Row label="App in front" desc="Click it to arrange its window with Stage Manager."><Toggle bind:value={d.menubar.showAppName} /></Row>
  <Row label="Battery"><Toggle bind:value={d.menubar.showBattery} /></Row>
  <Row label="Wi-Fi"><Toggle bind:value={d.menubar.showWifi} /></Row>
  <Row label="Bluetooth"><Toggle bind:value={d.menubar.showBluetooth} /></Row>
  <Row label="Volume"><Toggle bind:value={d.menubar.showVolume} /></Row>
  <Row label="Processor usage"><Toggle bind:value={d.menubar.showCpu} /></Row>
</Group>

<Group title="Clock" note="Click the clock to open Notification Center.">
  <Row label="Show the date"><Toggle bind:value={d.menubar.showDate} /></Row>
  <Row label="Show seconds"><Toggle bind:value={d.menubar.showSeconds} /></Row>
  <Row label="24-hour clock"><Toggle bind:value={d.menubar.clock24h} /></Row>
</Group>
