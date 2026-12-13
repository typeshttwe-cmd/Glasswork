<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Seg from "../ui/Seg.svelte";

  let { d = $bindable(), rt }: { d: Settings; rt: any } = $props();
</script>

<Group>
  <Row label="Step aside for fullscreen apps and games" desc="Hides the island and Dock on a display where a fullscreen app is in front.">
    <Toggle bind:value={d.performance.hideOnFullscreen} />
  </Row>
  <Row label="Low power mode" desc="Flat tint instead of blur, gentler animations, slower system sampling.">
    <Toggle bind:value={d.performance.lowPower} />
  </Row>
  <Row label="System sampling" desc="How often CPU, GPU, memory and network are measured for widgets and the island.">
    <Seg
      bind:value={d.performance.metricsIntervalMs}
      options={[{ value: 1000, label: "1 s" }, { value: 1500, label: "1.5 s" }, { value: 3000, label: "3 s" }, { value: 5000, label: "5 s" }]}
    />
  </Row>
  <Row label="GPU acceleration" desc="Renders with the GPU. Takes effect the next time Glasswork starts.">
    <Toggle bind:value={d.performance.gpuAcceleration} />
  </Row>
</Group>

{#if rt}
  <Group title="This PC">
    <Row label="Processor" desc={rt.cpu} />
    <Row label="Graphics" desc={rt.gpu || "Unknown"} />
    <Row label="Displays" desc={(rt.monitors ?? []).map((m: any) => `${m.width}×${m.height} at ${Math.round(m.scale * 100)}%`).join(", ")} />
    <Row label="Windows transparency effects" desc={rt.transparencyEnabled ? "On" : "Off"} />
  </Group>
{/if}

<p class="tertiary small">
  Glasswork's overlays are separate lightweight windows sharing one WebView2 runtime. System data is read in Rust on two
  background threads and pushed only when it changes.
</p>

<style>
  .small {
    font-size: 11.5px;
    line-height: 1.5;
    margin: 0 12px;
  }
</style>
