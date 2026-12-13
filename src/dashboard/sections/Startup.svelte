<script lang="ts">
  import { call, type Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";

  let { d = $bindable(), rt, notify }: { d: Settings; rt: any; notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();
</script>

<Group>
  <Row label="Open Glasswork when you sign in" desc="Adds Glasswork to your user's startup apps (no admin rights needed).">
    <Toggle bind:value={d.startup.launchAtLogin} />
  </Row>
  <Row label="Show this dashboard when Glasswork starts">
    <Toggle bind:value={d.startup.openDashboard} />
  </Row>
</Group>

<Group title="Shortcuts">
  <Row label="Spotlight" desc={d.spotlight.enabled ? d.spotlight.hotkey : "Off"} />
  <Row label="Control Center" desc={d.controlCenter.enabled ? d.controlCenter.hotkey : "Off"} />
  <Row label="Dashboard" desc="Tray icon, or start Glasswork again while it is running." />
</Group>

<Group
  title="Settings and recovery"
  note="Settings are written atomically with a backup copy. If the file is damaged, Glasswork recovers from the backup. Changes it makes to Windows (taskbar auto-hide, wallpaper, cursors) are recorded first and undone when you quit, or on the next start after a crash."
>
  <Row label="Data folder" desc={rt?.dataDir ?? ""}>
    <button class="btn" onclick={() => call("open_data_folder")}>Open</button>
  </Row>
  <Row label="Quit Glasswork" desc="Restores the taskbar, wallpaper and cursors, then exits.">
    <button
      class="btn danger"
      onclick={() => {
        notify("Quitting…");
        call("quit_app");
      }}>Quit</button
    >
  </Row>
</Group>
