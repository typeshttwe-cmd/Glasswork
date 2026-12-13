<script lang="ts">
  import { call, type Settings, type WidgetInstance } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Slider from "../ui/Slider.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import MonitorSelect from "../ui/MonitorSelect.svelte";

  let { d = $bindable(), rt, notify }: { d: Settings; rt: any; notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();

  const KINDS = [
    { kind: "clock", name: "Clock", icon: "clock", desc: "Analog or digital" },
    { kind: "calendar", name: "Calendar", icon: "calendar", desc: "Month at a glance" },
    { kind: "weather", name: "Weather", icon: "cloud-sun", desc: "Open-Meteo forecast" },
    { kind: "system", name: "System", icon: "gauge", desc: "CPU, GPU, memory, disk" },
    { kind: "cpu", name: "CPU", icon: "cpu", desc: "Load with history" },
    { kind: "gpu", name: "GPU", icon: "gpu", desc: "3D engine load and VRAM" },
    { kind: "memory", name: "Memory", icon: "memory", desc: "RAM in use" },
    { kind: "network", name: "Network", icon: "wifi", desc: "Live throughput" },
    { kind: "media", name: "Now Playing", icon: "music", desc: "Any media app" },
    { kind: "battery", name: "Battery", icon: "battery", desc: "Charge and time left" },
    { kind: "notes", name: "Notes", icon: "note", desc: "Sticky note" },
    { kind: "todo", name: "Reminders", icon: "list", desc: "Simple to-do list" },
    { kind: "disk", name: "Storage", icon: "hdd", desc: "Free space on every drive" },
    { kind: "sysinfo", name: "About This PC", icon: "monitor", desc: "Windows, processor, graphics" },
    { kind: "custom", name: "Shortcuts", icon: "star", desc: "Apps, folders and links" },
  ];
  const nameOf = (k: string) => KINDS.find((x) => x.kind === k)?.name ?? k;

  // Widget instances are edited live (they are also moved on the desktop), so
  // these act immediately instead of through the draft.
  const add = (kind: string) => call("widget_add", { kind }).then(() => notify(`${nameOf(kind)} added to the desktop`, "ok"));
  const remove = (w: WidgetInstance) => call("widget_remove", { id: w.id });
  const reset = () => call("widgets_reset_layout").then(() => notify("Widget layout reset", "ok"));

  // Weather location search.
  let city = $state("");
  let results = $state<any[]>([]);
  let searching = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  function searchCity() {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      if (city.trim().length < 2) return (results = []);
      searching = true;
      try {
        results = await call<any[]>("weather_geocode", { name: city });
      } catch (e) {
        notify(String(e), "error");
      } finally {
        searching = false;
      }
    }, 300);
  }
  function choose(r: any) {
    d.weather.city = r.name;
    d.weather.latitude = r.latitude;
    d.weather.longitude = r.longitude;
    results = [];
    city = "";
  }

  // Shortcuts widget editor (immediate, per instance).
  const customs = $derived(d.widgets.items.filter((w) => w.kind === "custom"));
  function saveCustom(w: WidgetInstance, patch: any) {
    call("widget_config", { id: w.id, config: { ...(w.config ?? {}), ...patch } });
  }
  async function addLink(w: WidgetInstance, kind: "app" | "folder" | "url") {
    let target: string | null = null;
    if (kind === "url") target = "https://";
    else target = await call<string | null>("pick_path", { kind: kind === "folder" ? "folder" : "app" });
    if (!target) return;
    const label = kind === "url" ? "Website" : (target.split(/[\\/]/).pop() ?? target).replace(/\.(lnk|exe|url)$/i, "");
    saveCustom(w, { links: [...(w.config?.links ?? []), { label, target }] });
  }
</script>

<Group>
  <Row label="Desktop widgets" desc="Widgets sit on the desktop, under your windows. Drag to move, drag the corner to resize, right-click for options.">
    <Toggle bind:value={d.widgets.enabled} />
  </Row>
  <Row label="Lock widgets in place" disabled={!d.widgets.enabled}><Toggle bind:value={d.widgets.locked} /></Row>
  <Row label="Snap to grid" disabled={!d.widgets.enabled}><Toggle bind:value={d.widgets.snapToGrid} /></Row>
  <Row label="Display" disabled={!d.widgets.enabled}><MonitorSelect bind:value={d.widgets.monitor} {rt} /></Row>
</Group>

