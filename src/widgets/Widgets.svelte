<script lang="ts">
  import { onMount, tick } from "svelte";
  import { call, on, wallpaperUrl, inApp, type WidgetInstance } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import Icon from "../lib/Icon.svelte";
  import Body from "./Body.svelte";
  import Inspector from "./Inspector.svelte";
  import { defOf } from "./registry";
  import { fly } from "svelte/transition";

  type Box = { x: number; y: number; w: number; h: number };

  const s = $derived(live.effective?.widgets);
  // Local geometry during a gesture; otherwise the saved settings win.
  let drag = $state<{ id: string; box: Box } | null>(null);
  let menu = $state<{ id: string; x: number; y: number } | null>(null);
  // Widget (top id) the inspector edits, and where it opens.
  let inspect = $state<{ id: string; x: number; y: number } | null>(null);
  let inspEl: HTMLDivElement | undefined = $state();
  // Stack the dragged widget will join when dropped.
  let stackTarget = $state<string | null>(null);
  let menuEl: HTMLDivElement | undefined = $state();
  let root: HTMLDivElement | undefined = $state();
  let wallBust = $state(Date.now());
  let gesture: { id: string; mode: "move" | "resize"; sx: number; sy: number; o: Box; moved: boolean } | null = null;

  const minOf = (kind: string): [number, number] => defOf(kind)?.min ?? [110, 90];
  // Widgets pinned to a workspace show only while it is in front.
  let workspace = $state(0);
  const visible = $derived((s?.items ?? []).filter((w) => !w.hidden && (!w.workspace || w.workspace === workspace + 1)));
  /** The widget a stack shows right now. */
  const faceOf = (w: WidgetInstance): WidgetInstance => (w.active && w.stack?.[w.active - 1]) || w;
  const members = (w: WidgetInstance) => [w, ...(w.stack ?? [])];
  function findAny(id: string): WidgetInstance | undefined {
    for (const w of s?.items ?? []) {
      if (w.id === id) return w;
      const m = w.stack?.find((x) => x.id === id);
      if (m) return m;
    }
  }

  const boxOf = (w: WidgetInstance): Box => (drag?.id === w.id ? drag.box : { x: w.x, y: w.y, w: w.w, h: w.h });
  const snap = (v: number) => (s?.snapToGrid ? Math.round(v / 8) * 8 : Math.round(v));

  function down(e: PointerEvent, w: WidgetInstance, mode: "move" | "resize") {
    if (e.button !== 0 || s?.locked) return;
    const t = e.target as HTMLElement;
    if (mode === "move" && t.closest("input, textarea, button, a, select, [data-interactive]")) return;
    gesture = { id: w.id, mode, sx: e.clientX, sy: e.clientY, o: boxOf(w), moved: false };
    e.preventDefault();
  }

  function move(e: PointerEvent) {
    const g = gesture;
    if (!g) return;
    const dx = e.clientX - g.sx, dy = e.clientY - g.sy;
    if (!g.moved && Math.hypot(dx, dy) < 4) return;
    g.moved = true;
    const w = s?.items.find((x) => x.id === g.id);
    if (!w) return;
    const [mw, mh] = minOf(faceOf(w).kind);
    const W = window.innerWidth, H = window.innerHeight;
    const o = g.o;
    const box =
      g.mode === "move"
        ? { ...o, x: Math.min(W - 48, Math.max(48 - o.w, snap(o.x + dx))), y: Math.min(H - 48, Math.max(0, snap(o.y + dy))) }
        : { ...o, w: Math.min(W, Math.max(mw, snap(o.w + dx))), h: Math.min(H, Math.max(mh, snap(o.h + dy))) };
    drag = { id: g.id, box };
    // Over the middle of another widget: dropping stacks them.
    stackTarget = null;
    if (g.mode === "move") {
      for (const o of visible) {
        if (o.id === g.id) continue;
        const ix = o.w * 0.22, iy = o.h * 0.22;
        if (e.clientX > o.x + ix && e.clientX < o.x + o.w - ix && e.clientY > o.y + iy && e.clientY < o.y + o.h - iy) {
          stackTarget = o.id;
          break;
        }
      }
    }
  }

  async function up() {
    const g = gesture;
    gesture = null;
    if (!g || !g.moved || !drag) {
      drag = null;
      return;
    }
    const b = drag.box;
    const target = stackTarget;
    stackTarget = null;
    if (target) await call("widget_stack", { src: g.id, onto: target });
    else await call("widget_update", { id: g.id, ...b });
    drag = null;
  }

  function openMenu(e: MouseEvent, w: WidgetInstance) {
    if ((e.target as HTMLElement).closest("input, textarea")) return;
    e.preventDefault();
    menu = { id: w.id, x: Math.min(e.clientX, window.innerWidth - 220), y: Math.min(e.clientY, window.innerHeight - 240) };
  }

  function setConfig(id: string, patch: Record<string, any>) {
    const w = findAny(id);
    if (!w) return;
    call("widget_config", { id, config: { ...(w.config ?? {}), ...patch } });
  }

  function setLocked(locked: boolean) {
    const cur = live.settings;
    if (!cur) return;
    call("save_settings", { settings: { ...cur, widgets: { ...cur.widgets, locked } } });
  }

  function sync() {
    if (!root) return;
    reportRegions([...root.querySelectorAll(".wcard"), menuEl, inspEl], 2);
  }

  // Re-report whenever geometry or the menu changes.
  $effect(() => {
    void s?.items.map((i) => `${i.x},${i.y},${i.w},${i.h}`).join();
    void drag?.box;
    void menu;
    void inspect;
    void s?.items.map((i) => `${i.hidden}${i.active}${i.stack?.length}`).join();
    tick().then(sync);
  });

  // Refresh the blurred wallpaper copy only when the wallpaper changes.
  const wallKey = $derived(
    live.settings ? `${live.settings.wallpaper.mode}|${live.settings.wallpaper.staticPath}|${live.settings.widgets.monitor}` : "",
  );
  $effect(() => {
    void wallKey;
    wallBust = Date.now();
  });

  // One small, pre-blurred copy of the wallpaper shared by every card: no
  // live filters, so widgets cost almost nothing to composite.
  let frosted = $state<string | null>(null);
  let lastFrosted: string | null = null;
  $effect(() => {
    if (!inApp) return;
    const src = wallpaperUrl(wallBust);
    let cancelled = false;
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      if (cancelled) return;
      const W = Math.max(64, Math.round(window.innerWidth / 4));
      const H = Math.max(64, Math.round(window.innerHeight / 4));
      const c = document.createElement("canvas");
      c.width = W;
      c.height = H;
      const ctx = c.getContext("2d");
      if (!ctx) return;
      // Cover-fit, then blur; drawn oversize so the blur has no dark edges.
      const scale = Math.max(W / img.width, H / img.height) * 1.08;
      const dw = img.width * scale, dh = img.height * scale;
      ctx.filter = "blur(7px) saturate(1.8)";
      ctx.drawImage(img, (W - dw) / 2, (H - dh) / 2, dw, dh);
      c.toBlob((b) => {
        if (!b || cancelled) return;
        if (lastFrosted) URL.revokeObjectURL(lastFrosted);
        lastFrosted = frosted = URL.createObjectURL(b);
      }, "image/jpeg", 0.9);
    };
    img.src = src;
    return () => (cancelled = true);
  });

  onMount(() => {
    call<{ current: number }>("workspaces_get").then((w) => (workspace = w.current)).catch(() => {});
    on<{ current: number }>("workspaces", (w) => (workspace = w.current));
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointerdown", (e) => {
      if (menu && !(e.target as HTMLElement).closest(".menu")) menu = null;
      if (inspect && !(e.target as HTMLElement).closest(".inspector, .menu")) inspect = null;
    });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") menu = inspect = null;
    });
    window.addEventListener("resize", () => tick().then(sync));
    const subs = [
      on<boolean>("hover", (inside) => {
        if (!inside && !gesture) menu = inspect = null;
      }),
      on("relayout", () => tick().then(sync)),
      // Windows may change the wallpaper (slideshow, Settings app).
      on("wallpaper-changed", () => (wallBust = Date.now())),
    ];
    const t = setInterval(() => (wallBust = Date.now()), 10 * 60 * 1000);
    setTimeout(sync, 150);
    return () => {
      clearInterval(t);
      subs.forEach((p) => p.then((u) => u()));
    };
  });

  const menuTop = $derived(menu ? (s?.items.find((w) => w.id === menu!.id) ?? null) : null);
  const menuWidget = $derived(menuTop ? faceOf(menuTop) : null);
  const close = () => (menu = null);
  const inspectTop = $derived(inspect ? (s?.items.find((w) => w.id === inspect!.id) ?? null) : null);
  // Beside the widget, following it when it is resized or moved.
  const inspectPos = $derived.by(() => {
    const top = inspectTop;
    if (!top) return { x: 0, y: 0 };
    const W = window.innerWidth, H = window.innerHeight;
    const x = top.x + top.w + 330 < W ? top.x + top.w + 12 : Math.max(8, top.x - 332);
    return { x, y: Math.max(8, Math.min(top.y, H - 590)) };
  });
  function openInspector(top: WidgetInstance) {
    inspect = { id: top.id, x: 0, y: 0 };
    menu = null;
  }

  // Wheel over a stack flips through it.
  let wheelAcc = 0;
  let wheelAt = 0;
  function wheel(e: WheelEvent, w: WidgetInstance) {
    if (!w.stack?.length) return;
    const t = e.target as HTMLElement;
    if (t.closest("textarea, .list, .laps, .plain, .edit, .scroll, .win")) return;
    e.preventDefault();
    wheelAcc += e.deltaY;
    const now = performance.now();
    if (Math.abs(wheelAcc) < 40 || now - wheelAt < 380) return;
    wheelAt = now;
    const n = w.stack.length + 1;
    const next = ((w.active ?? 0) + (wheelAcc > 0 ? 1 : -1) + n) % n;
    flipDir = wheelAcc > 0 ? 1 : -1;
    wheelAcc = 0;
    call("widget_stack_active", { id: w.id, index: next });
  }
  let flipDir = $state(1);

  // Per-widget style → CSS on the card.
  function styleVars(f: WidgetInstance): string {
    const st = f.style;
    const out: string[] = [];
    if (st?.radius != null) out.push(`--radius:${st.radius}px`);
    if (st?.opacity != null) out.push(`--wa:${0.05 + st.opacity * 0.9}`);
    if (st?.blur != null) out.push(`--wblur:${st.blur}px`);
    if (st?.tint) out.push(`--wtint:${st.tint}`);
    return out.join(";");
  }
  const BARE = new Set(["sticky"]);
