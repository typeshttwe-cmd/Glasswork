<script lang="ts">
  // Widget Studio: design widgets from elements and data bindings. Files are
  // validated by Rust when saved; they never contain code.
  import { onMount } from "svelte";
  import { call, type StudioElement, type StudioWidget, type StudioEntry } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import StudioView from "../../widgets/StudioView.svelte";
  import { studio } from "../../widgets/shared.svelte";

  let { notify }: { notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();

  const blank = (): StudioWidget => ({
    format: 1, id: "", name: "My Widget", description: "", author: "", version: "1.0", width: 356, height: 170,
    background: "", font: "", style: "Glass", elements: [], community: false,
  });
  const ELEMENT: StudioElement = { type: "text", x: 10, y: 10, w: 60, h: 20, text: "", bind: "", color: "", background: "", size: 16, weight: 500, align: "left", shape: "", radius: 8, opacity: 1, animation: "" };
  const TYPES: { type: StudioElement["type"]; label: string; icon: string; make: Partial<StudioElement> }[] = [
    { type: "text", label: "Text", icon: "type", make: { text: "Hello {daypart}", w: 70, h: 18, size: 18, weight: 600 } },
    { type: "value", label: "Value", icon: "gauge", make: { bind: "cpu", w: 30, h: 24, size: 28, weight: 700 } },
    { type: "bar", label: "Bar", icon: "progress", make: { bind: "cpu", w: 60, h: 6, color: "#0a84ff", radius: 4 } },
    { type: "ring", label: "Ring", icon: "target", make: { bind: "memory", w: 26, h: 50, color: "#30d158" } },
    { type: "graph", label: "Graph", icon: "activity", make: { bind: "cpu", w: 60, h: 30, color: "#0a84ff" } },
    { type: "art", label: "Album Art", icon: "disc", make: { w: 30, h: 60, radius: 10 } },
    { type: "image", label: "Image", icon: "image", make: { w: 30, h: 60, radius: 10 } },
    { type: "shape", label: "Shape", icon: "frame", make: { shape: "rect", w: 30, h: 30, color: "#5e5ce6", radius: 10 } },
    { type: "icon", label: "Icon", icon: "star", make: { shape: "star", w: 14, h: 28, color: "#ffd60a" } },
  ];
  const BINDS: [string, string][] = [
    ["", "None"], ["time", "Time"], ["date", "Date"], ["day", "Weekday"], ["cpu", "CPU %"], ["gpu", "GPU %"], ["memory", "Memory %"],
    ["disk", "Disk %"], ["netDown", "Download speed"], ["netUp", "Upload speed"], ["uptime", "Uptime"], ["battery", "Battery %"],
    ["track", "Track"], ["artist", "Artist"], ["progress", "Song progress"], ["temperature", "Temperature"], ["condition", "Weather"],
  ];
  const STYLES = ["Glass", "Minimal", "Dot-matrix", "Terminal", "Music", "Clock", "Game", "Retro"];

  let w = $state<StudioWidget>(blank());
  let builtin = $state(false);
  let sel = $state(-1);
  let canvas: HTMLDivElement | undefined = $state();
  let dirty = $state(false);
  $effect(() => studio.use());
  const el = $derived(sel >= 0 ? w.elements[sel] : null);

  function load(e: StudioEntry | null) {
    if (!e) {
      w = blank();
      builtin = false;
    } else if (e.builtin || e.widget.community) {
      // Examples and shared widgets are edited as your own copy.
      w = { ...structuredClone($state.snapshot(e.widget)), id: "", name: `${e.widget.name} Copy`, community: false };
      builtin = false;
    } else {
      w = structuredClone($state.snapshot(e.widget));
      builtin = false;
    }
    sel = -1;
    dirty = false;
  }
  onMount(() => {
    const want = sessionStorage.getItem("gw-studio-open");
    sessionStorage.removeItem("gw-studio-open");
    if (want && want !== "new") {
      const wait = setInterval(() => {
        const e = studio.list.find((x) => x.widget.id === want);
        if (e) {
          load(e);
          clearInterval(wait);
        }
      }, 100);
      setTimeout(() => clearInterval(wait), 3000);
    }
  });

  function addEl(t: (typeof TYPES)[number]) {
    const n = w.elements.length;
    w.elements = [...w.elements, { ...ELEMENT, ...t.make, type: t.type, x: 8 + (n % 5) * 4, y: 8 + (n % 5) * 6 }];
    sel = w.elements.length - 1;
    dirty = true;
  }
  const patch = (p: Partial<StudioElement>) => {
    if (sel < 0) return;
    w.elements[sel] = { ...w.elements[sel], ...p };
    dirty = true;
  };
  function removeEl() {
    w.elements = w.elements.filter((_, i) => i !== sel);
    sel = -1;
    dirty = true;
  }
  function order(dir: number) {
    const j = sel + dir;
    if (sel < 0 || j < 0 || j >= w.elements.length) return;
    const list = [...w.elements];
    [list[sel], list[j]] = [list[j], list[sel]];
    w.elements = list;
    sel = j;
    dirty = true;
  }
  function dupEl() {
    if (!el) return;
    w.elements = [...w.elements, { ...$state.snapshot(el), x: el.x + 4, y: el.y + 4 }];
    sel = w.elements.length - 1;
    dirty = true;
  }

  // Dragging and resizing elements on the canvas (in percent).
  let drag: { i: number; mode: "move" | "resize"; sx: number; sy: number; o: StudioElement } | null = null;
  function startDrag(e: PointerEvent, i: number, mode: "move" | "resize") {
    drag = { i, mode, sx: e.clientX, sy: e.clientY, o: { ...$state.snapshot(w.elements[i]) } };
    window.addEventListener("pointermove", moveDrag);
    window.addEventListener("pointerup", endDrag, { once: true });
  }
  function moveDrag(e: PointerEvent) {
    if (!drag || !canvas) return;
    const r = canvas.getBoundingClientRect();
    const dx = ((e.clientX - drag.sx) / r.width) * 100;
    const dy = ((e.clientY - drag.sy) / r.height) * 100;
    const snap = (v: number) => (e.shiftKey ? v : Math.round(v * 2) / 2);
    const o = drag.o;
    w.elements[drag.i] =
      drag.mode === "move"
        ? { ...w.elements[drag.i], x: snap(o.x + dx), y: snap(o.y + dy) }
        : { ...w.elements[drag.i], w: Math.max(2, snap(o.w + dx)), h: Math.max(2, snap(o.h + dy)) };
    dirty = true;
  }
  function endDrag() {
    drag = null;
    window.removeEventListener("pointermove", moveDrag);
  }
  function keys(e: KeyboardEvent) {
    if (sel < 0 || (e.target as HTMLElement).closest("input, textarea, select")) return;
    const step = e.shiftKey ? 5 : 0.5;
    if (e.key === "Delete" || e.key === "Backspace") return removeEl();
    const d = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (d) {
      e.preventDefault();
      patch({ x: w.elements[sel].x + d[0], y: w.elements[sel].y + d[1] });
    }
  }

  async function save(): Promise<StudioWidget | null> {
    try {
      const saved = await call<StudioWidget>("studio_save", { widget: $state.snapshot(w) });
      w = saved;
      dirty = false;
      notify(`Saved “${saved.name}”`, "ok");
      studio.load();
      return saved;
    } catch (e) {
      notify(String(e), "error");
      return null;
    }
  }
  async function addToDesktop() {
    const s = dirty || !w.id ? await save() : w;
    if (!s) return;
    await call("widget_add", { kind: "studio", w: s.width, h: s.height, config: { id: s.id } });
    notify(`${s.name} added to the desktop`, "ok");
  }
  async function exportIt() {
    try {
      if (await call<boolean>("studio_export", { widget: $state.snapshot(w) })) notify("Widget file saved. Share it with anyone using Glasswork.", "ok");
    } catch (e) {
      notify(String(e), "error");
    }
  }
  async function del() {
    if (!w.id) return load(null);
    await call("studio_delete", { id: w.id });
    notify(`Deleted “${w.name}”`, "ok");
    load(null);
    studio.load();
  }
  async function pickImage() {
    const p = await call<string | null>("pick_path", { kind: "image" });
    if (p) patch({ shape: p });
  }
  let stageW = $state(400);
  const scale = $derived(Math.min(1.4, (stageW - 40) / w.width, 300 / w.height));
  const bgParts = $derived(w.background.split(",").map((s) => s.trim()).filter(Boolean));
  function setBg(i: number, c: string) {
    const p = [...bgParts];
    p[i] = c;
    w.background = p.filter(Boolean).join(",");
    dirty = true;
  }
</script>

<svelte:window onkeydown={keys} />

<div class="list">
  <button class="new" onclick={() => load(null)}><Icon name="plus" size={13} /> New Widget</button>
  {#each studio.list as e (e.widget.id)}
    <button class="item" class:on={w.id === e.widget.id} onclick={() => load(e)}>
      <b>{e.widget.name}</b><small>{e.builtin ? "Example" : e.widget.community ? "Shared" : "Yours"}</small>
    </button>
  {/each}
</div>

<div class="studio">

  <div class="main">
    <div class="tools">
      {#each TYPES as t}<button onclick={() => addEl(t)} title="Add {t.label}"><Icon name={t.icon} size={15} /><span>{t.label}</span></button>{/each}
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="stage" onpointerdown={() => (sel = -1)} bind:clientWidth={stageW}>
      <div class="canvas glass" bind:this={canvas} style="width:{w.width * scale}px;height:{w.height * scale}px">
        <StudioView def={w} width={w.width * scale} height={w.height * scale} selected={sel} onselect={(i) => (sel = i)} ondragel={startDrag} />
      </div>
    </div>
    <div class="acts">
      <span class="hint">Drag elements to move them, the corner to resize. Arrow keys nudge, Shift for big steps, Delete removes.</span>
      <span class="sp"></span>
      <button class="btn ghost danger" onclick={del}>{w.id ? "Delete" : "Clear"}</button>
      <button class="btn" onclick={exportIt}>Share File…</button>
      <button class="btn" onclick={save} disabled={!dirty && !!w.id}>Save</button>
      <button class="btn primary" onclick={addToDesktop}><Icon name="plus" size={12} /> Add to Desktop</button>
    </div>
  </div>

  <aside class="props">
    {#if el}
      <h4>{TYPES.find((t) => t.type === el.type)?.label}</h4>
      {#if el.type === "text"}
        <label>Text<textarea rows="2" value={el.text} oninput={(e) => patch({ text: e.currentTarget.value })}></textarea></label>
        <small class="tip">Insert data with tokens: {"{time} {date} {day} {cpu} {gpu} {mem} {disk} {battery} {uptime} {netDown} {track} {artist} {temp} {condition}"}</small>
      {/if}
      {#if ["value", "bar", "ring", "graph"].includes(el.type)}
        <label>Shows
          <select value={el.bind} onchange={(e) => patch({ bind: e.currentTarget.value })}>
            {#each BINDS.filter(([b]) => el.type === "value" || (el.type === "graph" ? ["cpu", "gpu", "memory", "netDown"].includes(b) : ["cpu", "gpu", "memory", "disk", "battery", "progress", "temperature"].includes(b))) as [b, l]}<option value={b}>{l}</option>{/each}
          </select>
        </label>
      {/if}
      {#if el.type === "image"}
        <label>Picture<button class="btn small" onclick={pickImage}>{el.shape ? el.shape.split(/[\\/]/).pop() : "Choose…"}</button></label>
      {/if}
      {#if el.type === "shape"}
        <label>Shape<select value={el.shape} onchange={(e) => patch({ shape: e.currentTarget.value })}><option value="rect">Rectangle</option><option value="circle">Circle</option><option value="line">Line</option></select></label>
      {/if}
      {#if el.type === "icon"}
        <label>Icon<input value={el.shape} oninput={(e) => patch({ shape: e.currentTarget.value })} placeholder="star, heart, music…" /></label>
      {/if}
      {#if el.type === "text" || el.type === "value"}
        <div class="two">
          <label>Size<input type="number" min="6" max="200" value={el.size} oninput={(e) => patch({ size: +e.currentTarget.value })} /></label>
          <label>Weight<select value={el.weight} onchange={(e) => patch({ weight: +e.currentTarget.value })}>{#each [300, 400, 500, 600, 700, 800] as v}<option value={v}>{v}</option>{/each}</select></label>
        </div>
        <label>Align<select value={el.align} onchange={(e) => patch({ align: e.currentTarget.value as any })}><option value="left">Left</option><option value="center">Center</option><option value="right">Right</option></select></label>
      {/if}
      {#if el.type !== "art" && el.type !== "image"}
        <div class="two">
          <label>Color<input type="color" value={el.color || "#ffffff"} oninput={(e) => patch({ color: e.currentTarget.value })} /></label>
          {#if el.type === "bar" || el.type === "ring"}<label>Track<input type="color" value={el.background || "#333333"} oninput={(e) => patch({ background: e.currentTarget.value })} /></label>{/if}
        </div>
      {/if}
      {#if ["bar", "image", "art", "shape"].includes(el.type)}
        <label>Corners<input type="range" min="0" max="60" value={el.radius} oninput={(e) => patch({ radius: +e.currentTarget.value })} /></label>
      {/if}
      <label>Opacity<input type="range" min="0" max="1" step="0.05" value={el.opacity} oninput={(e) => patch({ opacity: +e.currentTarget.value })} /></label>
      <label>Animation<select value={el.animation} onchange={(e) => patch({ animation: e.currentTarget.value as any })}><option value="">None</option><option value="pulse">Pulse</option><option value="float">Float</option><option value="spin">Spin</option><option value="glow">Glow</option></select></label>
      <div class="two pos">
        <label>X<input type="number" step="0.5" value={el.x} oninput={(e) => patch({ x: +e.currentTarget.value })} /></label>
        <label>Y<input type="number" step="0.5" value={el.y} oninput={(e) => patch({ y: +e.currentTarget.value })} /></label>
        <label>W<input type="number" step="0.5" value={el.w} oninput={(e) => patch({ w: +e.currentTarget.value })} /></label>
        <label>H<input type="number" step="0.5" value={el.h} oninput={(e) => patch({ h: +e.currentTarget.value })} /></label>
      </div>
      <div class="row">
        <button class="btn small" onclick={() => order(-1)} title="Send backward">Back</button>
        <button class="btn small" onclick={() => order(1)} title="Bring forward">Front</button>
        <button class="btn small" onclick={dupEl}>Duplicate</button>
        <button class="btn small danger" onclick={removeEl}>Delete</button>
      </div>
    {:else}
      <h4>Widget</h4>
      <label>Name<input value={w.name} oninput={(e) => ((w.name = e.currentTarget.value), (dirty = true))} /></label>
      <label>Description<textarea rows="2" value={w.description} oninput={(e) => ((w.description = e.currentTarget.value), (dirty = true))}></textarea></label>
      <label>Author<input value={w.author} placeholder="Shown when you share it" oninput={(e) => ((w.author = e.currentTarget.value), (dirty = true))} /></label>
      <div class="two">
        <label>Width<input type="number" min="80" max="1600" value={w.width} oninput={(e) => ((w.width = +e.currentTarget.value), (dirty = true))} /></label>
        <label>Height<input type="number" min="60" max="1200" value={w.height} oninput={(e) => ((w.height = +e.currentTarget.value), (dirty = true))} /></label>
      </div>
      <label>Background
        <span class="bgrow">
          <select value={bgParts.length === 0 ? "glass" : bgParts.length === 1 ? "solid" : "gradient"} onchange={(e) => { const v = e.currentTarget.value; w.background = v === "glass" ? "" : v === "solid" ? bgParts[0] || "#1c1c1e" : `${bgParts[0] || "#1c1c2e"},${bgParts[1] || "#3a1c4e"}`; dirty = true; }}>
            <option value="glass">Glass</option><option value="solid">Color</option><option value="gradient">Gradient</option>
          </select>
          {#each bgParts as c, i}<input type="color" value={c} oninput={(e) => setBg(i, e.currentTarget.value)} />{/each}
        </span>
      </label>
      <label>Font<select value={w.font} onchange={(e) => ((w.font = e.currentTarget.value), (dirty = true))}><option value="">System</option><option value="rounded">Rounded</option><option value="serif">Serif</option><option value="mono">Mono</option><option value="condensed">Condensed</option></select></label>
      <label>Style tag<select value={w.style} onchange={(e) => ((w.style = e.currentTarget.value), (dirty = true))}>{#each STYLES as s}<option>{s}</option>{/each}</select></label>
      <small class="tip">Select an element on the canvas to edit it. {w.elements.length} of 64 elements used.</small>
    {/if}
  </aside>
</div>

<style>
  .studio {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 220px;
    gap: 14px;
    min-height: 460px;
  }
  .list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 14px;
  }
  .new {
    display: flex;
    align-items: center;
    gap: 6px;
    border: none;
    border-radius: 9px;
    padding: 8px 10px;
    background: var(--accent);
    color: #fff;
    font: 600 12.5px var(--font);
    cursor: pointer;
  }
  .item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    border: none;
    border-radius: 8px;
    padding: 5px 10px;
    background: var(--fill);
    color: var(--text);
    text-align: left;
    font: inherit;
    cursor: pointer;
  }
  .item:hover {
    background: var(--fill-2);
  }
  .item.on {
    background: var(--fill-3);
    box-shadow: inset 0 0 0 1.5px var(--accent);
  }
  .item b {
    font-size: 12.5px;
  }
  .item small {
    font-size: 11px;
    color: var(--text-2);
  }
  .main {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .tools button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 1px solid var(--stroke);
    border-radius: 8px;
    padding: 5px 9px;
    background: var(--fill);
    color: var(--text);
    font: 12px var(--font);
    cursor: pointer;
  }
  .tools button:hover {
    background: var(--fill-2);
  }
  .stage {
    flex: 1;
    min-height: 340px;
    border-radius: 14px;
    display: grid;
    place-items: center;
    background:
      radial-gradient(120% 120% at 0% 0%, rgb(10 132 255 / 0.28), transparent 60%),
      radial-gradient(120% 120% at 100% 100%, rgb(255 55 95 / 0.22), transparent 60%),
      repeating-conic-gradient(rgb(255 255 255 / 0.03) 0 25%, transparent 0 50%) 0 0 / 20px 20px,
      #121218;
  }
  .canvas {
    position: relative;
    --glass-a: 0.5;
  }
  .acts {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }
  .hint {
    font-size: 11px;
    color: var(--text-3);
    flex-basis: 100%;
  }
  .sp {
    flex: 1;
  }
  .props {
    display: flex;
    flex-direction: column;
    gap: 9px;
    font-size: 12px;
    background: var(--fill);
    border-radius: 12px;
    padding: 12px;
    align-self: start;
  }
  h4 {
    margin: 0;
    font-size: 13px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--text-2);
  }
  label input:not([type="color"]):not([type="range"]),
  label select,
  label textarea {
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 4px 7px;
    min-width: 0;
    resize: vertical;
  }
  input[type="color"] {
    width: 36px;
    height: 24px;
    border: none;
    background: none;
    padding: 0;
    cursor: pointer;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .pos {
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 4px;
  }
  .pos input {
    width: 100%;
    padding: 4px 3px !important;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .tip {
    color: var(--text-3);
    font-size: 10.5px;
    line-height: 1.4;
  }
  .bgrow {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .bgrow select {
    flex: 1;
  }
</style>
