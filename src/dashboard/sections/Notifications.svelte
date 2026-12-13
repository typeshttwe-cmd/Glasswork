<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Hotkey from "../ui/Hotkey.svelte";

  let { d = $bindable(), rt = null }: { d: Settings; rt?: any } = $props();
</script>

<Group note="Windows only shares other apps' notifications with packaged Store apps, so the history holds what Glasswork itself sees: music, timers, downloads, power, Wi-Fi and Bluetooth, and extensions. It lives in memory and is cleared when Glasswork quits.">
  <Row label="Notification Center" desc="Opens from the clock in the menu bar.">
    <Toggle bind:value={d.notifications.enabled} />
  </Row>
  <Row label="Keyboard shortcut" disabled={!d.notifications.enabled}><Hotkey bind:value={d.notifications.hotkey} /></Row>
  <Row label="Keep up to" disabled={!d.notifications.enabled}>
    <Slider bind:value={d.notifications.historyLimit} min={10} max={500} step={10} format={(v) => `${v}`} />
  </Row>
  <Row label="Group by app"><Toggle bind:value={d.notifications.groupBySource} /></Row>
</Group>

<Group title="Widgets">
  <Row label="Now Playing"><Toggle bind:value={d.notifications.showMedia} /></Row>
  <Row label="Calendar"><Toggle bind:value={d.notifications.showCalendar} /></Row>
  <Row label="Weather" desc="Uses the location set under Widgets."><Toggle bind:value={d.notifications.showWeather} /></Row>
</Group>

<Group title="Record">
  {#each [["track", "Music"], ["timer-done", "Timers"], ["download-done", "Downloads"], ["power", "Charger and battery"], ["toggle", "Wi-Fi and Bluetooth"], ["volume", "Volume changes"]] as [k, label] (k)}
    <Row {label}>
      <Toggle
        value={!d.notifications.muted.includes(k)}
        onchange={(on) => (d.notifications.muted = on ? d.notifications.muted.filter((x) => x !== k) : [...d.notifications.muted, k])}
      />
    </Row>
  {/each}
</Group>
