<script lang="ts">
  // Overview: every workspace as a scaled miniature of the primary monitor,
  // with its windows (live thumbnails where the app paints off-screen).
  // Click a window to focus it, click a workspace to go there, drag a
  // window onto another workspace to move it; right-click for more.
  import { onMount } from "svelte";
  import { call, type MonitorInfo, type OverviewWindow, type Workspaces } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";

  let { env, onclose }: { env: string; onclose: () => void } = $props();

  type Data = { workspaces: Workspaces; monitors: MonitorInfo[]; windows: OverviewWindow[] };
  let data = $state<Data | null>(null);
  let thumbs = $state<Record<number, string | null>>({});
  let drag = $state<{ hwnd: number; over: number } | null>(null);
  let menu = $state<{ x: number; y: number; w: OverviewWindow } | null>(null);
  let renaming = $state(-1);
  let nameText = $state("");

  const mon = $derived(data?.monitors[0]);
  const count = $derived(data ? Math.max(data.workspaces.count, 1) : 0);
  // Miniature size: fit the row(s) in the screen width.
  const perRow = $derived(count <= 4 ? count : Math.ceil(count / 2));
  const scale = $derived(mon ? Math.min(0.2, (window.innerWidth * 0.86) / perRow / mon.full[2] - 0.012) : 0.18);
  const mw = $derived(mon ? mon.full[2] * scale : 300);
  const mh = $derived(mon ? mon.full[3] * scale : 170);

  async function load() {
    try {
      data = await call<Data>("overview_data");
    } catch {
      return;
    }
    for (const w of data.windows) {
      if (w.minimized || w.desktop < 0) continue;
      if (thumbs[w.hwnd] !== undefined) continue;
      thumbs[w.hwnd] = null;
      call<string | null>("window_thumb", { hwnd: w.hwnd, width: 320 }).then((t) => (thumbs[w.hwnd] = t)).catch(() => {});
    }
  }

  const winsOn = (i: number) => (data?.windows ?? []).filter((w) => (w.desktop === i || w.pinned) && !w.minimized);
  const minimizedOn = (i: number) => (data?.windows ?? []).filter((w) => w.desktop === i && w.minimized);

  function box(w: OverviewWindow) {
    if (!mon) return "";
    const x = (w.frame[0] - mon.full[0]) * scale;
    const y = (w.frame[1] - mon.full[1]) * scale;
    return `left:${x}px; top:${y}px; width:${Math.max(18, w.frame[2] * scale)}px; height:${Math.max(14, w.frame[3] * scale)}px`;
  }

  async function moveTo(hwnd: number, i: number) {
    try {
      await call("window_to_workspace", { hwnd, index: i, follow: false });
    } catch {}
    load();
  }

  function onDown(e: PointerEvent, w: OverviewWindow) {
    if (e.button !== 0) return;
    const sx = e.clientX, sy = e.clientY;
    let moved = false;
    const mv = (ev: PointerEvent) => {
      if (!moved && Math.hypot(ev.clientX - sx, ev.clientY - sy) > 6) {
        moved = true;
        drag = { hwnd: w.hwnd, over: -1 };
      }
      if (moved && drag) {
        const el = document.elementFromPoint(ev.clientX, ev.clientY)?.closest("[data-ws]") as HTMLElement | null;
        drag = { hwnd: w.hwnd, over: el ? +el.dataset.ws! : -1 };
        ghost = { x: ev.clientX, y: ev.clientY };
      }
    };
    const up = () => {
      window.removeEventListener("pointermove", mv);
      window.removeEventListener("pointerup", up);
      if (moved && drag) {
        if (drag.over >= 0 && drag.over !== w.desktop) moveTo(w.hwnd, drag.over);
      } else {
        call("window_focus", { hwnd: w.hwnd }).finally(onclose);
      }
      drag = null;
      ghost = null;
    };
    window.addEventListener("pointermove", mv);
    window.addEventListener("pointerup", up);
  }
  let ghost = $state<{ x: number; y: number } | null>(null);

  async function rename(i: number) {
    try {
      await call("workspace_rename", { index: i, name: nameText });
    } catch {}
    renaming = -1;
    load();
  }

  async function setWall(i: number) {
    const p = await call<string | null>("pick_path", { kind: "image" }).catch(() => null);
    if (!p) return;
    try {
      await call("workspace_wallpaper", { index: i, path: p });
    } catch (e) {
      error = String(e);
    }
  }
  let error = $state("");

  onMount(() => {
    load();
    const iv = setInterval(load, 2500);
    return () => clearInterval(iv);
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="ov {env}" onclick={(e) => e.target === e.currentTarget && onclose()}>
  {#if data}
    <div class="row" style="--mw:{mw}px; --mh:{mh}px">
      {#each Array.from({ length: count }, (_, i) => i) as i (i)}
        <div class="ws-col" style="animation-delay:{i * 35}ms">
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="mini"
            data-ws={i}
            class:current={i === data.workspaces.current}
            class:over={drag?.over === i}
            onclick={(e) => {
              if (e.target === e.currentTarget) call("workspace_go", { index: i }).finally(onclose);
            }}
          >
            {#each winsOn(i) as w (w.hwnd)}
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <div
                class="win"
                class:dragging={drag?.hwnd === w.hwnd}
                style={box(w)}
                title={w.title}
                onpointerdown={(e) => onDown(e, w)}
                oncontextmenu={(e) => {
                  e.preventDefault();
                  menu = { x: e.clientX, y: e.clientY, w };
                }}
              >
                {#if thumbs[w.hwnd]}<img src={thumbs[w.hwnd]} alt="" draggable="false" />{:else}<span class="lbl"><Icon name="window" size={14} />{w.app}</span>{/if}
                {#if w.pinned}<span class="pin"><Icon name="pin" size={10} /></span>{/if}
              </div>
            {/each}
            {#if minimizedOn(i).length}
              <span class="minc">{minimizedOn(i).length} minimized</span>
            {/if}
          </div>
          <div class="cap">
            {#if renaming === i}
              <!-- svelte-ignore a11y_autofocus -->
              <input autofocus bind:value={nameText} onkeydown={(e) => { if (e.key === "Enter") rename(i); if (e.key === "Escape") { e.stopPropagation(); renaming = -1; } }} onblur={() => rename(i)} />
            {:else}
              <button class="name" title="Rename" onclick={() => { renaming = i; nameText = data?.workspaces.names[i] ?? ""; }}>
                <b>{i + 1}</b> {data.workspaces.names[i] || "Workspace"}
              </button>
              <button class="mini-btn" title="Wallpaper for this workspace" onclick={() => setWall(i)}><Icon name="image" size={13} /></button>
              {#if data.workspaces.native && count > 1}
                <button class="mini-btn" title="Remove workspace (its windows move to the neighbour)" onclick={() => call("workspace_remove", { index: i }).then(load).catch((e) => (error = String(e)))}><Icon name="close" size={13} /></button>
              {/if}
            {/if}
          </div>
        </div>
      {/each}
      {#if data.workspaces.native}
        <button class="add" title="New workspace" onclick={() => call("workspace_create").then(load).catch((e) => (error = String(e)))}><Icon name="plus" size={24} /></button>
      {/if}
    </div>
    <div class="foot">
      {#if !data.workspaces.native}<span class="warn">Windows' virtual desktop service is unavailable: switching uses keyboard shortcuts, moving windows is off.</span>{/if}
      {#if error}<span class="warn">{error}</span>{/if}
      <span>Click a window to focus · drag it to another workspace · right-click for options · Esc to close</span>
    </div>
  {/if}

  {#if ghost && drag}
    <div class="ghost" style="left:{ghost.x}px; top:{ghost.y}px"><Icon name="window" size={16} /></div>
  {/if}

  {#if menu}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="menu" style="left:{menu.x}px; top:{menu.y}px" onmouseleave={() => (menu = null)}>
      <div class="mt">{menu.w.app}</div>
      {#each Array.from({ length: count }, (_, i) => i).filter((i) => i !== menu?.w.desktop) as i (i)}
        <button onclick={() => { if (menu) moveTo(menu.w.hwnd, i); menu = null; }}>Move to workspace {i + 1}</button>
      {/each}
      <button onclick={() => { if (menu) call("window_focus", { hwnd: menu.w.hwnd }).then(() => call("wm_action", { action: "pin" })); menu = null; }}>
        {menu.w.pinned ? "Unpin from all workspaces" : "Show on all workspaces"}
      </button>
      <button class="danger" onclick={() => { if (menu) call("window_focus", { hwnd: menu.w.hwnd }).then(() => call("wm_action", { action: "close" })).then(() => setTimeout(load, 300)); menu = null; }}>Close window</button>
    </div>
  {/if}
</div>

<style>
  .ov {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 24px;
    background: rgb(0 0 0 / 0.35);
    backdrop-filter: blur(18px);
    animation: ov-in 0.35s cubic-bezier(0.2, 0, 0, 1);
    color: var(--o-fg);
    --o-fg: rgb(var(--p-on-surface));
    --o-dim: rgb(var(--p-on-surface-variant));
    --o-accent: rgb(var(--p-primary));
    --o-surface: rgb(var(--p-surface-container) / 0.9);
    --o-r: 20px;
  }
  .ov.serpantinum {
    --o-fg: rgb(var(--p-text));
    --o-dim: rgb(var(--p-subtext0));
    --o-accent: rgb(var(--p-mauve));
    --o-surface: rgb(var(--p-base) / 0.92);
    --o-r: 10px;
  }
  @keyframes ov-in {
    from {
      opacity: 0;
    }
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 22px;
    max-width: 92vw;
  }
  .ws-col {
    display: flex;
    flex-direction: column;
    gap: 8px;
    animation: rise 0.5s cubic-bezier(0.38, 1.21, 0.22, 1) backwards;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(24px) scale(0.94);
    }
  }
  .mini {
    position: relative;
    width: var(--mw);
    height: var(--mh);
    border-radius: var(--o-r);
    background: var(--o-surface);
    overflow: hidden;
    outline: 2px solid transparent;
    transition: outline-color 0.2s, transform 0.25s;
    cursor: pointer;
  }
  .mini.current {
    outline-color: var(--o-accent);
  }
  .mini.over {
    outline: 3px dashed var(--o-accent);
    transform: scale(1.03);
  }
  .win {
    position: absolute;
    border-radius: 6px;
    overflow: hidden;
    background: rgb(var(--p-surface-container-high, 40 40 40));
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
    cursor: grab;
    transition: transform 0.2s, opacity 0.2s;
  }
  .win:hover {
    transform: scale(1.04);
    z-index: 2;
    outline: 2px solid var(--o-accent);
  }
  .win.dragging {
    opacity: 0.4;
  }
  .win img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }
  .lbl {
    position: absolute;
    inset: 0;
    display: flex;
    gap: 4px;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    color: var(--o-dim);
    padding: 2px;
    text-align: center;
    overflow: hidden;
  }
  .pin {
    position: absolute;
    top: 3px;
    right: 3px;
    width: 16px;
    height: 16px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    background: var(--o-accent);
    color: #000;
  }
  .minc {
    position: absolute;
    bottom: 6px;
    right: 8px;
    font-size: 10.5px;
    color: var(--o-dim);
  }
  .cap {
    display: flex;
    gap: 4px;
    align-items: center;
    font-size: 12.5px;
  }
  .name {
    flex: 1;
    text-align: left;
    color: var(--o-fg);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .name b {
    color: var(--o-accent);
    margin-right: 4px;
  }
  .cap input {
    flex: 1;
    font: inherit;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid var(--o-accent);
    background: var(--o-surface);
    color: var(--o-fg);
    outline: 0;
  }
  .mini-btn {
    width: 24px;
    height: 24px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    color: var(--o-dim);
  }
  .mini-btn:hover {
    background: rgb(255 255 255 / 0.1);
    color: var(--o-fg);
  }
  .add {
    width: 64px;
    height: var(--mh);
    border-radius: var(--o-r);
    border: 2px dashed rgb(255 255 255 / 0.25);
    color: var(--o-dim);
    display: grid;
    place-items: center;
  }
  .add:hover {
    border-color: var(--o-accent);
    color: var(--o-accent);
  }
  .foot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    color: rgb(255 255 255 / 0.7);
  }
  .warn {
    color: rgb(var(--p-error, 250 116 111));
  }
  .ghost {
    position: fixed;
    translate: -50% -50%;
    width: 44px;
    height: 32px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    background: var(--o-accent);
    color: #000;
    pointer-events: none;
    z-index: 20;
  }
  .menu {
    position: fixed;
    z-index: 30;
    min-width: 220px;
    padding: 6px;
    display: flex;
    flex-direction: column;
    border-radius: 14px;
    background: var(--o-surface);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .menu .mt {
    padding: 6px 10px;
    font-size: 11.5px;
    color: var(--o-dim);
  }
  .menu button {
    text-align: left;
    padding: 8px 10px;
    border-radius: 8px;
    font-size: 13px;
    color: var(--o-fg);
  }
  .menu button:hover {
    background: rgb(255 255 255 / 0.08);
  }
  .danger {
    color: rgb(var(--p-error, 250 116 111)) !important;
  }
</style>
