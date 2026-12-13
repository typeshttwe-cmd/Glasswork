<script lang="ts">
  // Stage Manager: the windows on screen by app, saved window groups, and
  // snap layouts for the window that was in front. Every action moves real
  // windows through Rust (SetWindowPos); elevated apps cannot be moved by a
  // normal app and are left alone.
  import { onMount } from "svelte";
  import { call, iconUrl, on, type Snap, type WindowGroup } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import Icon from "../lib/Icon.svelte";

  type Win = { hwnd: number; title: string; exe: string; minimized: boolean; foreground: boolean };
  type AppGroup = { exe: string; name: string; windows: Win[] };

  let apps = $state<AppGroup[]>([]);
  let groups = $state<WindowGroup[]>([]);
  let target = $state<number | null>(null);
  let naming = $state(false);
  let name = $state("");
  let shown = $state(false);
  let error = $state("");

  const st = $derived(live.effective?.stage);

  // [snap, label, preview boxes as fractions: x, y, w, h]
  const LAYOUTS: [Snap, string, number[][]][] = [
    ["left", "Left half", [[0, 0, 0.5, 1]]],
    ["right", "Right half", [[0.5, 0, 0.5, 1]]],
    ["top", "Top half", [[0, 0, 1, 0.5]]],
    ["bottom", "Bottom half", [[0, 0.5, 1, 0.5]]],
    ["topLeft", "Top left", [[0, 0, 0.5, 0.5]]],
    ["topRight", "Top right", [[0.5, 0, 0.5, 0.5]]],
    ["bottomLeft", "Bottom left", [[0, 0.5, 0.5, 0.5]]],
    ["bottomRight", "Bottom right", [[0.5, 0.5, 0.5, 0.5]]],
    ["leftThird", "Left third", [[0, 0, 0.333, 1]]],
    ["centerThird", "Center third", [[0.333, 0, 0.334, 1]]],
    ["rightThird", "Right third", [[0.667, 0, 0.333, 1]]],
    ["leftTwoThirds", "Left two thirds", [[0, 0, 0.667, 1]]],
    ["rightTwoThirds", "Right two thirds", [[0.333, 0, 0.667, 1]]],
    ["center", "Center", [[0.15, 0.1, 0.7, 0.8]]],
    ["fill", "Fill", [[0, 0, 1, 1]]],
  ];

  const targetWin = $derived(apps.flatMap((a) => a.windows).find((w) => w.hwnd === target) ?? null);

  async function load() {
    const v = await call<{ apps: AppGroup[]; groups: WindowGroup[] }>("stage_overview");
    apps = v.apps;
    groups = v.groups;
    // The window that was in front when Stage Manager opened.
    target = apps.flatMap((a) => a.windows).find((w) => w.foreground)?.hwnd ?? apps[0]?.windows[0]?.hwnd ?? null;
  }

  async function snap(s: Snap) {
    error = "";
    try {
      await call("stage_snap", { hwnd: target, snap: s });
      call("hide_panel");
    } catch (e) {
      error = String(e);
    }
  }

  async function saveGroup() {
    await call("stage_save_group", { name });
    naming = false;
    name = "";
    load();
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") {
      if (naming) naming = false;
      else call("hide_panel");
    }
  }

  const close = () => call("hide_panel");

  onMount(() => {
    const open = () => {
      shown = false;
      naming = false;
      error = "";
      load().then(() => requestAnimationFrame(() => (shown = true)));
    };
    open();
    on("stage-open", open);
  });
</script>

