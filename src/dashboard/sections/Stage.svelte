<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Hotkey from "../ui/Hotkey.svelte";

  let { d = $bindable(), rt = null }: { d: Settings; rt?: any } = $props();
</script>

<Group note="Stage Manager moves windows with the standard Windows APIs. Windows of apps running as administrator cannot be moved by a normal app and are skipped. Windows' own virtual desktops have no public API, so workspaces here are window groups.">
  <Row label="Stage Manager" desc="See every window, arrange the one in front, and switch between saved groups of windows.">
    <Toggle bind:value={d.stage.enabled} />
  </Row>
  <Row label="Keyboard shortcut" disabled={!d.stage.enabled}><Hotkey bind:value={d.stage.hotkey} /></Row>
  <Row label="Snapping shortcuts" desc="Ctrl+Alt with arrows (halves), Enter (fill), C (center), U I J K (quarters), D F G (thirds)." disabled={!d.stage.enabled}>
    <Toggle bind:value={d.stage.snapHotkeys} />
  </Row>
  <Row label="Gap between windows" disabled={!d.stage.enabled}>
    <Slider bind:value={d.stage.gap} min={0} max={40} step={1} format={(v) => `${v} px`} />
  </Row>
</Group>

<Group title="Groups">
  <Row label="Minimize other windows" desc="When a group goes on stage."><Toggle bind:value={d.stage.minimizeOthers} /></Row>
  {#each d.stage.groups as g, i (g.id)}
    <Row label={g.name} desc={g.windows.map((w) => w.exe.split("\\\\").pop()).join(", ")}>
      <button class="btn ghost danger" onclick={() => (d.stage.groups = d.stage.groups.filter((_, j) => j !== i))}>Delete</button>
    </Row>
  {/each}
  {#if !d.stage.groups.length}
    <Row label="No groups yet" desc="Open Stage Manager and choose “Save current windows”." />
  {/if}
</Group>
