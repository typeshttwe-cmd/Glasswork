<script lang="ts">
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";

  let { rt }: { rt: any } = $props();
</script>

<div class="hero">
  <img src="/app-icon.png" alt="" />
  <div>
    <h2>Glasswork</h2>
    <p class="secondary">Version {rt?.version ?? ""} · A macOS-inspired desktop for Windows 11, written in Rust.</p>
  </div>
</div>

<Group title="Known limits" note="Glasswork only shows controls it can actually drive. These are Windows restrictions, not missing features.">
  <Row label="Notifications from other apps" desc="Windows only shares toast notifications with packaged (MSIX) apps that the user approves. The island shows Glasswork's own alerts, media, timers and downloads." />
  <Row label="Focus, Night light, Airplane mode, Cast" desc="No public API; their buttons open Windows Settings." />
  <Row label="Brightness" desc="Works for laptop panels (WMI) and external monitors with DDC/CI turned on in the monitor's menu." />
  <Row label="Download progress" desc="Read from partial files in your Downloads folder; browsers do not publish the total size, so progress shows activity and speed." />
  <Row label="Wi-Fi network name" desc="Needs location access for desktop apps on Windows 11 24H2 and later." />
  <Row label="Battery" desc="Shown only on devices that report one." />
</Group>

<style>
  .hero {
    display: flex;
    align-items: center;
    gap: 18px;
    margin: 6px 4px 26px;
  }
  .hero img {
    width: 84px;
    height: 84px;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 24px;
  }
  p {
    margin: 0;
  }
</style>
