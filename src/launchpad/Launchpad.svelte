<script lang="ts">
  // Launchpad: every installed app in a paged grid, with search, folders,
  // categories and drag-to-arrange. The order and folders are saved in the
  // settings; launching goes through Rust.
  import { onMount, tick } from "svelte";
  import { call, iconUrl, on, type LaunchFolder } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import Icon from "../lib/Icon.svelte";

  type App = { name: string; id: string; target: string; exe: string | null };
  type Cell = { kind: "app"; app: App } | { kind: "folder"; folder: LaunchFolder; apps: App[] };

  const lp = $derived(live.effective?.launchpad);
  let apps = $state<App[]>([]);
  let query = $state("");
  let page = $state(0);
  let sel = $state(0);
  let openFolder = $state<string | null>(null);
  let renaming = $state(false);
  let shown = $state(false);
  let menu = $state<{ x: number; y: number; id: string } | null>(null);
  let dragId = $state<string | null>(null);
  let overId = $state<string | null>(null);
  let gridEl: HTMLDivElement | undefined = $state();
  let searchEl: HTMLInputElement | undefined = $state();
  let vw = $state(window.innerWidth);
  let vh = $state(window.innerHeight);

  // Local working copy of the arrangement; saved after each change.
  let order = $state<string[]>([]);
  let folders = $state<LaunchFolder[]>([]);
  let hidden = $state<string[]>([]);

  // Start lists documents and links next to apps; Launchpad shows apps.
  const NOISE = /\b(uninstall|documentation|release notes|readme|read me|website|faqs?|help|license|manual)\b/i;
  const isApp = (a: App) => !NOISE.test(a.name) && !/\.(url|html?|pdf|txt|chm)$/i.test(a.target);
  const byId = $derived(new Map(apps.map((a) => [a.id, a])));

  const CATEGORIES: [string, RegExp][] = [
    ["Browsers", /chrome|firefox|edge|opera|brave|vivaldi|browser/i],
    ["Development", /code|studio|terminal|powershell|git|python|node|docker|jetbrains|intellij|pycharm|rider|cmd|wsl|sql|postman|notepad\+\+/i],
    ["Games", /steam|epic|game|xbox|battle\.net|riot|ubisoft|origin|gog|minecraft|roblox/i],
    ["Media", /spotify|music|vlc|video|photo|media|player|obs|audacity|camera|paint|gimp|krita|blender|adobe|premiere|photoshop|davinci/i],
    ["Social", /discord|teams|slack|zoom|telegram|whatsapp|skype|signal|mail|outlook|thunderbird/i],
    ["Office", /word|excel|powerpoint|onenote|office|libreoffice|acrobat|pdf|notion|obsidian|calendar/i],
    ["Utilities", /settings|control panel|calculator|clock|snip|task manager|explorer|7-zip|winrar|everything|uninstall|update|manager|tool|utility/i],
  ];
  const categoryOf = (a: App) => CATEGORIES.find(([, re]) => re.test(a.name) || (a.exe && re.test(a.exe)))?.[0] ?? "Other";

  // Arranged cells: saved order first, then new apps alphabetically.
  const cells = $derived.by<Cell[]>(() => {
    const inFolder = new Set(folders.flatMap((f) => f.apps));
    const hide = new Set(hidden);
    const out: Cell[] = [];
    const seen = new Set<string>();
    for (const id of order) {
      const f = folders.find((x) => x.id === id);
      if (f) {
        const fa = f.apps.map((x) => byId.get(x)).filter((x): x is App => !!x && !hide.has(x.id));
        if (fa.length) out.push({ kind: "folder", folder: f, apps: fa });
        seen.add(id);
        continue;
      }
      const a = byId.get(id);
      if (a && !inFolder.has(id) && !hide.has(id) && !seen.has(id)) {
        out.push({ kind: "app", app: a });
        seen.add(id);
      }
    }
    for (const f of folders) {
      if (seen.has(f.id)) continue;
      const fa = f.apps.map((x) => byId.get(x)).filter((x): x is App => !!x && !hide.has(x.id));
      if (fa.length) out.push({ kind: "folder", folder: f, apps: fa });
    }
    const rest = apps
      .filter((a) => !seen.has(a.id) && !inFolder.has(a.id) && !hide.has(a.id))
      .sort((a, b) => a.name.localeCompare(b.name));
    for (const a of rest) out.push({ kind: "app", app: a });
    return out;
  });

  const cellId = (c: Cell) => (c.kind === "app" ? c.app.id : c.folder.id);
  const cellName = (c: Cell) => (c.kind === "app" ? c.app.name : c.folder.name);

  // Search flattens folders and ranks by where the match starts.
  const results = $derived.by<Cell[]>(() => {
    const q = query.trim().toLowerCase();
    if (!q) return [];
    const hide = new Set(hidden);
    return apps
      .filter((a) => !hide.has(a.id))
      .map((a) => ({ a, i: a.name.toLowerCase().indexOf(q), w: a.name.toLowerCase().split(/\s+/).some((w) => w.startsWith(q)) }))
      .filter((x) => x.i >= 0)
      .sort((x, y) => Number(y.w) - Number(x.w) || x.i - y.i || x.a.name.localeCompare(y.a.name))
      .map((x) => ({ kind: "app", app: x.a }) as Cell);
  });

  const grouped = $derived.by(() => {
    if (!lp?.byCategory || query) return null;
    const m = new Map<string, App[]>();
    for (const c of cells) {
      const list = c.kind === "app" ? [c.app] : c.apps;
      for (const a of list) {
        const k = categoryOf(a);
        if (!m.has(k)) m.set(k, []);
        m.get(k)!.push(a);
      }
    }
    return [...m.entries()].sort((a, b) => (a[0] === "Other" ? 1 : b[0] === "Other" ? -1 : a[0].localeCompare(b[0])));
  });

  const size = $derived(lp?.iconSize ?? 72);
  const cols = $derived(Math.max(4, Math.min(lp?.columns ?? 7, Math.floor((vw - 120) / (size + 64)))));
  const rows = $derived(Math.max(2, Math.floor((vh - 230) / (size + 54))));
  const perPage = $derived(cols * rows);
  const list = $derived(query ? results : cells);
  const pages = $derived(Math.max(1, Math.ceil(list.length / perPage)));
  const pageCells = $derived(list.slice(page * perPage, page * perPage + perPage));
  const chunks = $derived(Array.from({ length: pages }, (_, p) => list.slice(p * perPage, (p + 1) * perPage)));
  const folderCell = $derived(cells.find((c) => c.kind === "folder" && c.folder.id === openFolder) as Extract<Cell, { kind: "folder" }> | undefined);

  async function save() {
    await call("launchpad_save", { order: $state.snapshot(order), folders: $state.snapshot(folders), hidden: $state.snapshot(hidden) });
  }

  function syncFromSettings() {
    if (!lp) return;
    order = [...lp.order];
    folders = lp.folders.map((f) => ({ ...f, apps: [...f.apps] }));
    hidden = [...lp.hidden];
  }

  function close() {
    shown = false;
    setTimeout(() => call("launchpad_hide"), 160);
  }

  function launch(a: App) {
    shown = false;
    call("launch_app", { target: a.target });
  }

  function activate(c: Cell) {
    if (c.kind === "app") launch(c.app);
    else openFolder = c.folder.id;
  }

  // ------------------------------------------------------------- arranging

  function currentOrder(): string[] {
    return cells.map(cellId);
  }

  function moveBefore(id: string, target: string) {
    const o = currentOrder().filter((x) => x !== id);
    const i = o.indexOf(target);
    o.splice(i < 0 ? o.length : i, 0, id);
    // Pulling an app out of a folder.
    folders = folders.map((f) => ({ ...f, apps: f.apps.filter((x) => x !== id) }));
    order = o;
    save();
  }

  function combine(id: string, target: string) {
    if (id === target) return;
    const tf = folders.find((f) => f.id === target);
    const dragFolder = folders.find((f) => f.id === id);
    if (dragFolder) return moveBefore(id, target);
    folders = folders.map((f) => ({ ...f, apps: f.apps.filter((x) => x !== id) }));
    if (tf) {
      tf.apps.push(id);
      folders = [...folders];
      order = currentOrder();
    } else {
      const o = currentOrder();
      const fid = `folder-${Date.now().toString(36)}`;
      const ta = byId.get(target);
      const name = ta ? categoryOf(ta) : "Folder";
      folders = [...folders, { id: fid, name: name === "Other" ? "Folder" : name, apps: [target, id] }];
      order = o.map((x) => (x === target ? fid : x)).filter((x) => x !== id);
    }
    save();
  }

  function onDrop(e: DragEvent, target: string) {
    e.preventDefault();
    const id = dragId;
    dragId = null;
    overId = null;
    if (!id || id === target) return;
    // Dropping on the middle of an icon makes a folder; on its edge, moves.
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const edge = Math.abs(e.clientX - (r.left + r.width / 2)) > r.width * 0.3;
    if (edge) moveBefore(id, target);
    else combine(id, target);
  }

  function hideApp(id: string) {
    hidden = [...hidden, id];
    menu = null;
    save();
  }

  function removeFromFolder(id: string) {
    folders = folders.map((f) => ({ ...f, apps: f.apps.filter((x) => x !== id) }));
    order = [...currentOrder(), id];
    menu = null;
    save();
  }

  function resetLayout() {
    order = [];
    folders = [];
    hidden = [];
    menu = null;
    save();
  }

  // --------------------------------------------------------------- keyboard

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      if (menu) menu = null;
      else if (openFolder) openFolder = null;
      else if (query) query = "";
      else close();
      return;
    }
    const n = pageCells.length;
    if (!n) return;
    const move = (d: number) => {
      let i = sel + d;
      if (i < 0 && page > 0) {
        page--;
        i = perPage - 1;
      } else if (i >= n && page < pages - 1) {
        page++;
        i = 0;
      }
      sel = Math.max(0, Math.min(i, list.slice(page * perPage, page * perPage + perPage).length - 1));
    };
    if (e.key === "ArrowRight") move(1);
    else if (e.key === "ArrowLeft") move(-1);
    else if (e.key === "ArrowDown") move(cols);
    else if (e.key === "ArrowUp") move(-cols);
    else if (e.key === "PageDown") page = Math.min(pages - 1, page + 1);
    else if (e.key === "PageUp") page = Math.max(0, page - 1);
    else if (e.key === "Enter") {
      const c = pageCells[sel];
      if (c) activate(c);
    } else return;
    e.preventDefault();
  }

  let wheelLock = 0;
  function wheel(e: WheelEvent) {
    if (openFolder) return;
    const now = performance.now();
    if (now < wheelLock || Math.abs(e.deltaY) + Math.abs(e.deltaX) < 8) return;
    wheelLock = now + 420;
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    page = Math.max(0, Math.min(pages - 1, page + (d > 0 ? 1 : -1)));
  }

  $effect(() => {
    void query;
    page = 0;
    sel = 0;
  });

  async function opened() {
    syncFromSettings();
    query = "";
    page = 0;
    sel = 0;
    openFolder = null;
    menu = null;
    shown = false;
    apps = (await call<App[]>("apps_list")).filter(isApp);
    await tick();
    requestAnimationFrame(() => (shown = true));
    searchEl?.focus();
  }

  onMount(() => {
    opened();
    on("launchpad-open", opened);
    const r = () => {
      vw = window.innerWidth;
      vh = window.innerHeight;
    };
    window.addEventListener("resize", r);
    return () => window.removeEventListener("resize", r);
  });
