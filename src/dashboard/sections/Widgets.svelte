<script lang="ts">
  import { call, type Settings, type WidgetInstance, type StudioEntry } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Slider from "../ui/Slider.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import MonitorSelect from "../ui/MonitorSelect.svelte";
  import WidgetPreview from "../../widgets/WidgetPreview.svelte";
  import Inspector from "../../widgets/Inspector.svelte";
  import StudioView from "../../widgets/StudioView.svelte";
  import { WIDGETS, CATEGORIES, SIZES, SIZE_LABEL, ACCESS_LABEL, defOf, sizeFor, type WidgetDef, type SizeKey } from "../../widgets/registry";
  import { studio } from "../../widgets/shared.svelte";

  let { d = $bindable(), rt, notify }: { d: Settings; rt: any; notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();

  const nameOf = (k: string) => defOf(k)?.name ?? k;
  type Tab = "all" | "favorites" | "recent" | "installed" | "custom" | (typeof CATEGORIES)[number]["id"];
  let tab = $state<Tab>("all");
  let query = $state("");
  let picked = $state<WidgetDef | null>(null);
  let pickedCustom = $state<StudioEntry | null>(null);
  let size = $state<SizeKey>("m");
  let editing = $state<string | null>(null);
  let review = $state<{ widget: any; permissions: string[] } | null>(null);
  $effect(() => studio.use());

  // Live settings: widget instances are edited immediately, not via the draft.
  const ws = $derived(live.settings?.widgets);
  const favorites = $derived(ws?.favorites ?? []);
  const recent = $derived(ws?.recent ?? []);
  const gallery = $derived(WIDGETS.filter((w) => w.categories.length));
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = gallery;
    if (tab === "favorites") list = gallery.filter((w) => favorites.includes(w.id));
    else if (tab === "recent") list = recent.map((k) => gallery.find((w) => w.id === k || w.kind === k)).filter((w): w is WidgetDef => !!w);
    else if (tab !== "all" && tab !== "installed" && tab !== "custom") list = gallery.filter((w) => w.categories.includes(tab as any));
    if (q) list = list.filter((w) => `${w.name} ${w.desc} ${w.categories.join(" ")} ${w.kind}`.toLowerCase().includes(q));
    return list;
  });
  const counts = $derived(Object.fromEntries(CATEGORIES.map((c) => [c.id, gallery.filter((w) => w.categories.includes(c.id)).length])));

  function open(w: WidgetDef) {
    picked = w;
    pickedCustom = null;
    size = w.size;
  }
  async function add(w: WidgetDef, k: SizeKey = size) {
    const [width, height] = sizeFor(w, k);
    const x = Math.round(innerWidth > 0 ? 420 + Math.random() * 200 : 460);
    await call("widget_add", { kind: w.kind, w: width, h: height, config: w.preset ?? null, x, y: 140 + Math.round(Math.random() * 120) });
    notify(`${w.name} added to the desktop`, "ok");
    picked = null;
  }
  async function addCustom(e: StudioEntry) {
    await call("widget_add", { kind: "studio", w: e.widget.width, h: e.widget.height, config: { id: e.widget.id } });
    notify(`${e.widget.name} added to the desktop`, "ok");
    pickedCustom = null;
  }
  const fav = (w: WidgetDef) => call("widget_favorite", { kind: w.id, on: !favorites.includes(w.id) });
  const remove = (w: WidgetInstance) => call("widget_remove", { id: w.id });
  const reset = () => call("widgets_reset_layout").then(() => notify("Widget layout reset", "ok"));
  async function installFile() {
    try {
      review = await call<any>("studio_open_file");
    } catch (e) {
      notify(String(e), "error");
    }
  }
  async function confirmInstall() {
    if (!review) return;
    try {
      const w = await call<any>("studio_save", { widget: review.widget });
      notify(`Installed “${w.name}”`, "ok");
      review = null;
      tab = "custom";
      studio.load();
    } catch (e) {
      notify(String(e), "error");
    }
  }
  const PERM: Record<string, string> = { system: "System sensors", music: "Now playing and album art", battery: "Battery", weather: "Weather for your city" };
  const goStudio = (id?: string) => {
    if (id) sessionStorage.setItem("gw-studio-open", id);
    window.dispatchEvent(new CustomEvent("gw-section", { detail: "studio" }));
  };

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
  const customs = $derived((ws?.items ?? []).flatMap((w) => [w, ...(w.stack ?? [])]).filter((w) => w.kind === "custom"));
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
  const findInst = (id: string) => (ws?.items ?? []).flatMap((w) => [w, ...(w.stack ?? [])]).find((w) => w.id === id);
