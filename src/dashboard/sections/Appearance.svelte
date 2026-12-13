<script lang="ts">
  import { call, type Settings } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Seg from "../ui/Seg.svelte";
  import Preview from "../ui/Preview.svelte";

  let { d = $bindable(), rt }: { d: Settings; rt: any } = $props();
  const a = $derived(d.appearance);
  const ACCENTS = ["#0a84ff", "#5e5ce6", "#bf5af2", "#ff375f", "#ff453a", "#ff9f0a", "#ffd60a", "#30d158", "#64d2ff", "#8e8e93"];

  async function pickCursors() {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p) d.cursors.schemeFolder = p;
  }
</script>

<Preview {d} focus="glass" />

{#if rt && !rt.transparencyEnabled}
  <div class="warn">
    Windows transparency effects are off (Settings › Personalization › Colors). Glasswork still blurs its own surfaces, but
    some Windows builds draw flat backgrounds until transparency is turned on.
    <button class="btn" onclick={() => call("open_target", { target: "ms-settings:colors" })}>Open Colors</button>
  </div>
{/if}

<Group title="Theme">
  <Row label="Appearance" desc="System follows the Windows light or dark setting.">
    <Seg bind:value={d.appearance.theme} options={[{ value: "system", label: "Auto" }, { value: "light", label: "Light" }, { value: "dark", label: "Dark" }]} />
  </Row>
  <Row label="Accent color">
    <div class="swatches">
      <button
        class="sw sys"
        class:on={a.useSystemAccent}
        title="Windows accent"
        aria-label="Use the Windows accent color"
        style="--c:{live.systemAccent ?? '#0078d4'}"
        onclick={() => (d.appearance.useSystemAccent = true)}
      ></button>
      {#each ACCENTS as c}
        <button
          class="sw"
          class:on={!a.useSystemAccent && a.accent.toLowerCase() === c}
          style="--c:{c}"
          aria-label="Accent {c}"
          onclick={() => {
            d.appearance.useSystemAccent = false;
            d.appearance.accent = c;
          }}
        ></button>
      {/each}
      <label class="sw custom" title="Custom color" style="--c:{a.accent}">
        <input
          type="color"
          value={a.accent}
          oninput={(e) => {
            d.appearance.useSystemAccent = false;
            d.appearance.accent = (e.currentTarget as HTMLInputElement).value;
          }}
        />
      </label>
    </div>
  </Row>
</Group>

<Group title="Liquid Glass" note="One engine styles every surface. Blur comes from Windows' own compositor (DWM) behind panels, so it costs Glasswork no GPU time; every surface also paints its own glass, so text stays readable when Windows draws no blur (battery saver, transparency effects off).">
  <Row label="Material" desc="Liquid is clear with bright edges; Acrylic is frosted with grain; Mica is soft and mostly opaque; Solid has no transparency.">
    <Seg bind:value={d.appearance.material} options={[{ value: "liquid", label: "Liquid" }, { value: "acrylic", label: "Acrylic" }, { value: "mica", label: "Mica" }, { value: "solid", label: "Solid" }]} />
  </Row>
  <Row label="Tint" desc="Colors the glass. Clear it for neutral glass.">
    <input type="color" class="swatch" value={d.appearance.tint || "#808080"} oninput={(e) => (d.appearance.tint = (e.currentTarget as HTMLInputElement).value)} />
    {#if d.appearance.tint}<button class="btn ghost" onclick={() => (d.appearance.tint = "")}>Clear</button>{/if}
  </Row>
  {#if d.appearance.tint}
    <Row label="Tint strength"><Slider bind:value={d.appearance.tintStrength} /></Row>
  {/if}
  <Row label="Edge highlight" desc="Brightness of the glass rim."><Slider bind:value={d.appearance.border} /></Row>
  <Row label="Shadow"><Slider bind:value={d.appearance.shadow} /></Row>
  <Row label="Glass opacity" desc="How much tint the glass carries. Lower is clearer.">
    <Slider bind:value={d.appearance.glassOpacity} />
  </Row>
  <Row label="Blur">
    <Seg bind:value={d.appearance.blur} options={[{ value: "off", label: "Off" }, { value: "light", label: "Light" }, { value: "strong", label: "Strong" }]} />
  </Row>
  <Row label="Refraction highlights" desc="Light-catching edges and the top sheen.">
    <Slider bind:value={d.appearance.refraction} />
  </Row>
  <Row label="Dynamic lighting" desc="A soft highlight follows the pointer over glass.">
    <Toggle bind:value={d.appearance.dynamicLighting} />
  </Row>
  <Row label="Corner radius">
    <Slider bind:value={d.appearance.cornerRadius} min={0} max={32} step={1} format={(v) => `${v} px`} />
  </Row>
</Group>

<Group title="Text">
  <Row label="Text size">
    <Slider bind:value={d.appearance.fontScale} min={0.85} max={1.3} step={0.05} format={(v) => `${Math.round(v * 100)}%`} />
  </Row>
</Group>

<Group
  title="Cursors"
  note="Choose a folder containing a cursor scheme (.cur and .ani files; names like “arrow”, “busy” or “link” are matched to each role). Glasswork remembers your current cursors and puts them back when you clear this or quit."
>
  <Row label="Cursor scheme" desc={d.cursors.schemeFolder || "Windows default"}>
    {#if d.cursors.schemeFolder}<button class="btn ghost" onclick={() => (d.cursors.schemeFolder = "")}>Clear</button>{/if}
    <button class="btn" onclick={pickCursors}>Choose Folder…</button>
  </Row>
</Group>

<style>
  .swatches {
    display: flex;
    gap: 7px;
    align-items: center;
  }
  .sw {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 0;
    padding: 0;
    background: var(--c);
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.15);
    position: relative;
  }
  .sw.on::after {
    content: "";
    position: absolute;
    inset: 6px;
    border-radius: 50%;
    background: #fff;
  }
  .sw.sys {
    background: conic-gradient(var(--c) 0 50%, #8e8e93 50% 100%);
  }
  .custom {
    background: conic-gradient(red, yellow, lime, cyan, blue, magenta, red);
    overflow: hidden;
  }
  .custom input {
    opacity: 0;
    width: 100%;
    height: 100%;
    cursor: pointer;
  }
  .warn {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 18px;
    padding: 10px 14px;
    border-radius: 10px;
    background: rgb(255 159 10 / 0.14);
    box-shadow: inset 0 0 0 0.5px rgb(255 159 10 / 0.4);
    font-size: 12px;
    line-height: 1.45;
  }
  .warn button {
    flex: none;
  }
</style>
