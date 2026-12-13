<script lang="ts">
  // Visualizer Studio: the default scene and look for every visualizer.
  // Previews follow the draft live; Apply saves it.
  import { call, type Settings, type VisualizerScene } from "../../lib/api";
  import { audio } from "../../lib/audio.svelte";
  import Icon from "../../lib/Icon.svelte";
  import VisualizerCanvas from "../../lib/VisualizerCanvas.svelte";
  import { SCENES, PALETTES } from "../../lib/visualizer";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Slider from "../ui/Slider.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Seg from "../ui/Seg.svelte";

  let { d = $bindable() }: { d: Settings } = $props();
  const v = $derived(d.visualizer);
  let paused = $state(false);
  let big: HTMLDivElement | undefined = $state();

  const PALS = [
    { id: "album", name: "Album", colors: ["#e85d75", "#f3a3b5", "#ffffff"] },
    { id: "accent", name: "Accent", colors: ["var(--accent)", "#9fd0ff", "#ffffff"] },
    ...Object.entries(PALETTES).map(([id, colors]) => ({ id, name: id[0].toUpperCase() + id.slice(1), colors })),
    { id: "custom", name: "Custom", colors: d.visualizer.colors.length ? d.visualizer.colors : ["#ff2bd6", "#00f0ff", "#ffffff"] },
  ];
  function setColor(i: number, c: string) {
    const cols = [...(d.visualizer.colors.length ? d.visualizer.colors : ["#ff2bd6", "#00f0ff", "#ffffff"])];
    cols[i] = c;
    d.visualizer.colors = cols;
    d.visualizer.palette = "custom";
  }
  // Save the current frame as a PNG (Familiar-style "save the frame").
  function snapshot() {
    const c = big?.querySelector("canvas");
    if (!c) return;
    const a = document.createElement("a");
    a.href = c.toDataURL("image/png");
    a.download = `glasswork-${v.scene}.png`;
    a.click();
  }
  const addWidget = (scene: VisualizerScene) => call("widget_add", { kind: "visualizer", w: 356, h: 170, config: { scene } });
</script>