</script>

<svelte:window onkeydown={key} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="pad"
  class:shown
  onclick={(e) => {
    if (e.target === e.currentTarget || (e.target as HTMLElement).classList.contains("page") || (e.target as HTMLElement).classList.contains("strip")) close();
  }}
  onwheel={wheel}
>
  <div class="search">
    <Icon name="search" size={14} />
    <input bind:this={searchEl} bind:value={query} placeholder="Search" spellcheck="false" />
  </div>

  {#if grouped}
    <div class="groups scroll">
      {#each grouped as [cat, list] (cat)}
        <section>
          <h3>{cat}</h3>
          <div class="row" style:--size="{size}px">
            {#each list as a (a.id)}
              <button class="tile" onclick={() => launch(a)}>
                <img src={iconUrl(a.target, 128)} alt="" draggable="false" />
                <span>{a.name}</span>
              </button>
            {/each}
          </div>
        </section>
      {/each}
    </div>
  {:else}
    <div class="grid" bind:this={gridEl} style:--cols={cols} style:--size="{size}px">
      <!-- Every page stays loaded side by side; switching slides the strip.
           (Rebuilding a page and fading it in could leave a transparent
           window blank.) -->
      <div class="strip" style:transform="translateX({-page * 100}%)">
        {#each chunks as chunk, pi (pi)}
        <div class="page" aria-hidden={pi !== page}>
          {#each chunk as c, i (cellId(c))}
            {@const id = cellId(c)}
            <button
              class="tile"
              tabindex={pi === page ? 0 : -1}
              class:sel={pi === page && i === sel && query !== ""}
              class:over={overId === id}
              class:dragging={dragId === id}
              draggable={!query}
              title={cellName(c)}
              onclick={() => activate(c)}
              oncontextmenu={(e) => {
                e.preventDefault();
                menu = { x: e.clientX, y: e.clientY, id };
              }}
              ondragstart={(e) => {
                dragId = id;
                e.dataTransfer?.setData("text/plain", id);
              }}
              ondragend={() => {
                dragId = null;
                overId = null;
              }}
              ondragover={(e) => {
                e.preventDefault();
                overId = id;
              }}
              ondragleave={() => overId === id && (overId = null)}
              ondrop={(e) => onDrop(e, id)}
            >
              {#if c.kind === "app"}
                <img src={iconUrl(c.app.target, 128)} alt="" draggable="false" />
              {:else}
                <div class="folder-icon">
                  {#each c.apps.slice(0, 9) as fa (fa.id)}
                    <img src={iconUrl(fa.target, 64)} alt="" draggable="false" />
                  {/each}
                </div>
              {/if}
              <span>{cellName(c)}</span>
            </button>
          {/each}
        </div>
        {/each}
      </div>
    </div>

    {#if pages > 1}
      <div class="dots">
        {#each Array(pages) as _, i}
          <button class="dot" class:on={i === page} aria-label="Page {i + 1}" onclick={() => (page = i)}></button>
        {/each}
      </div>
    {/if}
    {#if query && !results.length}
      <div class="empty">No apps match “{query}”.</div>
    {/if}
  {/if}

  {#if folderCell}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="folder-scrim" onclick={(e) => e.target === e.currentTarget && (openFolder = null)}>
      <div class="folder glass" style:--size="{size}px">
        {#if renaming}
          <input
            class="field name-edit"
            value={folderCell.folder.name}
            onkeydown={(e) => {
              if (e.key === "Enter") (e.currentTarget as HTMLInputElement).blur();
              e.stopPropagation();
            }}
            onblur={(e) => {
              const v = (e.currentTarget as HTMLInputElement).value.trim();
              if (v) {
                folders = folders.map((f) => (f.id === folderCell!.folder.id ? { ...f, name: v } : f));
                save();
              }
              renaming = false;
            }}
          />
        {:else}
          <button class="name" title="Rename" onclick={() => (renaming = true)}>{folderCell.folder.name}</button>
        {/if}
        <div class="folder-grid">
          {#each folderCell.apps as a (a.id)}
            <button
              class="tile"
              onclick={() => launch(a)}
              oncontextmenu={(e) => {
                e.preventDefault();
                menu = { x: e.clientX, y: e.clientY, id: a.id };
              }}
            >
              <img src={iconUrl(a.target, 128)} alt="" draggable="false" />
              <span>{a.name}</span>
            </button>
          {/each}
        </div>
      </div>
    </div>
  {/if}

  {#if menu}
    {@const inFolder = folders.some((f) => f.apps.includes(menu!.id))}
    {@const isFolder = folders.some((f) => f.id === menu!.id)}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="menu-scrim" onclick={() => (menu = null)}>
      <div class="menu glass" style:left="{menu.x}px" style:top="{menu.y}px">
        {#if isFolder}
          <button
            onclick={() => {
              const id = menu!.id;
              const f = folders.find((x) => x.id === id);
              folders = folders.filter((x) => x.id !== id);
              order = currentOrder().flatMap((x) => (x === id ? (f?.apps ?? []) : [x]));
              menu = null;
              save();
            }}>Ungroup folder</button
          >
        {:else}
          {#if inFolder}<button onclick={() => removeFromFolder(menu!.id)}>Remove from folder</button>{/if}
          <button
            onclick={() => {
              const a = byId.get(menu!.id);
              if (a) call("dock_pin", { target: a.target, label: a.name });
              menu = null;
            }}>Keep in Dock</button
          >
          <button onclick={() => hideApp(menu!.id)}>Hide from Launchpad</button>
        {/if}
        <div class="sep"></div>
        <button onclick={resetLayout}>Reset layout</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .pad {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding-top: 48px;
    background: rgb(var(--glass-rgb) / calc(var(--panel-a) * 0.72));
    opacity: 0;
    transform: scale(1.06);
    transition:
      opacity calc(0.22s * var(--speed)) var(--ease),
      transform calc(0.32s * var(--speed)) var(--ease-out);
  }
  .pad.shown {
    opacity: 1;
    transform: none;
  }
  :global(:root[data-preview]) .pad {
    backdrop-filter: blur(30px) saturate(1.6);
  }
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 260px;
    height: 32px;
    padding: 0 12px;
    border-radius: 10px;
    background: var(--fill-2);
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
    color: var(--text-2);
  }
  .search input {
    flex: 1;
    border: 0;
    background: transparent;
    outline: none;
    color: var(--text);
    user-select: text;
  }
  .grid {
    flex: 1;
    width: 100%;
    min-height: 0;
    overflow: hidden;
    padding: 26px 0 0;
  }
  .strip {
    display: flex;
    height: 100%;
    transition: transform calc(0.38s * var(--speed)) var(--ease-out);
  }
  .page {
    flex: 0 0 100%;
    display: grid;
    grid-template-columns: repeat(var(--cols), calc(var(--size) + 56px));
    gap: 18px 8px;
    justify-content: center;
    align-content: center;
  }
  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 6px 2px;
    border: 0;
    border-radius: 14px;
    background: transparent;
    transition:
      transform calc(0.2s * var(--speed)) var(--ease),
      background calc(0.15s * var(--speed));
  }
  .tile img {
    width: var(--size);
    height: var(--size);
    object-fit: contain;
    filter: drop-shadow(0 6px 10px rgb(0 0 0 / 0.28));
    pointer-events: none;
  }
  .tile span {
    max-width: calc(var(--size) + 50px);
    font-size: 12px;
    font-weight: 500;
    text-align: center;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-shadow: 0 1px 4px rgb(0 0 0 / 0.3);
  }
  .tile:hover img {
    transform: scale(1.04);
  }
  .tile:active {
    transform: scale(0.94);
  }
  .tile.sel {
    background: var(--fill-2);
  }
  .tile.over {
    background: rgb(var(--accent-rgb) / 0.22);
  }
  .tile.dragging {
    opacity: 0.35;
  }
  .folder-icon {
    width: var(--size);
    height: var(--size);
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 3px;
    padding: 8px;
    border-radius: 22%;
    background: var(--fill-3);
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
  }
  .folder-icon img {
    width: 100%;
    height: auto;
    filter: none;
  }
  .dots {
    display: flex;
    gap: 9px;
    padding: 16px 0 40px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border: 0;
    border-radius: 50%;
    background: var(--fill-3);
    padding: 0;
  }
  .dot.on {
    background: var(--text);
  }
  .empty {
    position: absolute;
    top: 45%;
    color: var(--text-2);
    font-size: 15px;
  }
  .groups {
    flex: 1;
    width: min(1100px, 92vw);
    padding: 20px 0 60px;
  }
  .groups h3 {
    margin: 18px 8px 8px;
    font-size: 13px;
    font-weight: 650;
    color: var(--text-2);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 4px;
  }
  .row .tile {
    width: calc(var(--size) + 56px);
  }
  .folder-scrim,
  .menu-scrim {
    position: fixed;
    inset: 0;
  }
  .folder-scrim {
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.18);
    animation: fade calc(0.18s * var(--speed));
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  .folder {
    width: min(720px, 86vw);
    padding: 18px 22px 24px;
    background: rgb(var(--glass-rgb) / var(--panel-a));
    animation: fade-up calc(0.26s * var(--speed)) var(--ease-out);
  }
  .name {
    display: block;
    margin: 0 auto 14px;
    border: 0;
    background: transparent;
    font-size: 20px;
    font-weight: 650;
  }
  .name-edit {
    display: block;
    margin: 0 auto 14px;
    text-align: center;
    font-size: 16px;
  }
  .folder-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, calc(var(--size) + 56px));
    justify-content: center;
    gap: 14px 4px;
    max-height: 60vh;
    overflow-y: auto;
  }
  .menu {
    position: fixed;
    min-width: 200px;
    padding: 5px;
    background: rgb(var(--glass-rgb) / var(--panel-a));
    border-radius: 10px;
  }
  .menu button {
    display: block;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }
  .menu button:hover {
    background: var(--accent);
    color: #fff;
  }
  .sep {
    height: 1px;
    margin: 4px 6px;
    background: var(--sep);
  }
</style>
