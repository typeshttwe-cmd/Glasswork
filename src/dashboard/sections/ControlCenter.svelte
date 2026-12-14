<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Hotkey from "../ui/Hotkey.svelte";

  let { d = $bindable() }: { d: Settings } = $props();

  const ALL = [
    { id: "connectivity", label: "Connectivity", desc: "Wi-Fi and Bluetooth radios (on/off), Dark Mode, Focus" },
    { id: "appearance", label: "Dark Mode", desc: "Shown on its own when Connectivity is hidden" },
    { id: "display", label: "Display", desc: "Brightness for laptop panels and DDC/CI monitors" },
    { id: "sound", label: "Sound", desc: "Output volume and mute" },
    { id: "media", label: "Now Playing", desc: "Media controls for the current app" },
    { id: "battery", label: "Battery", desc: "Shown only on devices with a battery" },
    { id: "shortcuts", label: "Shortcuts", desc: "Lock, Snip, Project, Settings" },
    { id: "calendar", label: "Calendar", desc: "This month at a glance" },
  ];

  const order = $derived([...d.controlCenter.tiles, ...ALL.map((a) => a.id).filter((id) => !d.controlCenter.tiles.includes(id))]);
  const info = (id: string) => ALL.find((a) => a.id === id)!;

  function toggle(id: string, on: boolean) {
    const t = d.controlCenter.tiles.filter((x) => x !== id);
    if (on) {
      // Keep the tile at its current place in the list.
      const at = order.indexOf(id);
      const before = order.slice(0, at).filter((x) => t.includes(x)).length;
      t.splice(before, 0, id);
    }
    d.controlCenter.tiles = t;
  }

  function move(id: string, dir: -1 | 1) {
    const t = [...d.controlCenter.tiles];
    const i = t.indexOf(id);
    const j = i + dir;
    if (i < 0 || j < 0 || j >= t.length) return;
    [t[i], t[j]] = [t[j], t[i]];
    d.controlCenter.tiles = t;
  }
</script>

<Group>
  <Row label="Control Center" desc="Quick settings in the top-right corner. Also opens from the Dynamic Island (double-click) and Spotlight.">
    <Toggle bind:value={d.controlCenter.enabled} />
  </Row>
  <Row label="Keyboard shortcut" disabled={!d.controlCenter.enabled}>
    <Hotkey bind:value={d.controlCenter.hotkey} />
  </Row>
</Group>

<Group title="Modules">
  {#each order as id (id)}
    {@const on = d.controlCenter.tiles.includes(id)}
    <Row label={info(id).label} desc={info(id).desc}>
      {#if on}
        <button class="icon-btn" title="Move up" onclick={() => move(id, -1)}><Icon name="arrow-up" size={13} /></button>
        <button class="icon-btn" title="Move down" onclick={() => move(id, 1)}><Icon name="arrow-down" size={13} /></button>
      {/if}
      <Toggle value={on} onchange={(v) => toggle(id, v)} />
    </Row>
  {/each}
</Group>

<Group title="What Windows does not allow">
  <div class="limits">
    <p>
      Windows has no public API for apps to switch <b>Focus / Do not disturb</b>, <b>Night light</b>, <b>Airplane mode</b> or
      <b>Cast</b>, or to read other apps' notifications without packaging. Glasswork does not fake these: their buttons open the
      matching page in Windows Settings.
    </p>
    <p>
      Wi-Fi and Bluetooth use the Windows radio API. If a radio is managed by a policy or driver that refuses changes, its
      button opens Settings instead. Network names need location access on Windows 11 24H2 and later.
    </p>
  </div>
</Group>

<style>
  .limits {
    padding: 4px 14px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-2);
  }
</style>