<svelte:window onkeydown={key} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="stage" class:shown onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="cols">
    <section class="col windows">
      <h2>Windows</h2>
      <div class="scroll list">
        {#each apps as a (a.exe)}
          <div class="app">
            <div class="app-head">
              <img src={iconUrl(a.exe, 64)} alt="" />
              <span>{a.name}</span>
            </div>
            {#each a.windows as w (w.hwnd)}
              <div class="win" class:sel={w.hwnd === target}>
                <button class="pick" onclick={() => (target = w.hwnd)} title="Arrange this window">
                  <span class="wt">{w.title || a.name}</span>
                  {#if w.minimized}<span class="min">minimized</span>{/if}
                </button>
                <button class="icon-btn" title="Bring to front" onclick={() => call("stage_focus", { hwnd: w.hwnd })}><Icon name="external" size={13} /></button>
              </div>
            {/each}
          </div>
        {/each}
        {#if !apps.length}<div class="none">No windows open.</div>{/if}
      </div>
    </section>

    <section class="col layouts">
      <h2>Arrange</h2>
      <div class="target">{targetWin ? targetWin.title : "No window selected"}</div>
      <div class="grid">
        {#each LAYOUTS as [s, label, boxes] (s)}
          <button class="layout" title={label} disabled={!target} onclick={() => snap(s)}>
            <div class="screen">
              {#each boxes as b, i (i)}
                <span style:left="{b[0] * 100}%" style:top="{b[1] * 100}%" style:width="{b[2] * 100}%" style:height="{b[3] * 100}%"></span>
              {/each}
            </div>
            <small>{label}</small>
          </button>
        {/each}
      </div>
      {#if st?.snapHotkeys}
        <p class="hint">Shortcuts: <span class="kbd">Ctrl</span> <span class="kbd">Alt</span> with arrows, Enter (fill), C (center), U I J K (quarters), D F G (thirds).</p>
      {/if}
      {#if error}<p class="error">{error}</p>{/if}
    </section>

    <section class="col groups">
      <h2>Groups</h2>
      <p class="hint">A group remembers where each open window is. Putting a group on stage restores them{st?.minimizeOthers ? " and minimizes the rest" : ""}.</p>
      <div class="scroll list">
        {#each groups as g (g.id)}
          <div class="group">
            <button class="g-main" onclick={() => call("stage_apply_group", { id: g.id })}>
              <div class="icons">
                {#each g.windows.slice(0, 4) as w, i (i)}<img src={iconUrl(w.exe, 64)} alt="" />{/each}
              </div>
              <div>
                <div class="gn">{g.name}</div>
                <small>{g.windows.length} window{g.windows.length === 1 ? "" : "s"}</small>
              </div>
            </button>
            <button class="icon-btn" title="Delete group" onclick={async () => {
              await call("stage_delete_group", { id: g.id });
              load();
            }}><Icon name="trash" size={13} /></button>
          </div>
        {/each}
      </div>
      {#if naming}
        <form
          class="new"
          onsubmit={(e) => {
            e.preventDefault();
            saveGroup();
          }}
        >
          <!-- svelte-ignore a11y_autofocus -->
          <input class="field" bind:value={name} placeholder="Group name" autofocus />
          <button class="btn primary" type="submit">Save</button>
        </form>
      {:else}
        <button class="btn" onclick={() => (naming = true)} disabled={!apps.length}><Icon name="plus" size={13} /> Save current windows</button>
      {/if}
    </section>
  </div>
</div>

<style>
  .stage {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(var(--glass-rgb) / calc(var(--panel-a) * 0.6));
    opacity: 0;
    transition: opacity calc(0.2s * var(--speed)) var(--ease);
  }
  .stage.shown {
    opacity: 1;
  }
  .cols {
    display: grid;
    grid-template-columns: 1fr 1.25fr 1fr;
    gap: 16px;
    width: min(1180px, 94vw);
    height: min(640px, 82vh);
    transform: translateY(10px) scale(0.985);
    transition: transform calc(0.32s * var(--speed)) var(--ease-out);
  }
  .stage.shown .cols {
    transform: none;
  }
  .col {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 16px;
    border-radius: 18px;
    background: rgb(var(--glass-rgb) / var(--panel-a));
    box-shadow:
      var(--shadow),
      inset 0 0 0 0.5px var(--stroke-2),
      inset 0 1px 0 rgb(255 255 255 / calc(0.1 + 0.2 * var(--rim)));
  }
  h2 {
    margin: 0 0 10px;
    font-size: 15px;
    font-weight: 650;
  }
  .list {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .app-head {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 600;
    padding: 2px 4px;
  }
  .app-head img {
    width: 20px;
    height: 20px;
  }
  .win {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-left: 18px;
    border-radius: 8px;
  }
  .win.sel {
    background: rgb(var(--accent-rgb) / 0.22);
  }
  .pick {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 6px;
    align-items: baseline;
    border: 0;
    background: transparent;
    padding: 6px 8px;
    text-align: left;
  }
  .wt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
  }
  .min {
    font-size: 11px;
    color: var(--text-3);
  }
  .target {
    font-size: 12px;
    color: var(--text-2);
    margin: -4px 0 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 10px;
  }
  .layout {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    border: 0;
    background: transparent;
    padding: 4px;
    border-radius: 10px;
  }
  .layout:hover {
    background: var(--fill);
  }
  .layout:disabled {
    opacity: 0.4;
  }
  .screen {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 10;
    border-radius: 6px;
    background: var(--fill-2);
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
  }
  .screen span {
    position: absolute;
    border-radius: 3px;
    background: var(--accent);
    box-shadow: inset 0 0 0 1.5px rgb(var(--glass-rgb) / 0.8);
  }
  .layout small {
    font-size: 10.5px;
    color: var(--text-2);
    text-align: center;
  }
  .hint {
    font-size: 11.5px;
    color: var(--text-3);
    line-height: 1.5;
    margin: 12px 0 0;
  }
  .groups .hint {
    margin: -4px 0 10px;
  }
  .error {
    color: #ff453a;
    font-size: 12px;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .g-main {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    border: 0;
    border-radius: 12px;
    padding: 8px;
    background: var(--fill);
    text-align: left;
  }
  .g-main:hover {
    background: var(--fill-2);
  }
  .icons {
    display: grid;
    grid-template-columns: repeat(2, 18px);
    gap: 2px;
  }
  .icons img {
    width: 18px;
    height: 18px;
  }
  .gn {
    font-weight: 600;
  }
  .g-main small {
    color: var(--text-3);
    font-size: 11px;
  }
  .new {
    display: flex;
    gap: 6px;
  }
  .new .field {
    flex: 1;
    min-width: 0;
  }
  .none {
    color: var(--text-3);
    padding: 12px 4px;
  }
</style>
