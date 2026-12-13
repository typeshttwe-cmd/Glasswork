<script lang="ts">
  import { call, iconUrl, imageUrl, type DockItem, type Settings } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Seg from "../ui/Seg.svelte";
  import Preview from "../ui/Preview.svelte";
  import MonitorSelect from "../ui/MonitorSelect.svelte";
  import AppPicker from "../ui/AppPicker.svelte";

  let { d = $bindable(), rt }: { d: Settings; rt: any } = $props();
  let picking = $state(false);
  let dragFrom = $state<number | null>(null);

  const newId = (p: string) => `${p}-${Date.now().toString(36)}${Math.floor(Math.random() * 1e4)}`;
  const stem = (p: string) => (p.split(/[\\/]/).pop() ?? p).replace(/\.(lnk|exe|url|bat|cmd)$/i, "");
  const TRASH = "::{645FF040-5081-101B-9F08-00AA002F954E}";

  function iconFor(it: DockItem) {
    if (it.customIcon) return imageUrl(it.customIcon);
    if (it.type === "trash") return iconUrl(TRASH, 64, "empty");
    return iconUrl(it.target ?? it.path ?? "", 64);
  }

  function insert(item: DockItem) {
    // New items go before the separator/trash group at the end.
    const items = d.dock.items;
    let at = items.length;
    while (at > 0 && (items[at - 1].type === "trash" || items[at - 1].type === "separator" || items[at - 1].type === "folder")) at--;
    items.splice(at, 0, item);
  }

  async function addFolder() {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p) d.dock.items.splice(d.dock.items.findIndex((i) => i.type === "trash") >>> 0, 0, { id: newId("folder"), label: stem(p), type: "folder", path: p });
  }

  async function addStack() {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p) d.dock.items.splice(d.dock.items.findIndex((i) => i.type === "trash") >>> 0, 0, { id: newId("stack"), label: stem(p), type: "stack", path: p });
  }

  async function pickPack() {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p) d.dock.iconPack = p;
  }

  function saveProfile() {
    const name = `Layout ${d.dock.profiles.length + 1}`;
    d.dock.profiles = [...d.dock.profiles, { name, items: JSON.parse(JSON.stringify(d.dock.items)) }];
  }

  async function addFile() {
    const p = await call<string | null>("pick_path", { kind: "app" });
    if (p) insert({ id: newId("app"), label: stem(p), type: "app", target: p, args: "" });
  }

  async function customIcon(it: DockItem) {
    const p = await call<string | null>("pick_path", { kind: "icon" });
    if (p) it.customIcon = p;
  }

  function move(i: number, to: number) {
    const items = d.dock.items;
    if (to < 0 || to >= items.length) return;
    const [x] = items.splice(i, 1);
    items.splice(to, 0, x);
  }

  const KIND: Record<string, string> = { app: "App", folder: "Folder", separator: "Separator", trash: "Recycle Bin", launcher: "Opens Spotlight" };
</script>

<Preview {d} focus="dock" height={170} />

<Group>
  <Row label="Dock" desc="Magnifying app dock with running indicators. Files dropped on it are added.">
    <Toggle bind:value={d.dock.enabled} />
  </Row>
</Group>

<Group title="Size and position">
  <Row label="Icon size" disabled={!d.dock.enabled}>
    <Slider bind:value={d.dock.iconSize} min={32} max={96} step={2} format={(v) => `${v} px`} />
  </Row>
  <Row label="Magnification" disabled={!d.dock.enabled}>
    <Toggle bind:value={d.dock.magnification} />
  </Row>
  <Row label="Magnification amount" disabled={!d.dock.enabled || !d.dock.magnification}>
    <Slider bind:value={d.dock.magnifyScale} min={1.1} max={2.2} step={0.05} format={(v) => `${v.toFixed(2)}×`} />
  </Row>
  <Row label="Magnification width" desc="How many neighbouring icons grow with the one under the pointer." disabled={!d.dock.enabled || !d.dock.magnification}>
    <Slider bind:value={d.dock.magnifyRange} min={1} max={5} step={0.1} format={(v) => `${v.toFixed(1)} icons`} />
  </Row>
  <Row label="Position on screen" disabled={!d.dock.enabled}>
    <Seg bind:value={d.dock.position} options={[{ value: "left", label: "Left" }, { value: "bottom", label: "Bottom" }, { value: "right", label: "Right" }]} />
  </Row>
  <Row label="Distance from edge" disabled={!d.dock.enabled}>
    <Slider bind:value={d.dock.margin} min={0} max={40} step={1} format={(v) => `${v} px`} />
  </Row>
  <Row label="Display" disabled={!d.dock.enabled}>
    <MonitorSelect bind:value={d.dock.monitor} {rt} />
  </Row>
