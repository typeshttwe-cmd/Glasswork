<script lang="ts">
  import { onMount, tick } from "svelte";
  import { call, on, wallpaperUrl, inApp, type WidgetInstance } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import Icon from "../lib/Icon.svelte";
  import Body from "./Body.svelte";

  type Box = { x: number; y: number; w: number; h: number };

  const s = $derived(live.effective?.widgets);
  // Local geometry during a gesture; otherwise the saved settings win.
  let drag = $state<{ id: string; box: Box } | null>(null);
  let menu = $state<{ id: string; x: number; y: number } | null>(null);
  let menuEl: HTMLDivElement | undefined = $state();
  let root: HTMLDivElement | undefined = $state();
  let wallBust = $state(Date.now());
  let gesture: { id: string; mode: "move" | "resize"; sx: number; sy: number; o: Box; moved: boolean } | null = null;

  const MIN: Record<string, [number, number]> = {
    clock: [130, 130], calendar: [150, 150], weather: [160, 150], system: [200, 140], cpu: [140, 140], gpu: [140, 140],
    memory: [140, 140], network: [150, 140], media: [220, 120], battery: [140, 140], notes: [150, 130], todo: [170, 150], custom: [150, 110],
  };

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
    const [mw, mh] = MIN[w.kind] ?? [140, 110];
    const W = window.innerWidth, H = window.innerHeight;
    const o = g.o;
    const box =
      g.mode === "move"
        ? { ...o, x: Math.min(W - 48, Math.max(48 - o.w, snap(o.x + dx))), y: Math.min(H - 48, Math.max(0, snap(o.y + dy))) }
        : { ...o, w: Math.min(W, Math.max(mw, snap(o.w + dx))), h: Math.min(H, Math.max(mh, snap(o.h + dy))) };
    drag = { id: g.id, box };
  }

  async function up() {
    const g = gesture;
    gesture = null;
    if (!g || !g.moved || !drag) {
      drag = null;
      return;
    }
    const b = drag.box;
    await call("widget_update", { id: g.id, ...b });
    drag = null;
  }

  function openMenu(e: MouseEvent, w: WidgetInstance) {
    if ((e.target as HTMLElement).closest("input, textarea")) return;
    e.preventDefault();
    menu = { id: w.id, x: Math.min(e.clientX, window.innerWidth - 220), y: Math.min(e.clientY, window.innerHeight - 240) };
  }

  function setConfig(id: string, patch: Record<string, any>) {
    const w = s?.items.find((x) => x.id === id);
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
    reportRegions([...root.querySelectorAll(".wcard"), menuEl], 2);
  }

  // Re-report whenever geometry or the menu changes.
  $effect(() => {
    void s?.items.map((i) => `${i.x},${i.y},${i.w},${i.h}`).join();
    void drag?.box;
    void menu;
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
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointerdown", (e) => {
      if (menu && !(e.target as HTMLElement).closest(".menu")) menu = null;
    });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") menu = null;
    });
    window.addEventListener("resize", () => tick().then(sync));
    const subs = [
      on<boolean>("hover", (inside) => {
        if (!inside && !gesture) menu = null;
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

  const menuWidget = $derived(menu ? (s?.items.find((w) => w.id === menu!.id) ?? null) : null);
  const close = () => (menu = null);
</script>

{#if s && s.enabled}
  <div class="layer" bind:this={root} style:--glass-a={live.effective ? String(0.12 + live.effective.widgets.opacity * 0.7) : undefined}>
    {#each s.items as w (w.id)}
      {@const b = boxOf(w)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="wcard"
        class:lifted={drag?.id === w.id}
        class:locked={s.locked}
        style="left:{b.x}px;top:{b.y}px;width:{b.w}px;height:{b.h}px"
        onpointerdown={(e) => down(e, w, "move")}
        oncontextmenu={(e) => openMenu(e, w)}
      >
        <div class="backdrop" style={frosted ? `background-image:url(${frosted});background-position:${-b.x}px ${-b.y}px` : ""}></div>
        <div class="face glass">
          <Body {w} width={b.w} height={b.h} {setConfig} />
        </div>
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
      <div class="menu glass" bind:this={menuEl} style="left:{menu.x}px;top:{menu.y}px">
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
        <button onclick={() => { call("widget_remove", { id: mw.id }); close(); }}>
          <Icon name="minus" size={13} /><span>Remove Widget</span>
        </button>
        <button onclick={() => { setLocked(!s.locked); close(); }}>
          <Icon name="lock" size={13} /><span>{s.locked ? "Unlock Widgets" : "Lock Widgets"}</span>
        </button>
        <hr />
        <button onclick={() => { call("open_panel", { name: "dashboard", section: "widgets" }); close(); }}>
          <Icon name="plus" size={13} /><span>Edit Widgets…</span>
        </button>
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
