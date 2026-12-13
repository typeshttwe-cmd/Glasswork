<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Hotkey from "../ui/Hotkey.svelte";

  let { d = $bindable(), rt = null }: { d: Settings; rt?: any } = $props();
</script>

<Group>
  <Row label="Launchpad" desc="All your apps in a full-screen grid. Drag one app onto another to make a folder; right-click to hide an app.">
    <Toggle bind:value={d.launchpad.enabled} />
  </Row>
  <Row label="Keyboard shortcut" disabled={!d.launchpad.enabled}><Hotkey bind:value={d.launchpad.hotkey} /></Row>
</Group>

<Group title="Layout">
  <Row label="Icon size"><Slider bind:value={d.launchpad.iconSize} min={48} max={112} step={4} format={(v) => `${v} px`} /></Row>
  <Row label="Columns" desc="Fewer are used when the screen is narrow."><Slider bind:value={d.launchpad.columns} min={4} max={10} step={1} format={(v) => String(v)} /></Row>
  <Row label="Group by category" desc="Browsers, Development, Games, Media and so on, instead of your own order."><Toggle bind:value={d.launchpad.byCategory} /></Row>
</Group>

<Group title="Arrangement">
  <Row label="{d.launchpad.folders.length} folder{d.launchpad.folders.length === 1 ? '' : 's'}, {d.launchpad.hidden.length} hidden app{d.launchpad.hidden.length === 1 ? '' : 's'}" desc="Restore the alphabetical layout and show hidden apps again.">
    <button class="btn" onclick={() => { d.launchpad.order = []; d.launchpad.folders = []; d.launchpad.hidden = []; }}>Reset</button>
  </Row>
</Group>