</Group>

<Group title="Look">
  <Row label="Style" disabled={!d.dock.enabled}>
    <select bind:value={d.dock.theme}>
      <option value="glass">Liquid Glass</option>
      <option value="clear">Clear</option>
      <option value="dark">Dark</option>
      <option value="light">Light</option>
      <option value="graphite">Graphite</option>
    </select>
  </Row>
  <Row label="Opacity" disabled={!d.dock.enabled}>
    <Slider bind:value={d.dock.opacity} />
  </Row>
  <Row label="Launch animation" disabled={!d.dock.enabled}>
    <Seg bind:value={d.dock.launchAnimation} options={[{ value: "bounce", label: "Bounce" }, { value: "pulse", label: "Pulse" }, { value: "none", label: "None" }]} />
  </Row>
  <Row label="Show labels on hover" disabled={!d.dock.enabled}>
    <Toggle bind:value={d.dock.labels} />
  </Row>
  <Row label="Show indicators for open apps" disabled={!d.dock.enabled}>
    <Toggle bind:value={d.dock.showIndicators} />
  </Row>
  <Row label="Show open apps that are not in the Dock" disabled={!d.dock.enabled}>
    <Toggle bind:value={d.dock.showRunning} />
  </Row>
  <Row label="Icon pack" desc={d.dock.iconPack || "A folder of PNG or ICO files named after apps (chrome.png, spotify.ico) replaces their icons."} disabled={!d.dock.enabled}>
    {#if d.dock.iconPack}<button class="btn ghost" onclick={() => (d.dock.iconPack = "")}>Remove</button>{/if}
    <button class="btn" onclick={pickPack}>Choose…</button>
  </Row>
</Group>

<Group
  title="Hiding"
  note="Glasswork turns on the taskbar's own auto-hide setting (recorded first) and hides the taskbar while the Dock runs. Both come back when you turn this off or quit; after a crash, the next start restores them, and signing out or restarting Explorer also shows the taskbar again."
>
  <Row label="Automatically hide and show the Dock" disabled={!d.dock.enabled}>
    <Toggle bind:value={d.dock.autohide} />
  </Row>
  <Row
    label="Smart hide"
    desc="Hide the Dock only while the window in front overlaps it; touch the screen edge to bring it back."
    disabled={!d.dock.enabled || d.dock.autohide}
  >
    <Toggle bind:value={d.dock.smartHide} />
  </Row>
  <Row label="Show delay" disabled={!d.dock.enabled || (!d.dock.autohide && !d.dock.smartHide)}>
    <Slider bind:value={d.dock.autohideDelayMs} min={0} max={1000} step={50} format={(v) => `${v} ms`} />
  </Row>
  <Row label="Hide the Windows taskbar" desc="The Dock takes its place at the bottom of the screen.">
    <Toggle bind:value={d.dock.hideTaskbar} />
  </Row>
</Group>

<Group title="Layouts" note="Save the Dock's items as a layout and switch between layouts (for work, games, and so on).">
  {#each d.dock.profiles as p, i (i)}
    <Row label={p.name} desc="{p.items.filter((x) => x.type !== 'separator').length} items">
      <button class="btn" onclick={() => (d.dock.items = JSON.parse(JSON.stringify(p.items)))}>Use</button>
      <button class="btn ghost danger" onclick={() => (d.dock.profiles = d.dock.profiles.filter((_, j) => j !== i))}>Delete</button>
    </Row>
  {/each}
  <Row label="Save the current items as a layout"><button class="btn" onclick={saveProfile}>Save</button></Row>
</Group>

<Group title="Items" note="Drag to reorder. You can also drag apps and files onto the Dock itself, or drag an icon out of the Dock to remove it.">
  <ul class="items">
    {#each d.dock.items as it, i (it.id)}
      <li
        draggable="true"
        class:dragging={dragFrom === i}
        ondragstart={() => (dragFrom = i)}
        ondragend={() => (dragFrom = null)}
        ondragover={(e) => {
          e.preventDefault();
          if (dragFrom !== null && dragFrom !== i) {
            move(dragFrom, i);
            dragFrom = i;
          }
        }}
      >
        <span class="grip"><Icon name="grip" size={14} /></span>
        {#if it.type === "separator"}
          <span class="sepline"></span>
          <span class="kind">Separator</span>
        {:else}
          {#if it.type === "launcher"}
            <span class="lic"><Icon name="launcher" size={16} /></span>
          {:else}
            <img src={iconFor(it)} alt="" />
          {/if}
          <input class="field name" bind:value={it.label} />
          <span class="kind" title={it.target ?? it.path ?? ""}>{KIND[it.type]}</span>
          {#if it.type === "app" || it.type === "folder"}
            <button class="icon-btn" title="Custom icon" onclick={() => customIcon(it)}><Icon name="image" size={14} /></button>
            {#if it.customIcon}
              <button class="icon-btn" title="Reset icon" onclick={() => (it.customIcon = null)}><Icon name="refresh" size={14} /></button>
            {/if}
          {/if}
        {/if}
        <button class="icon-btn" title="Remove" onclick={() => d.dock.items.splice(i, 1)}><Icon name="minus" size={14} /></button>
      </li>
    {/each}
  </ul>
  <div class="add">
    <button class="btn" onclick={() => (picking = true)}><Icon name="plus" size={13} /> App…</button>
    <button class="btn" onclick={addFile}><Icon name="plus" size={13} /> File or Shortcut…</button>
    <button class="btn" onclick={addFolder}><Icon name="folder" size={13} /> Folder…</button>
    <button class="btn" onclick={addStack}><Icon name="download" size={13} /> Stack…</button>
    <button class="btn" onclick={() => insert({ id: newId("sep"), label: "", type: "separator" })}>Separator</button>
    {#if !d.dock.items.some((i) => i.type === "trash")}
      <button class="btn" onclick={() => d.dock.items.push({ id: "trash", label: "Recycle Bin", type: "trash" })}>Recycle Bin</button>
    {/if}
    {#if !d.dock.items.some((i) => i.type === "launcher")}
      <button class="btn" onclick={() => d.dock.items.unshift({ id: "launcher", label: "Spotlight", type: "launcher" })}>Spotlight button</button>
    {/if}
  </div>
</Group>

{#if picking}
  <AppPicker
    onpick={(a) => {
      insert({ id: newId("app"), label: a.name, type: "app", target: a.target, args: "" });
      picking = false;
    }}
    onclose={() => (picking = false)}
  />
{/if}

<style>
  .items {
    list-style: none;
    margin: 0;
    padding: 4px 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 12px;
  }
  li + li {
    border-top: 1px solid var(--sep);
  }
  li.dragging {
    opacity: 0.4;
  }
  .grip {
    color: var(--text-3);
    cursor: grab;
  }
  li img,
  .lic {
    width: 26px;
    height: 26px;
    flex: none;
  }
  .lic {
    display: grid;
    place-items: center;
    border-radius: 7px;
    background: linear-gradient(#5e5ce6, #0a84ff);
    color: #fff;
  }
  .name {
    flex: 1;
    min-width: 0;
    height: 26px;
  }
  .kind {
    width: 110px;
    font-size: 11.5px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sepline {
    flex: 1;
    height: 1px;
    margin-left: 36px;
    background: var(--stroke-2);
  }
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 10px 12px;
    border-top: 1px solid var(--sep);
  }
  .add .btn {
    display: flex;
    align-items: center;
    gap: 5px;
  }
</style>