<div class="hero" bind:this={big}>
  <VisualizerCanvas override={d.visualizer} {paused} />
  <div class="bar">
    <b>{SCENES.find((s) => s.id === v.scene)?.name}</b>
    <span>{SCENES.find((s) => s.id === v.scene)?.desc}</span>
    <span class="sp"></span>
    <button class="hb" onclick={() => (paused = !paused)} title={paused ? "Resume" : "Pause on this frame"}><Icon name={paused ? "play" : "pause"} size={13} /></button>
    <button class="hb" onclick={snapshot} title="Save this frame as a picture"><Icon name="camera" size={14} /></button>
    <button class="btn primary" onclick={() => addWidget(v.scene)}><Icon name="plus" size={12} /> Add to Desktop</button>
  </div>
  {#if audio.error}<div class="err">Can't hear the sound right now: {audio.error}</div>{/if}
</div>

<div class="scenes">
  {#each SCENES as s}
    <button class="scene" class:on={v.scene === s.id} onclick={() => (d.visualizer.scene = s.id)}>
      <div class="mini"><VisualizerCanvas override={{ ...d.visualizer, scene: s.id, glow: false }} showArt={false} /></div>
      <b>{s.name}</b>
    </button>
  {/each}
</div>

<Group title="Colors">
  <div class="pals">
    {#each PALS as p}
      <button class="pal" class:on={v.palette === p.id} onclick={() => (d.visualizer.palette = p.id as any)}>
        <span class="sw">{#each p.colors as c}<i style="background:{c}"></i>{/each}</span>{p.name}
      </button>
    {/each}
  </div>
  {#if v.palette === "custom"}
    <Row label="Custom colors">
      {#each [0, 1, 2] as i}
        <input type="color" value={(v.colors[i] ?? ["#ff2bd6", "#00f0ff", "#ffffff"][i]).startsWith("#") ? (v.colors[i] ?? ["#ff2bd6", "#00f0ff", "#ffffff"][i]) : "#ffffff"} onchange={(e) => setColor(i, e.currentTarget.value)} />
      {/each}
    </Row>
  {/if}
</Group>

<Group title="Motion">
  <Row label="Sensitivity" desc="How strongly the scene reacts to quiet music."><Slider bind:value={d.visualizer.sensitivity} min={0.2} max={4} step={0.05} format={(x) => `${x.toFixed(1)}×`} /></Row>
  <Row label="Speed" desc="Drift and rotation of the scene."><Slider bind:value={d.visualizer.speed} min={0.25} max={3} step={0.05} format={(x) => `${x.toFixed(2)}×`} /></Row>
  <Row label="Smoothing" desc="Higher is calmer, lower is snappier."><Slider bind:value={d.visualizer.smoothing} min={0} max={0.95} /></Row>
  <Row label="Glow"><Toggle bind:value={d.visualizer.glow} /></Row>
  <Row label="Mirror" desc="Reflect bars, dots and waves around the middle."><Toggle bind:value={d.visualizer.mirror} /></Row>
</Group>

<Group title="Look and sound" note="Sound is analyzed on your PC and never recorded or sent anywhere. Listening only happens while a visualizer is on screen.">
  <Row label="Background"><Seg bind:value={d.visualizer.background} options={[{ value: "transparent", label: "None" }, { value: "glass", label: "Glass" }, { value: "dark", label: "Dark" }, { value: "album", label: "Album" }]} /></Row>
  <Row label="Opacity"><Slider bind:value={d.visualizer.opacity} min={0.1} max={1} /></Row>
  <Row label="Listen to" desc="What you hear from your speakers, or a microphone (only used if every visualizer on screen asks for it)."><Seg bind:value={d.visualizer.source} options={[{ value: "system", label: "Computer sound" }, { value: "mic", label: "Microphone" }]} /></Row>
</Group>

<style>
  .hero {
    position: relative;
    height: 260px;
    border-radius: 16px;
    overflow: hidden;
    margin-bottom: 14px;
    background:
      radial-gradient(120% 120% at 0% 0%, rgb(94 92 230 / 0.35), transparent 60%),
      radial-gradient(120% 120% at 100% 100%, rgb(255 55 95 / 0.25), transparent 60%),
      #0c0c14;
  }
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    color: #fff;
    background: linear-gradient(transparent, rgb(0 0 0 / 0.55));
    font-size: 12px;
  }
  .bar span {
    opacity: 0.75;
  }
  .bar .sp {
    flex: 1;
  }
  .hb {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: none;
    background: rgb(255 255 255 / 0.16);
    color: #fff;
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .err {
    position: absolute;
    top: 10px;
    left: 12px;
    right: 12px;
    font-size: 12px;
    color: #ffb4ad;
  }
  .scenes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 10px;
    margin-bottom: 22px;
  }
  .scene {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border-radius: 12px;
    border: 2px solid transparent;
    background: var(--fill);
    color: var(--text);
    font: 12px var(--font);
    cursor: pointer;
  }
  .scene.on {
    border-color: var(--accent);
  }
  .mini {
    position: relative;
    height: 70px;
    border-radius: 8px;
    overflow: hidden;
    background: #0c0c14;
  }
  .pals {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 10px 14px;
  }
  .pal {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 5px 11px 5px 6px;
    border-radius: 999px;
    border: 1.5px solid var(--stroke);
    background: var(--fill);
    color: var(--text);
    font: 12px var(--font);
    cursor: pointer;
  }
  .pal.on {
    border-color: var(--accent);
  }
  .sw {
    display: flex;
  }
  .sw i {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    margin-right: -4px;
    border: 1.5px solid var(--glass-bg, #222);
  }
  input[type="color"] {
    width: 34px;
    height: 26px;
    border: none;
    background: none;
    cursor: pointer;
  }
</style>