<Group title="Add a widget">
  <div class="gallery">
    {#each KINDS as k}
      <button class="kind" onclick={() => add(k.kind)}>
        <span class="ki"><Icon name={k.icon} size={20} /></span>
        <b>{k.name}</b>
        <small>{k.desc}</small>
      </button>
    {/each}
  </div>
</Group>

<Group title="Layouts" note="A layout remembers which widgets are on the desktop and where. Switch layouts for work, gaming or a clean desk.">
  {#each d.widgets.profiles as p, i (i)}
    <Row label={p.name} desc="{p.items.length} widget{p.items.length === 1 ? '' : 's'}">
      <button class="btn" onclick={() => (d.widgets.items = JSON.parse(JSON.stringify(p.items)))}>Use</button>
      <button class="btn ghost danger" onclick={() => (d.widgets.profiles = d.widgets.profiles.filter((_, j) => j !== i))}>Delete</button>
    </Row>
  {/each}
  <Row label="Save the current widgets as a layout">
    <button class="btn" onclick={() => (d.widgets.profiles = [...d.widgets.profiles, { name: `Desktop ${d.widgets.profiles.length + 1}`, items: JSON.parse(JSON.stringify(d.widgets.items)) }])}>Save</button>
  </Row>
  <Row label="Card opacity" desc="How much glass the widget cards carry (separate from panels).">
    <Slider bind:value={d.widgets.opacity} />
  </Row>
</Group>

<Group title="On the desktop">
  {#each d.widgets.items as w (w.id)}
    <Row label={nameOf(w.kind)} desc={`${Math.round(w.w)} × ${Math.round(w.h)} at ${Math.round(w.x)}, ${Math.round(w.y)}`}>
      <button class="btn ghost" onclick={() => remove(w)}>Remove</button>
    </Row>
  {:else}
    <Row label="No widgets" desc="Add one from the gallery above." />
  {/each}
  <Row label="Reset layout" desc="Restores the default set of widgets and positions.">
    <button class="btn" onclick={reset}>Reset…</button>
  </Row>
</Group>

<Group title="Weather" note="Forecasts come from Open-Meteo (no account or API key). Only the chosen coordinates are sent.">
  <Row label="Location" desc={d.weather.city ? `${d.weather.city} (${d.weather.latitude?.toFixed(2)}, ${d.weather.longitude?.toFixed(2)})` : "Not set"} stack>
    <div class="citysearch">
      <input class="field" placeholder="Search for a city" bind:value={city} oninput={searchCity} />
      {#if searching}<span class="tertiary">Searching…</span>{/if}
    </div>
    {#if results.length}
      <div class="results">
        {#each results as r}
          <button onclick={() => choose(r)}>
            <b>{r.name}</b> <span class="secondary">{[r.region, r.country].filter(Boolean).join(", ")}</span>
          </button>
        {/each}
      </div>
    {/if}
  </Row>
  <Row label="Use Fahrenheit"><Toggle bind:value={d.weather.fahrenheit} /></Row>
</Group>

{#each customs as w, n (w.id)}
  <Group title={`Shortcuts widget ${customs.length > 1 ? n + 1 : ""}`} note="Changes to this widget apply immediately.">
    <Row label="Title" stack>
      <input class="field" value={w.config?.title ?? ""} placeholder="Shortcuts" onchange={(e) => saveCustom(w, { title: (e.currentTarget as HTMLInputElement).value })} />
    </Row>
    <Row label="Text" stack>
      <textarea class="field" rows="2" value={w.config?.text ?? ""} onchange={(e) => saveCustom(w, { text: (e.currentTarget as HTMLTextAreaElement).value })}></textarea>
    </Row>
    {#each w.config?.links ?? [] as l, i}
      <Row label="" stack>
        <div class="link">
          <input class="field" value={l.label} onchange={(e) => saveCustom(w, { links: w.config.links.map((x: any, j: number) => (j === i ? { ...x, label: (e.currentTarget as HTMLInputElement).value } : x)) })} />
          <input class="field grow" value={l.target} onchange={(e) => saveCustom(w, { links: w.config.links.map((x: any, j: number) => (j === i ? { ...x, target: (e.currentTarget as HTMLInputElement).value } : x)) })} />
          <button class="icon-btn" title="Remove" onclick={() => saveCustom(w, { links: w.config.links.filter((_: any, j: number) => j !== i) })}><Icon name="minus" size={14} /></button>
        </div>
      </Row>
    {/each}
    <Row label="Add shortcut">
      <button class="btn" onclick={() => addLink(w, "app")}>App or File…</button>
      <button class="btn" onclick={() => addLink(w, "folder")}>Folder…</button>
      <button class="btn" onclick={() => addLink(w, "url")}>Website</button>
    </Row>
  </Group>
{/each}

<style>
  .gallery {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
    padding: 10px;
  }
  .kind {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 10px 12px;
    border: 0;
    border-radius: 10px;
    background: var(--fill);
    color: var(--text);
    text-align: left;
    transition: transform 0.15s var(--ease), background 0.15s;
  }
  .kind:hover {
    background: var(--fill-2);
    transform: translateY(-1px);
  }
  .ki {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    margin-bottom: 4px;
    border-radius: 9px;
    background: var(--accent);
    color: #fff;
  }
  .kind b {
    font-size: 12.5px;
  }
  .kind small {
    font-size: 11px;
    color: var(--text-2);
  }
  .citysearch {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .citysearch input {
    flex: 1;
  }
  .results {
    display: flex;
    flex-direction: column;
    border-radius: 8px;
    background: var(--fill);
    overflow: hidden;
  }
  .results button {
    border: 0;
    background: transparent;
    color: var(--text);
    text-align: left;
    padding: 7px 10px;
    font-size: 12.5px;
  }
  .results button:hover {
    background: var(--accent);
    color: #fff;
  }
  .results button:hover .secondary {
    color: rgb(255 255 255 / 0.8);
  }
  .link {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .link input:first-child {
    width: 140px;
  }
  .grow {
    flex: 1;
  }
  textarea.field {
    resize: vertical;
    font: inherit;
  }
</style>