</script>

{#if s && s.enabled}
  <div class="layer" bind:this={root} style:--glass-a={live.effective ? String(0.12 + live.effective.widgets.opacity * 0.7) : undefined}>
    {#each visible as w (w.id)}
      {@const b = boxOf(w)}
      {@const f = faceOf(w)}
      {@const mat = BARE.has(f.kind) ? "clear" : (f.style?.material ?? "")}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="wcard mat-{mat || 'default'} {f.style?.appearance ? 'theme-' + f.style.appearance : ''}"
        class:lifted={drag?.id === w.id}
        class:locked={s.locked}
        class:target={stackTarget === w.id}
        class:tinted={!!f.style?.tint}
        style="left:{b.x}px;top:{b.y}px;width:{b.w}px;height:{b.h}px;{styleVars(f)}"
        onpointerdown={(e) => down(e, w, "move")}
        oncontextmenu={(e) => openMenu(e, w)}
        onwheel={(e) => wheel(e, w)}
      >
        {#if mat !== "clear" && mat !== "solid"}
          <div class="backdrop" style={frosted ? `background-image:url(${frosted});background-position:${-b.x}px ${-b.y}px` : ""}></div>
        {/if}
        <div class="face" class:glass={mat !== "clear"}>
          {#key f.id}
            <div class="faceinner" in:fly={{ y: (f.style?.animate ?? true) && w.stack?.length ? 26 * flipDir : 0, duration: w.stack?.length ? 320 : 0 }}>
              <Body w={f} width={b.w} height={b.h} {setConfig} />
            </div>
          {/key}
        </div>
        {#if w.stack?.length}
          <div class="dots" data-interactive>
            {#each members(w) as m, i (m.id)}
              <button class:on={(w.active ?? 0) === i} aria-label="Show {defOf(m.kind)?.name ?? m.kind}" onclick={() => call("widget_stack_active", { id: w.id, index: i })}></button>
            {/each}
          </div>
        {/if}
        {#if stackTarget === w.id}<div class="stackhint"><Icon name="layers" size={18} /><span>Release to stack</span></div>{/if}
        {#if !s.locked}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="resize"
            onpointerdown={(e) => {
              e.stopPropagation();
              down(e, w, "resize");
            }}
          ></div>
        {/if}
      </div>
    {/each}

    {#if menu && menuWidget}
      {@const mw = menuWidget}
      {@const top = menuTop!}
      <div class="menu glass" bind:this={menuEl} style="left:{menu.x}px;top:{menu.y}px">
        <button onclick={() => openInspector(top)}><Icon name="sliders" size={13} /><span>Edit “{defOf(mw.kind)?.name ?? mw.kind}”…</span></button>
        {#if top.stack?.length}
          <hr />
          {#each members(top) as m, i (m.id)}
            <button onclick={() => { call("widget_stack_active", { id: top.id, index: i }); close(); }}>
              <Icon name={(top.active ?? 0) === i ? "check" : (defOf(m.kind)?.icon ?? "widgets")} size={13} /><span>{defOf(m.kind)?.name ?? m.kind}</span>
            </button>
          {/each}
          <button onclick={() => { call("widget_unstack", { id: top.id, member: mw.id }); close(); }}><Icon name="layers" size={13} /><span>Remove from Stack</span></button>
          {#if (top.active ?? 0) > 0}
            <button onclick={() => { const ids = members(top).map((m) => m.id); const i = top.active ?? 0; [ids[i - 1], ids[i]] = [ids[i], ids[i - 1]]; call("widget_stack_order", { id: top.id, order: ids }); close(); }}><Icon name="prev" size={11} /><span>Move Up in Stack</span></button>
          {/if}
        {/if}
        <hr />
        {#if mw.kind === "clock"}
          <button onclick={() => { setConfig(mw.id, { digital: !mw.config?.digital }); close(); }}>
            {mw.config?.digital ? "Analog Face" : "Digital Face"}
          </button>
          <button onclick={() => { setConfig(mw.id, { h24: !mw.config?.h24 }); close(); }}>
            {mw.config?.h24 ? "12-Hour Time" : "24-Hour Time"}
          </button>
          <hr />
        {:else if mw.kind === "weather"}
          <button onclick={() => { window.dispatchEvent(new CustomEvent("weather-refresh")); close(); }}>Refresh</button>
          <button onclick={() => { call("open_panel", { name: "dashboard", section: "widgets" }); close(); }}>Change Location…</button>
          <hr />
        {:else if mw.kind === "todo"}
          <button onclick={() => { setConfig(mw.id, { items: (mw.config?.items ?? []).filter((i: any) => !i.done) }); close(); }}>Clear Completed</button>
          <hr />
        {:else if mw.kind === "notes"}
          <button onclick={() => { setConfig(mw.id, { text: "" }); close(); }}>Clear Note</button>
          <hr />
        {:else if mw.kind === "system" || mw.kind === "cpu" || mw.kind === "gpu" || mw.kind === "memory" || mw.kind === "network"}
          <button onclick={() => { setConfig(mw.id, { graph: !(mw.config?.graph ?? true) }); close(); }}>
            {(mw.config?.graph ?? true) ? "Hide Graph" : "Show Graph"}
          </button>
          <hr />
        {:else if mw.kind === "custom"}
          <button onclick={() => { call("open_panel", { name: "dashboard", section: "widgets" }); close(); }}>Edit Shortcuts…</button>
          <hr />
        {/if}
        <button onclick={() => { call("widget_hidden", { id: top.id, hidden: true }); close(); }}>
          <Icon name="eye" size={13} /><span>Hide {top.stack?.length ? "Stack" : "Widget"}</span>
        </button>
        <button onclick={() => { call("widget_remove", { id: mw.id }); close(); }}>
          <Icon name="minus" size={13} /><span>Remove Widget</span>
        </button>
        <button onclick={() => { setLocked(!s.locked); close(); }}>
          <Icon name="lock" size={13} /><span>{s.locked ? "Unlock Widgets" : "Lock Widgets"}</span>
        </button>
        <hr />
        <button onclick={() => { call("open_panel", { name: "dashboard", section: "widgets" }); close(); }}>
          <Icon name="plus" size={13} /><span>Widget Gallery…</span>
        </button>
      </div>
    {/if}

    {#if inspect && inspectTop}
      {@const f = faceOf(inspectTop)}
      <div class="inspector glass" bind:this={inspEl} style="left:{inspectPos.x}px;top:{inspectPos.y}px">
        <Inspector w={f} box={{ id: inspectTop.id, x: inspectTop.x, y: inspectTop.y, w: inspectTop.w, h: inspectTop.h }} onclose={() => (inspect = null)} />
      </div>
    {/if}
  </div>
{/if}

<style>
  .layer {
    position: fixed;
    inset: 0;
  }
  .wcard {
    position: absolute;
    border-radius: var(--radius);
    transition:
      transform calc(0.22s * var(--speed)) var(--ease),
      filter calc(0.22s * var(--speed));
    animation: fade-up calc(0.45s * var(--speed)) var(--ease-out) both;
    cursor: default;
  }
  /* Desktop styles: delicate pastel rim, or a crisp smoked edge. */
  :global(:root[data-style="caelestia"]) .wcard .face {
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.14),
      inset 0 1px 0 rgb(255 255 255 / 0.2);
  }
  :global(:root[data-style="serpantinum"]) .wcard .face {
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.07);
  }
  :global(:root[data-style="serpantinum"]) .wcard {
    --accent: rgb(var(--tone-1-rgb));
  }
  .wcard:not(.locked):active {
    cursor: grabbing;
  }
  .wcard.lifted {
    transform: scale(1.025);
    z-index: 5;
    filter: drop-shadow(0 26px 40px rgb(0 0 0 / 0.35));
  }
  /* The wallpaper itself, blurred and aligned to the screen, so each card
     reads as frosted glass over exactly what is behind it. */
  .backdrop {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
  }
  .backdrop {
    background-size: 100vw 100vh;
    background-repeat: no-repeat;
  }
  .face {
    position: absolute;
    inset: 0;
    overflow: hidden;
    --glass-a: calc(var(--wa, 0.34));
  }
  :global(:root[data-theme="light"]) .face {
    --wa: 0.42;
  }
  .faceinner {
    position: absolute;
    inset: 0;
    border-radius: inherit;
  }
  .backdrop {
    filter: blur(var(--wblur, 0px));
  }
  .tinted .face::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--wtint);
    opacity: 0.22;
    pointer-events: none;
    z-index: 1;
  }
  .mat-liquid .face {
    --wa: 0.18;
    --refraction: 1.4;
  }
  .mat-acrylic .face {
    --wa: 0.5;
  }
  .mat-acrylic .backdrop {
    filter: blur(calc(var(--wblur, 0px) + 10px)) saturate(1.3);
  }
  .mat-mica .face {
    --wa: 0.6;
    background: color-mix(in srgb, var(--accent) 14%, rgb(var(--glass-rgb) / 0.82));
  }
  .mat-solid .face {
    --wa: 0.96;
  }
  .mat-clear .face {
    background: none;
    box-shadow: none;
  }
  .wcard.target {
    transform: scale(1.04);
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }
  .stackhint {
    position: absolute;
    inset: 0;
    z-index: 8;
    border-radius: inherit;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: color-mix(in srgb, var(--accent) 35%, rgb(0 0 0 / 0.3));
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    pointer-events: none;
  }
  .dots {
    position: absolute;
    left: 50%;
    bottom: 5px;
    transform: translateX(-50%);
    z-index: 7;
    display: flex;
    gap: 5px;
    padding: 3px 6px;
    border-radius: 999px;
    opacity: 0.55;
    transition: opacity 0.2s;
  }
  .wcard:hover .dots {
    opacity: 1;
    background: rgb(0 0 0 / 0.18);
  }
  .dots button {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    border: none;
    padding: 0;
    background: var(--text-3);
    cursor: pointer;
  }
  .dots button.on {
    background: var(--text);
  }
  .inspector {
    position: fixed;
    z-index: 60;
    padding: 14px;
    --radius: 16px;
    --glass-a: 0.92;
    animation: fade-up calc(0.16s * var(--speed)) var(--ease-out);
  }
  .resize {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 22px;
    height: 22px;
    cursor: nwse-resize;
    z-index: 6;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .resize::after {
    content: "";
    position: absolute;
    right: 7px;
    bottom: 7px;
    width: 7px;
    height: 7px;
    border-right: 2px solid var(--text-3);
    border-bottom: 2px solid var(--text-3);
    border-bottom-right-radius: 4px;
  }
  .wcard:hover .resize {
    opacity: 1;
  }
  .menu {
    position: fixed;
    z-index: 50;
    min-width: 196px;
    padding: 5px;
    --radius: 11px;
    --glass-a: 0.9;
    animation: fade-up calc(0.14s * var(--speed)) var(--ease-out);
  }
  .menu button {
    position: relative;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 26px;
    padding: 0 9px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 13px;
    text-align: left;
  }
  .menu button:hover {
    background: var(--accent);
    color: #fff;
  }
  .menu hr {
    position: relative;
    z-index: 3;
    border: 0;
    height: 1px;
    background: var(--sep);
    margin: 4px 8px;
  }
</style>