</script>

<Group>
  <Row label="Desktop widgets" desc="Drag to move, drag the corner to resize, drop one widget on another to stack them, right-click to edit.">
    <Toggle bind:value={d.widgets.enabled} />
  </Row>
  <Row label="Lock widgets in place" disabled={!d.widgets.enabled}><Toggle bind:value={d.widgets.locked} /></Row>
  <Row label="Snap to grid" disabled={!d.widgets.enabled}><Toggle bind:value={d.widgets.snapToGrid} /></Row>
  <Row label="Display" disabled={!d.widgets.enabled}><MonitorSelect bind:value={d.widgets.monitor} {rt} /></Row>
  <Row label="Glass" desc="Default amount of glass on widget cards. Each widget can override it."><Slider bind:value={d.widgets.opacity} /></Row>
</Group>

<div class="gal">
  <div class="top">
    <div class="search"><Icon name="search" size={14} /><input placeholder="Search {gallery.length} widgets" bind:value={query} /></div>
  </div>
  <div class="tabs">
    <button class:on={tab === "all"} onclick={() => (tab = "all")}><Icon name="grid" size={13} />All</button>
    <button class:on={tab === "favorites"} onclick={() => (tab = "favorites")}><Icon name="star" size={13} />Favorites</button>
    <button class:on={tab === "recent"} onclick={() => (tab = "recent")}><Icon name="clock" size={13} />Recent</button>
    <button class:on={tab === "installed"} onclick={() => (tab = "installed")}><Icon name="monitor" size={13} />On Desktop <small>{ws?.items.length ?? 0}</small></button>
    <button class:on={tab === "custom"} onclick={() => (tab = "custom")}><Icon name="puzzle" size={13} />Custom &amp; Shared</button>
    <span class="sep"></span>
    {#each CATEGORIES as c}
      <button class:on={tab === c.id} onclick={() => (tab = c.id)}><Icon name={c.icon} size={13} />{c.name} <small>{counts[c.id]}</small></button>
    {/each}
  </div>

  {#if tab === "installed"}
    <div class="installed">
      {#each ws?.items ?? [] as w (w.id)}
        <div class="inst" class:hidden={w.hidden}>
          <WidgetPreview kind={w.active ? (w.stack?.[w.active - 1]?.kind ?? w.kind) : w.kind} config={w.active ? w.stack?.[w.active - 1]?.config : w.config} w={w.w} h={w.h} maxW={120} maxH={70} style={w.style} />
          <div class="meta">
            <b>{[w, ...(w.stack ?? [])].map((m) => nameOf(m.kind)).join(" · ")}</b>
            <span>{w.stack?.length ? `Stack of ${w.stack.length + 1} · ` : ""}{Math.round(w.w)} × {Math.round(w.h)}{w.hidden ? " · Hidden" : ""}</span>
          </div>
          <button class="btn ghost" onclick={() => call("widget_hidden", { id: w.id, hidden: !w.hidden })}>{w.hidden ? "Show" : "Hide"}</button>
          <button class="btn ghost" onclick={() => (editing = w.active ? (w.stack?.[w.active - 1]?.id ?? w.id) : w.id)}>Edit</button>
          {#each w.stack ?? [] as m}
            <button class="btn ghost" title="Take {nameOf(m.kind)} out of the stack" onclick={() => call("widget_unstack", { id: w.id, member: m.id })}>Unstack {nameOf(m.kind)}</button>
          {/each}
          <button class="icon-btn" title="Remove" onclick={() => remove(w)}><Icon name="trash" size={14} /></button>
        </div>
      {:else}
        <p class="empty">No widgets on the desktop yet. Pick one from the gallery.</p>
      {/each}
      <div class="instfoot"><button class="btn" onclick={reset}>Reset to Default Layout…</button></div>
    </div>
  {:else if tab === "custom"}
    <div class="customhead">
      <p>Widgets you design in the <button class="link" onclick={() => goStudio()}>Widget Studio</button>, and widgets other people share as <code>.gwidget</code> files. Shared widgets are checked before they're installed: they can only show data, never run code, and you see exactly what they read.</p>
      <div class="btns">
        <button class="btn primary" onclick={() => goStudio("new")}><Icon name="plus" size={13} /> New Widget</button>
        <button class="btn" onclick={installFile}><Icon name="download" size={13} /> Install from File…</button>
      </div>
    </div>
    <div class="grid">
      {#each studio.list as e (e.widget.id)}
        <button class="card" onclick={() => ((pickedCustom = e), (picked = null))}>
          <div class="prev">
            <div class="studioprev glass" style="width:{e.widget.width}px;height:{e.widget.height}px;transform:scale({Math.min(1, 200 / e.widget.width, 120 / e.widget.height)})">
              <StudioView def={e.widget} width={e.widget.width} height={e.widget.height} />
            </div>
          </div>
          <b>{e.widget.name}</b>
          <small>{e.builtin ? "Example" : e.widget.community ? `Shared · ${e.widget.author || "Unknown author"}` : "Yours"}{e.permissions.length ? ` · ${e.permissions.join(", ")}` : ""}</small>
        </button>
      {/each}
    </div>
  {:else}
    <div class="grid">
      {#each shown as w (w.id)}
        <div class="card" role="button" tabindex="0" onclick={() => open(w)} onkeydown={(e) => e.key === "Enter" && open(w)}>
          <div class="prev">
            <WidgetPreview kind={w.kind} config={w.preset ?? {}} w={sizeFor(w, w.size)[0]} h={sizeFor(w, w.size)[1]} maxW={200} maxH={120} />
          </div>
          <div class="cap">
            <div><b>{w.name}</b><small>{w.desc}</small></div>
            <button class="star" class:on={favorites.includes(w.id)} onclick={(e) => { e.stopPropagation(); fav(w); }} aria-label="Favorite"><Icon name="star" size={14} /></button>
          </div>
        </div>
      {:else}
        <p class="empty">{tab === "favorites" ? "Star widgets to keep them here." : tab === "recent" ? "Widgets you add appear here." : "No widgets match your search."}</p>
      {/each}
    </div>
  {/if}
</div>

{#if picked}
  {@const p = picked}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="sheetbg" onclick={() => (picked = null)}>
    <div class="sheet glass" onclick={(e) => e.stopPropagation()}>
      <div class="stage">
        {#key size}
          <WidgetPreview kind={p.kind} config={p.preset ?? {}} w={sizeFor(p, size)[0]} h={sizeFor(p, size)[1]} maxW={560} maxH={300} />
        {/key}
      </div>
      <div class="info">
        <div class="ttl"><b>{p.name}</b><span>{p.categories.map((c) => CATEGORIES.find((x) => x.id === c)?.name).join(" · ")}</span></div>
        <p>{p.desc}</p>
        {#if p.access?.length}<p class="small"><b>Uses:</b> {p.access.map((a) => ACCESS_LABEL[a]).join(", ")}</p>{/if}
        {#if p.limits}<p class="small note">{p.limits}</p>{/if}
      </div>
      <div class="sizes">
        {#each p.sizes as k}
          <button class:on={size === k} onclick={() => (size = k)}><span class="glyph" style="width:{SIZES[k][0] / 20}px;height:{SIZES[k][1] / 20}px"></span>{SIZE_LABEL[k]}</button>
        {/each}
      </div>
      <div class="acts">
        <button class="btn ghost" onclick={() => fav(p)}><Icon name="star" size={13} /> {favorites.includes(p.id) ? "Unfavorite" : "Favorite"}</button>
        <span class="sp"></span>
        <button class="btn" onclick={() => (picked = null)}>Cancel</button>
        <button class="btn primary" onclick={() => add(p)}><Icon name="plus" size={13} /> Add Widget</button>
      </div>
    </div>
  </div>
{/if}

{#if pickedCustom}
  {@const e = pickedCustom}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="sheetbg" onclick={() => (pickedCustom = null)}>
    <div class="sheet glass" onclick={(ev) => ev.stopPropagation()}>
      <div class="stage">
        <div class="studioprev glass" style="position:relative;width:{e.widget.width}px;height:{e.widget.height}px">
          <StudioView def={e.widget} width={e.widget.width} height={e.widget.height} />
        </div>
      </div>
      <div class="info">
        <div class="ttl"><b>{e.widget.name}</b><span>{e.widget.author ? `by ${e.widget.author}` : ""} {e.widget.version ? `· ${e.widget.version}` : ""}</span></div>
        {#if e.widget.description}<p>{e.widget.description}</p>{/if}
        <p class="small"><b>Uses:</b> {e.permissions.length ? e.permissions.map((p) => PERM[p] ?? p).join(", ") : "Nothing (time and text only)"}</p>
      </div>
      <div class="acts">
        <button class="btn ghost" onclick={() => { goStudio(e.widget.id); pickedCustom = null; }}><Icon name="sliders" size={13} /> {e.builtin || e.widget.community ? "Customize a Copy" : "Edit in Studio"}</button>
        <span class="sp"></span>
        <button class="btn" onclick={() => (pickedCustom = null)}>Cancel</button>
        <button class="btn primary" onclick={() => addCustom(e)}><Icon name="plus" size={13} /> Add Widget</button>
      </div>
    </div>
  </div>
{/if}

{#if review}
  <div class="sheetbg">
    <div class="sheet glass">
      <div class="stage">
        <div class="studioprev glass" style="position:relative;width:{review.widget.width}px;height:{review.widget.height}px">
          <StudioView def={review.widget} width={review.widget.width} height={review.widget.height} />
        </div>
      </div>
      <div class="info">
        <div class="ttl"><b>Install “{review.widget.name}”?</b><span>{review.widget.author ? `by ${review.widget.author}` : "Unknown author"}</span></div>
        <p class="small">This widget was checked: it contains only layout and data bindings, no code.</p>
        <p class="small"><b>It will show:</b> {review.permissions.length ? review.permissions.map((p) => PERM[p] ?? p).join(", ") : "only time and its own text"}</p>
      </div>
      <div class="acts">
        <span class="sp"></span>
        <button class="btn" onclick={() => (review = null)}>Cancel</button>
        <button class="btn primary" onclick={confirmInstall}>Install</button>
      </div>
    </div>
  </div>
{/if}

{#if editing}
  {@const inst = findInst(editing)}
  {#if inst}
    {@const top = (ws?.items ?? []).find((t) => t.id === inst.id || t.stack?.some((m) => m.id === inst.id))}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="sheetbg" onclick={() => (editing = null)}>
      <div class="sheet glass narrow" onclick={(e) => e.stopPropagation()}>
        <Inspector w={inst} box={top ? { id: top.id, x: top.x, y: top.y, w: top.w, h: top.h } : undefined} onclose={() => (editing = null)} />
      </div>
    </div>
  {/if}
{/if}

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
  .gal {
    margin-bottom: 22px;
  }
  .top {
    display: flex;
    gap: 10px;
    margin-bottom: 10px;
  }
  .search {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    height: 34px;
    border-radius: 10px;
    background: var(--fill);
    color: var(--text-2);
  }
  .search input {
    flex: 1;
    border: none;
    background: none;
    outline: none;
    color: var(--text);
    font: 13px var(--font);
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 14px;
  }
  .tabs button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid var(--stroke);
    background: var(--fill);
    color: var(--text-2);
    font: 500 12px var(--font);
    cursor: pointer;
  }
  .tabs button.on {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .tabs small {
    opacity: 0.7;
    font-size: 10.5px;
  }
  .sep {
    width: 1px;
    background: var(--sep);
    margin: 4px 2px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 14px;
    border: 1px solid var(--stroke);
    background: var(--fill);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    font: inherit;
    transition:
      transform 0.18s var(--ease),
      background 0.18s;
  }
  .card:hover {
    background: var(--fill-2);
    transform: translateY(-2px);
  }
  .prev {
    height: 130px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    overflow: hidden;
    background:
      radial-gradient(120% 120% at 0% 0%, rgb(10 132 255 / 0.28), transparent 60%),
      radial-gradient(120% 120% at 100% 100%, rgb(191 90 242 / 0.28), transparent 60%),
      rgb(20 20 28 / 0.6);
  }
  .studioprev {
    position: relative;
    transform-origin: center;
    flex: none;
    overflow: hidden;
    --glass-a: 0.5;
  }
  .prev .studioprev {
    position: absolute;
  }
  .prev {
    position: relative;
  }
  .cap {
    display: flex;
    gap: 6px;
    align-items: flex-start;
  }
  .cap > div {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .card b {
    font-size: 13px;
  }
  .card small {
    font-size: 11.5px;
    color: var(--text-2);
    line-height: 1.3;
  }
  .star {
    border: none;
    background: none;
    color: var(--text-3);
    cursor: pointer;
    padding: 2px;
  }
  .star.on {
    color: #ffd60a;
  }
  .empty {
    color: var(--text-2);
    font-size: 13px;
    padding: 20px 4px;
  }
  .installed {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .inst {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    border-radius: 12px;
    background: var(--fill);
    flex-wrap: wrap;
  }
  .inst.hidden {
    opacity: 0.6;
  }
  .inst .meta {
    flex: 1;
    min-width: 160px;
    display: flex;
    flex-direction: column;
  }
  .inst .meta b {
    font-size: 13px;
  }
  .inst .meta span {
    font-size: 11.5px;
    color: var(--text-2);
  }
  .instfoot {
    padding-top: 6px;
  }
  .customhead {
    display: flex;
    gap: 16px;
    align-items: center;
    margin-bottom: 14px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .customhead p {
    flex: 1;
    margin: 0;
    line-height: 1.45;
  }
  .btns {
    display: flex;
    gap: 8px;
    flex: none;
  }
  .link {
    border: none;
    background: none;
    color: var(--accent);
    font: inherit;
    padding: 0;
    cursor: pointer;
  }
  .sheetbg {
    position: fixed;
    inset: 0;
    z-index: 80;
    background: rgb(0 0 0 / 0.5);
    backdrop-filter: blur(8px);
    display: grid;
    place-items: center;
    animation: fade-up 0.18s var(--ease-out);
  }
  .sheet {
    width: min(640px, 92vw);
    max-height: 90vh;
    overflow: auto;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    --radius: 18px;
    --glass-a: 0.94;
  }
  .sheet.narrow {
    width: auto;
  }
  .sheet > * {
    position: relative;
    z-index: 3;
  }
  .stage {
    min-height: 200px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    padding: 18px;
    background:
      radial-gradient(120% 120% at 0% 0%, rgb(10 132 255 / 0.3), transparent 60%),
      radial-gradient(120% 120% at 100% 100%, rgb(255 55 95 / 0.25), transparent 60%),
      rgb(18 18 26 / 0.75);
    overflow: hidden;
  }
  .info p {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--text-2);
  }
  .info .small {
    font-size: 12px;
  }
  .info .note {
    color: var(--text-3);
  }
  .ttl {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .ttl b {
    font-size: 17px;
  }
  .ttl span {
    font-size: 12px;
    color: var(--text-2);
  }
  .sizes {
    display: flex;
    gap: 8px;
  }
  .sizes button {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 9px 4px;
    border-radius: 10px;
    border: 1px solid var(--stroke);
    background: var(--fill);
    color: var(--text-2);
    font: 12px var(--font);
    cursor: pointer;
  }
  .sizes button.on {
    border-color: var(--accent);
    color: var(--text);
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .glyph {
    border-radius: 3px;
    border: 1.5px solid currentColor;
  }
  .acts {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .sp {
    flex: 1;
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
