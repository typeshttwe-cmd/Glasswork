<script lang="ts">
  import type { Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Seg from "../ui/Seg.svelte";

  let { d = $bindable() }: { d: Settings } = $props();
  let expanded = $state(false);
  let bounce = $state(0);
</script>

<div class="demo">
  <button class="pill" class:open={expanded} onclick={() => (expanded = !expanded)}>
    {#if expanded}<span class="in">Spring animation · tap to close</span>{:else}<span class="dot"></span>{/if}
  </button>
  <button class="tile" onclick={() => bounce++} aria-label="Play launch animation">
    {#key bounce}<span class="ico {bounce ? d.dock.launchAnimation : ''}"></span>{/key}
  </button>
  <p class="tertiary">Click the island and the icon to try the current settings.</p>
</div>

<Group>
  <Row label="Animation speed" desc="Scales every transition in the island, dock, panels and widgets.">
    <Slider bind:value={d.appearance.animationSpeed} min={0.5} max={2} step={0.05} format={(v) => (v === 1 ? "Normal" : `${v.toFixed(2)}×`)} />
  </Row>
  <Row label="Reduce motion" desc="Replaces movement with simple fades. Also follows your Windows animation setting.">
    <Toggle bind:value={d.appearance.reduceMotion} />
  </Row>
  <Row label="Dock launch animation">
    <Seg bind:value={d.dock.launchAnimation} options={[{ value: "bounce", label: "Bounce" }, { value: "pulse", label: "Pulse" }, { value: "none", label: "None" }]} />
  </Row>
  <Row label="Magnification" desc="The dock's wave effect under the pointer.">
    <Toggle bind:value={d.dock.magnification} />
  </Row>
  <Row label="Expand the island on hover"><Toggle bind:value={d.island.expandOnHover} /></Row>
</Group>

<style>
  .demo {
    position: relative;
    height: 200px;
    margin-bottom: 20px;
    border-radius: 12px;
    background: linear-gradient(160deg, #2b2f6b, #14183a);
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
    overflow: hidden;
  }
  .pill {
    position: absolute;
    top: 14px;
    left: 50%;
    transform: translateX(-50%);
    width: 120px;
    height: 32px;
    border: 0;
    border-radius: 18px;
    background: #000;
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 12px;
    transition:
      width calc(0.55s * var(--speed)) var(--spring),
      height calc(0.55s * var(--speed)) var(--spring),
      border-radius calc(0.55s * var(--speed)) var(--spring);
  }
  .pill.open {
    width: 300px;
    height: 76px;
    border-radius: 28px;
    justify-content: center;
  }
  .in {
    font-size: 12.5px;
    animation: fade-up calc(0.3s * var(--speed)) var(--ease-out) both;
    animation-delay: calc(0.12s * var(--speed));
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #1c1c1e;
    box-shadow: inset 0 0 0 1.5px #2c2c30;
  }
  .tile {
    position: absolute;
    bottom: 18px;
    left: 50%;
    transform: translateX(-50%);
    padding: 8px;
    border: 0;
    border-radius: 18px;
    background: rgb(255 255 255 / 0.14);
    backdrop-filter: blur(20px);
    box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.3);
  }
  .ico {
    display: block;
    width: 48px;
    height: 48px;
    border-radius: 12px;
    background: linear-gradient(#ffb340, #ff7a00);
  }
  .ico.bounce {
    animation: bounce calc(1.1s * var(--speed)) var(--ease) 2;
  }
  .ico.pulse {
    animation: pulse calc(0.9s * var(--speed)) ease-in-out 2;
  }
  @keyframes bounce {
    0%, 100% { transform: translateY(0); }
    35% { transform: translateY(-26px); }
    60% { transform: translateY(0); }
    75% { transform: translateY(-8px); }
  }
  @keyframes pulse {
    0%, 100% { transform: scale(1); opacity: 1; }
    50% { transform: scale(0.86); opacity: 0.6; }
  }
  p {
    position: absolute;
    left: 16px;
    bottom: 8px;
    font-size: 11px;
    margin: 0;
    color: rgb(255 255 255 / 0.55) !important;
  }
</style>
