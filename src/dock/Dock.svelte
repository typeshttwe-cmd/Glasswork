<script lang="ts">
  import { onMount, tick } from "svelte";
  import { call, on, iconUrl, imageUrl, type DockItem, type DockWindow } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import Icon from "../lib/Icon.svelte";

  type Entry = {
    key: string;
    kind: DockItem["type"] | "running";
    label: string;
    icon: string | null;
    target: string | null;
    running: boolean;
    active: boolean;
    windows: DockWindow[];
    pinnedId: string | null;
  };

  const s = $derived(live.effective?.dock);
  const vertical = $derived(s?.position === "left" || s?.position === "right");
  const base = $derived(s?.iconSize ?? 52);
  const pad = $derived(Math.round(base * 0.16) + 2);
  const gap = $derived(Math.max(4, Math.round(base * 0.1)));
  const sepW = 13;

  let plateEl: HTMLDivElement | undefined = $state();
  let rowEl: HTMLDivElement | undefined = $state();
  let menuEl: HTMLDivElement | undefined = $state();
  let mouse = $state<number | null>(null); // position along the main axis, CSS px
  let scales = $state<number[]>([]);
  let hoverIndex = $state(-1);
  let shown = $state(true);
  let bouncing = $state<Record<string, number>>({});
  let menu = $state<{ index: number; entry: Entry } | null>(null);
  type StackFile = { name: string; path: string; dir: boolean; size: number };
  let stack = $state<{ index: number; entry: Entry; files: StackFile[]; error: string } | null>(null);
  let drag = $state<{ index: number; startX: number; startY: number; x: number; y: number; active: boolean; over: number; out: boolean } | null>(null);
  let hideTimer: number | undefined;
  // Smart hide: the front window overlaps the Dock (reported by Rust).
  let covered = $state(false);
  const autoHiding = $derived(!!s?.autohide || (!!s?.smartHide && covered));

  // Icon pack: PNG/ICO files named after the app (chrome.png, Spotify.ico).
  let packFiles = $state<string[]>([]);
  $effect(() => {
    const p = s?.iconPack ?? "";
    if (p) call<string[]>("icon_pack_list", { path: p }).then((l) => (packFiles = l));
    else packFiles = [];
  });
  function packIcon(target: string | undefined, label: string): string | null {
    if (!s?.iconPack || !packFiles.length) return null;
    const stem = (target ?? "").split(/[\\/!]/).pop()!.replace(/\.(exe|lnk|url)$/i, "").toLowerCase();
    for (const n of [stem, label.toLowerCase()]) {
      for (const ext of [".png", ".ico"]) {
        if (n && packFiles.includes(n + ext)) return imageUrl(s.iconPack.replace(/[\\/]$/, "") + "\\" + n + ext);
      }
    }
    return null;
  }

  const entries = $derived.by((): Entry[] => {
    if (!s) return [];
    const state = live.dock;
    const out: Entry[] = s.items.map((it) => {
      const st = state?.items.find((x) => x.id === it.id);
      let icon: string | null = null;
      if (it.customIcon) icon = imageUrl(it.customIcon);
      else if (it.type === "app" && it.target) icon = packIcon(it.target, it.label) ?? iconUrl(it.target, 256);
      else if ((it.type === "folder" || it.type === "stack") && it.path) icon = iconUrl(it.path, 256);
      else if (it.type === "trash") icon = iconUrl("::{645FF040-5081-101B-9F08-00AA002F954E}", 256, state?.trashFull ? "full" : "empty");
      return {
        key: it.id,
        kind: it.type,
        label: it.label,
        icon,
        target: it.target ?? it.path ?? null,
        running: !!st?.running,
        active: !!st?.active,
        windows: st?.windows ?? [],
        pinnedId: it.id,
      };
    });
    if (s.showRunning && state?.running.length) {
      // Running apps go before the folder/trash section, after a separator.
      const tailStart = out.findIndex((e) => e.kind === "separator" || e.kind === "folder" || e.kind === "stack" || e.kind === "trash");
      const running: Entry[] = state.running.map((r) => ({
        key: "run:" + r.key,
        kind: "running",
        label: r.label,
        icon: iconUrl(r.target || r.exe, 256),
        target: r.target || r.exe,
        running: true,
        active: r.active,
        windows: r.windows,
        pinnedId: null,
      }));
      const at = tailStart === -1 ? out.length : tailStart;
      out.splice(at, 0, ...running);
    }
    return out;
  });

  function baseSize(e: Entry) {
    return e.kind === "separator" ? sepW : base;
  }

  // ---------------------------------------------------- magnification

  let raf = 0;
  function animate() {
    cancelAnimationFrame(raf);
    const step = () => {
      const n = entries.length;
      const targets = new Array(n).fill(1);
      const mag = s?.magnification ? s.magnifyScale : 1;
      if (mouse !== null && mag > 1 && !drag?.active && !menu) {
        // Map the pointer to the unmagnified layout, then apply a smooth
        // cosine falloff over ~2.6 icon widths.
        const sizes = entries.map(baseSize);
        const total = sizes.reduce((a, b) => a + b, 0) + gap * (n - 1);
        const cur = currentLength();
        const t = cur > 0 ? Math.min(1, Math.max(0, (mouse - curStart()) / cur)) : 0.5;
        const bx = t * total;
        const radius = base * (s?.magnifyRange ?? 2.5);
        let acc = 0;
        for (let i = 0; i < n; i++) {
          const c = acc + sizes[i] / 2;
          acc += sizes[i] + gap;
          if (entries[i].kind === "separator") continue;
          const d = Math.abs(bx - c);
          if (d < radius) {
            const k = Math.cos((d / radius) * (Math.PI / 2));
            targets[i] = 1 + (mag - 1) * k * k;
          }
        }
      }
      let moving = false;
      const speed = 0.32 / Math.max(0.3, live.effective?.appearance.animationSpeed ?? 1);
      const next = targets.map((tg, i) => {
        const cur = scales[i] ?? 1;
        const v = cur + (tg - cur) * Math.min(1, speed);
        if (Math.abs(v - tg) > 0.002) moving = true;
        return Math.abs(v - tg) > 0.002 ? v : tg;
      });
      scales = next;
      syncPlate();
      if (moving) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  }

  function currentLength() {
    if (!rowEl) return 0;
    const r = rowEl.getBoundingClientRect();
    return vertical ? r.height - pad * 2 : r.width - pad * 2;
  }
  function curStart() {
    if (!rowEl) return 0;
    const r = rowEl.getBoundingClientRect();
    return (vertical ? r.top : r.left) + pad;
  }

  function onMove(e: PointerEvent) {
    mouse = vertical ? e.clientY : e.clientX;
    if (drag) dragMove(e);
    animate();
  }

  function onLeave() {
    mouse = null;
    hoverIndex = -1;
    animate();
    scheduleHide();
  }

  // ------------------------------------------------------- auto-hide

  function scheduleHide() {
    if (!autoHiding) return;
    clearTimeout(hideTimer);
    hideTimer = window.setTimeout(() => {
      if (!menu && !drag) {
        shown = false;
        tick().then(syncAll);
      }
    }, s?.autohideDelayMs ?? 350);
  }

  function reveal() {
    clearTimeout(hideTimer);
    if (!shown) {
      shown = true;
      tick().then(syncAll);
      setTimeout(syncAll, 380);
    }
  }

  $effect(() => {
    if (s && !autoHiding && !shown) {
      shown = true;
      tick().then(syncAll);
    }
  });

  // --------------------------------------------------- plate & regions

  let plateKey = "";
  function syncPlate() {
    if (!plateEl) return;
    const r = plateEl.getBoundingClientRect();
    const visible = shown && r.width > 2;
    // The native blur plate takes the corner radius the current style gives
    // the web plate, so both stay one shape.
    const css = parseFloat(getComputedStyle(plateEl).borderTopLeftRadius) || 0;
    const radius = Math.min(css, Math.min(r.height, r.width) / 2);
    const key = visible ? `${Math.round(r.left)},${Math.round(r.top)},${Math.round(r.width)},${Math.round(r.height)},${Math.round(radius)}` : "hidden";
    if (key === plateKey) return;
    plateKey = key;
    call("set_dock_plate", {
      rect: visible ? { x: r.left, y: r.top, w: r.width, h: r.height } : null,
      radius,
    });
  }

  function syncRegions() {
    if (!s) return;
    if (!shown && plateEl) {
      // A thin strip at the screen edge reveals the hidden dock.
      const r = plateEl.getBoundingClientRect();
      const W = window.innerWidth, H = window.innerHeight;
      const strip =
        s.position === "bottom"
          ? { x: W / 2 - Math.max(r.width, 300) / 2, y: H - 3, w: Math.max(r.width, 300), h: 3 }
          : s.position === "left"
            ? { x: 0, y: H / 2 - 150, w: 3, h: 300 }
            : { x: W - 3, y: H / 2 - 150, w: 3, h: 300 };
      reportRegions([], 0, [strip]);
      return;
    }
    // The plate plus the headroom magnified icons grow into.
    const els: (Element | undefined)[] = [plateEl, menuEl];
    const extra = [];
    if (plateEl && rowEl) {
      const p = plateEl.getBoundingClientRect();
      const grow = base * ((s.magnification ? s.magnifyScale : 1) - 1) + 30;
      if (s.position === "bottom") extra.push({ x: p.left, y: p.top - grow, w: p.width, h: grow });
      else if (s.position === "left") extra.push({ x: p.right, y: p.top, w: grow, h: p.height });
      else extra.push({ x: p.left - grow, y: p.top, w: grow, h: p.height });
    }
    reportRegions(els, 2, extra);
  }

  function syncAll() {
    syncPlate();
    syncRegions();
  }

  $effect(() => {
    // Re-sync whenever the layout inputs change.
    entries.length;
    base;
    s?.position;
    shown;
    menu;
    tick().then(syncAll);
  });

  // ---------------------------------------------------------- clicks

  async function click(e: Entry, i: number) {
    if (drag?.active) return;
    menu = null;
    if (stack) {
      const same = stack.index === i;
      stack = null;
      tick().then(syncAll);
      if (same) return;
    }
    if (e.kind === "running") {
      call("dock_focus_windows", { hwnds: e.windows.map((w) => w.hwnd) });
      return;
    }
    if (!e.pinnedId) return;
    const res = await call<string>("dock_click", { id: e.pinnedId }).catch(() => "error");
    if (res === "stack" && e.target) {
      try {
        const files = await call<StackFile[]>("dock_stack", { path: e.target });
        stack = { index: i, entry: e, files, error: "" };
      } catch (err) {
        stack = { index: i, entry: e, files: [], error: String(err) };
      }
      tick().then(syncAll);
      return;
    }
    if (res === "launched" && s?.launchAnimation !== "none") {
      bouncing = { ...bouncing, [e.key]: Date.now() };
      setTimeout(() => {
        const { [e.key]: _, ...rest } = bouncing;
        bouncing = rest;
      }, 2400);
    }
  }

  function openMenu(ev: MouseEvent, e: Entry, i: number) {
    ev.preventDefault();
    if (e.kind === "separator") return;
    menu = { index: i, entry: e };
    tick().then(syncAll);
  }

  async function menuAction(action: string, arg?: any) {
    const m = menu;
    menu = null;
    if (!m) return;
    const e = m.entry;
    switch (action) {
      case "focus":
        call("focus_window", { hwnd: arg });
        break;
      case "open":
        if (e.pinnedId) click(e, m.index);
        else if (e.target) call("open_target", { target: e.target });
        break;
      case "new":
        if (e.target) call("open_target", { target: e.target });
        break;
      case "reveal":
        if (e.target) call("reveal_path", { path: e.target });
        break;
      case "remove":
        if (e.pinnedId) call("dock_remove", { id: e.pinnedId });
        break;
      case "keep":
        if (e.target) call("dock_pin", { target: e.target, label: e.label });
        break;
      case "quit":
        if (e.target) call("dock_quit", { target: e.target });
        break;
      case "empty":
        call("empty_trash");
        break;
      case "settings":
        call("open_panel", { name: "dashboard", section: "dock" });
        break;
    }
  }

  // ------------------------------------------------------ drag & drop

  function pointerDown(ev: PointerEvent, i: number) {
    if (ev.button !== 0) return;
    drag = { index: i, startX: ev.clientX, startY: ev.clientY, x: ev.clientX, y: ev.clientY, active: false, over: i, out: false };
  }

  function dragMove(ev: PointerEvent) {
    if (!drag) return;
    drag.x = ev.clientX;
    drag.y = ev.clientY;
    if (!drag.active && Math.hypot(ev.clientX - drag.startX, ev.clientY - drag.startY) > 7) {
      const e = entries[drag.index];
      if (!e?.pinnedId) return;
      drag.active = true;
    }
    if (!drag.active || !rowEl) return;
    // Which slot is under the pointer?
    const kids = Array.from(rowEl.querySelectorAll<HTMLElement>(".slot"));
    let over = drag.index;
    kids.forEach((k, idx) => {
      const r = k.getBoundingClientRect();
      const c = vertical ? r.top + r.height / 2 : r.left + r.width / 2;
      const p = vertical ? ev.clientY : ev.clientX;
      if (p > c) over = idx;
    });
    drag.over = over;
    const plate = plateEl?.getBoundingClientRect();
    if (plate) {
      const dist =
        s?.position === "bottom" ? plate.top - ev.clientY : s?.position === "left" ? ev.clientX - plate.right : plate.left - ev.clientX;
      drag.out = dist > base * 1.2;
    }
  }

  function pointerUp() {
    const d = drag;
    drag = null;
    if (!d || !d.active) return;
    const e = entries[d.index];
    if (!e?.pinnedId) return;
    if (d.out) {
      call("dock_remove", { id: e.pinnedId });
      return;
    }
    const pinned = entries.filter((x) => x.pinnedId).map((x) => x.pinnedId!) as string[];
    const from = pinned.indexOf(e.pinnedId);
    const overEntry = entries[d.over];
    let to = overEntry?.pinnedId ? pinned.indexOf(overEntry.pinnedId) : pinned.length - 1;
    if (from === -1 || to === -1 || from === to) return;
    pinned.splice(from, 1);
    pinned.splice(to, 0, e.pinnedId);
    call("dock_reorder", { ids: pinned });
  }

  onMount(() => {
    const subs = [
      on<boolean>("dock-covered", (v) => {
        covered = v;
        // A window moved over the Dock: slide away unless the pointer is on it.
        if (v && mouse === null) tick().then(scheduleHide);
      }),
      on<boolean>("hover", (inside) => {
        if (inside) reveal();
        else {
          onLeave();
          if (!drag) {
            menu = null;
            stack = null;
          }
        }
      }),
      on("relayout", () => tick().then(() => {
        plateKey = "";
        syncAll();
      })),
    ];
    window.addEventListener("pointerup", pointerUp);
    window.addEventListener("resize", () => {
      plateKey = "";
      syncAll();
    });
    if (s?.autohide) shown = false;
    call<boolean>("dock_covered").then((v) => (covered = v));
    setTimeout(syncAll, 50);
    setTimeout(syncAll, 600);
    return () => subs.forEach((p) => p.then((u) => u()));
  });

  const iconPx = (i: number) => (entries[i]?.kind === "separator" ? sepW : base * (scales[i] ?? 1));
</script>

{#if s}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="stage {s.position} theme-{s.theme}"
    class:hidden={!shown}
    style="--base:{base}px;--pad:{pad}px;--gap:{gap}px;--margin:{s.margin}px"
    onpointermove={onMove}
    onpointerleave={onLeave}
    onpointerenter={reveal}
  >
    <div class="dock" bind:this={rowEl}>
      <div class="plate" bind:this={plateEl}></div>
      {#each entries as e, i (e.key)}
        {@const px = iconPx(i)}
        {#if e.kind === "separator"}
          <div class="slot sep" style={vertical ? `height:${sepW}px` : `width:${sepW}px`}><i></i></div>
        {:else}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div
            class="slot"
            class:dragging={drag?.active && drag.index === i}
            class:drop-before={drag?.active && drag.over === i && drag.index !== i}
            style={vertical ? `height:${px}px;width:${base}px` : `width:${px}px;height:${base}px`}
            onpointerenter={() => (hoverIndex = i)}
            onpointerdown={(ev) => pointerDown(ev, i)}
            onclick={() => click(e, i)}
            oncontextmenu={(ev) => openMenu(ev, e, i)}
            role="button"
            tabindex="-1"
          >
            <div
              class="tile"
              class:bounce={bouncing[e.key] && s.launchAnimation === "bounce"}
              class:pulse={bouncing[e.key] && s.launchAnimation === "pulse"}
              style="width:{px}px;height:{px}px"
            >
              {#if e.kind === "launcher" && !e.icon}
                <div class="launcher"><Icon name="search" size={px * 0.46} /></div>
              {:else if e.kind === "launchpad" && !e.icon}
                <div class="launcher pad"><Icon name="launcher" size={px * 0.5} /></div>
              {:else if e.icon}
                <img src={e.icon} alt="" draggable="false" />
              {:else}
                <div class="launcher generic"><Icon name="app" size={px * 0.5} /></div>
              {/if}
            </div>
            {#if s.showIndicators && e.running}
              <span class="dot" class:active={e.active}></span>
            {/if}
            {#if s.labels && hoverIndex === i && !menu && !drag?.active}
              <div class="label">{e.label}</div>
            {/if}
          </div>
        {/if}
      {/each}
    </div>

    {#if drag?.active}
      {@const e = entries[drag.index]}
      <div class="ghost" class:out={drag.out} style="left:{drag.x - base / 2}px;top:{drag.y - base / 2}px;width:{base}px;height:{base}px">
        {#if e?.icon}<img src={e.icon} alt="" />{:else}<div class="launcher"><Icon name="launcher" size={base * 0.5} /></div>{/if}
        {#if drag.out}<span class="poof">Remove</span>{/if}
      </div>
    {/if}

    {#if stack}
      {@const slot = rowEl?.querySelectorAll(".slot")[stack.index]?.getBoundingClientRect()}
      {#if slot}
        <div
          class="menu stack glass"
          bind:this={menuEl}
          style={s.position === "bottom"
            ? `left:${Math.max(8, Math.min(window.innerWidth - 428, slot.left + slot.width / 2 - 210))}px;bottom:${window.innerHeight - slot.top + 10}px`
            : s.position === "left"
              ? `left:${slot.right + 12}px;top:${Math.max(8, Math.min(window.innerHeight - 300, slot.top - 120))}px`
              : `right:${window.innerWidth - slot.left + 12}px;top:${Math.max(8, Math.min(window.innerHeight - 300, slot.top - 120))}px`}
        >
          <div class="stack-head">
            <span>{stack.entry.label}</span>
            <button class="open-all" onclick={() => { const p = stack!.entry.target; stack = null; if (p) call("open_target", { target: p }); tick().then(syncAll); }}>Open in Explorer</button>
          </div>
          {#if stack.error}
            <div class="stack-empty">{stack.error}</div>
          {:else if !stack.files.length}
            <div class="stack-empty">This folder is empty.</div>
          {:else}
            <div class="stack-grid">
              {#each stack.files.slice(0, 10) as f (f.path)}
                <button class="stack-file" title={f.name} onclick={() => { stack = null; call("open_target", { target: f.path }); tick().then(syncAll); }}>
                  <img src={iconUrl(f.path, 96)} alt="" draggable="false" />
                  <span>{f.name}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    {/if}

    {#if menu}
      {@const e = menu.entry}
      {@const slot = rowEl?.querySelectorAll(".slot")[menu.index]?.getBoundingClientRect()}
      {#if slot}
        <div
          class="menu glass"
          bind:this={menuEl}
          style={s.position === "bottom"
            ? `left:${Math.max(8, Math.min(window.innerWidth - 248, slot.left + slot.width / 2 - 120))}px;bottom:${window.innerHeight - slot.top + 10}px`
            : s.position === "left"
              ? `left:${slot.right + 12}px;top:${Math.max(8, slot.top)}px`
              : `right:${window.innerWidth - slot.left + 12}px;top:${Math.max(8, slot.top)}px`}
        >
          {#if e.windows.length}
            {#each e.windows.slice(0, 5) as w}
              <button onclick={() => menuAction("focus", w.hwnd)}><Icon name="window" size={14} /><span>{w.title}</span></button>
            {/each}
            <hr />
          {/if}
          {#if e.kind === "trash"}
            <button onclick={() => menuAction("open")}>Open</button>
            <button onclick={() => menuAction("empty")}>Empty Recycle Bin…</button>
          {:else if e.kind === "launcher"}
            <button onclick={() => menuAction("open")}>Open Spotlight</button>
          {:else if e.kind === "launchpad"}
            <button onclick={() => menuAction("open")}>Open Launchpad</button>
          {:else if e.kind === "stack"}
            <button onclick={() => menuAction("open")}>Show Stack</button>
            <button onclick={() => menuAction("reveal")}>Open in Explorer</button>
          {:else if e.kind === "folder"}
            <button onclick={() => menuAction("open")}>Open</button>
            <button onclick={() => menuAction("reveal")}>Show in Explorer</button>
          {:else}
            <button onclick={() => menuAction(e.running ? "new" : "open")}>{e.running ? "New Window" : "Open"}</button>
            {#if e.target && /[a-z]:\\/i.test(e.target)}<button onclick={() => menuAction("reveal")}>Show in Explorer</button>{/if}
            {#if e.kind === "running"}<button onclick={() => menuAction("keep")}>Keep in Dock</button>{/if}
          {/if}
          {#if e.pinnedId}<button onclick={() => menuAction("remove")}>Remove from Dock</button>{/if}
          {#if e.running}
            <hr />
            <button class="danger" onclick={() => menuAction("quit")}>Quit</button>
          {/if}
          <hr />
          <button onclick={() => menuAction("settings")}><Icon name="gear" size={14} /><span>Dock Settings…</span></button>
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .stage {
    position: fixed;
    inset: 0;
    display: flex;
    pointer-events: none;
  }
  .stage.bottom {
    align-items: flex-end;
    justify-content: center;
  }
  .stage.left {
    align-items: center;
    justify-content: flex-start;
  }
  .stage.right {
    align-items: center;
    justify-content: flex-end;
  }
  .dock {
    position: relative;
    display: flex;
    align-items: flex-end;
    gap: var(--gap);
    padding: var(--pad);
    pointer-events: auto;
    transition: transform calc(0.42s * var(--speed)) var(--ease);
  }
  .bottom .dock {
    margin-bottom: var(--margin);
  }
  .left .dock,
  .right .dock {
    flex-direction: column;
  }
  .left .dock {
    margin-left: var(--margin);
    align-items: flex-start;
  }
  .right .dock {
    margin-right: var(--margin);
    align-items: flex-end;
  }
  .stage.hidden.bottom .dock {
    transform: translateY(calc(100% + var(--margin) + 8px));
  }
  .stage.hidden.left .dock {
    transform: translateX(calc(-100% - var(--margin) - 8px));
  }
  .stage.hidden.right .dock {
    transform: translateX(calc(100% + var(--margin) + 8px));
  }

  /* The web half of the dock glass: the DWM plate below supplies the real
     blur; this layer adds the refraction rim and inner light. */
  .plate {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: calc(var(--base) + var(--pad) * 2);
    border-radius: calc(var(--base) * 0.3 + 2px);
    pointer-events: none;
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / calc(0.25 + 0.3 * var(--refraction))),
      inset 0 0 0 0.5px rgb(255 255 255 / 0.22),
      0 0 0 0.5px rgb(0 0 0 / 0.18);
    background: linear-gradient(180deg, rgb(255 255 255 / calc(0.1 * var(--refraction))), transparent 55%);
  }
  .left .plate,
  .right .plate {
    top: 0;
    bottom: 0;
    height: auto;
    width: calc(var(--base) + var(--pad) * 2);
  }
  .left .plate {
    left: 0;
    right: auto;
  }
  .right .plate {
    right: 0;
    left: auto;
  }
  .plate::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    padding: 1px;
    background: linear-gradient(
      100deg,
      rgb(255 255 255 / calc(0.45 * var(--refraction))),
      rgb(255 255 255 / 0.06) 30%,
      rgb(255 255 255 / 0.04) 70%,
      rgb(255 255 255 / calc(0.35 * var(--refraction)))
    );
    -webkit-mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
  }
  /* Desktop styles. */
  :global(:root[data-style="caelestia"]) .plate {
    border-radius: 999px;
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.16),
      inset 0 1px 0 rgb(255 255 255 / 0.22),
      0 10px 30px -12px rgb(0 0 0 / 0.45);
    background: linear-gradient(180deg, rgb(var(--tone-1-rgb) / 0.1), transparent 70%);
  }
  :global(:root[data-style="caelestia"]) .launcher {
    background:
      linear-gradient(180deg, rgb(255 255 255 / 0.3), transparent 50%),
      linear-gradient(160deg, rgb(var(--tone-1-rgb)), rgb(var(--tone-2-rgb)) 60%, rgb(var(--tone-3-rgb)));
    color: #1d1b26;
  }
  :global(:root[data-style="serpantinum"]) .plate {
    border-radius: 8px;
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.08),
      0 12px 30px -12px rgb(0 0 0 / 0.7);
    background: rgb(10 10 12 / 0.35);
  }
  :global(:root[data-style="serpantinum"]) .plate::before {
    display: none;
  }
  :global(:root[data-style="serpantinum"]) .launcher {
    border-radius: 6px;
    background: linear-gradient(160deg, #2a2620, #141416);
    color: rgb(var(--tone-1-rgb));
    box-shadow: inset 0 0 0 1px rgb(var(--tone-1-rgb) / 0.35);
  }
  .theme-clear .plate {
    box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.3);
  }

  .slot {
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    flex: none;
    z-index: 1;
  }
  .left .slot,
  .right .slot {
    align-items: center;
  }
  .left .slot {
    justify-content: flex-start;
  }
  .right .slot {
    justify-content: flex-end;
  }
  .slot.dragging {
    opacity: 0.25;
  }
  .slot.drop-before::before {
    content: "";
    position: absolute;
    left: calc(var(--gap) / -2 - 1px);
    bottom: 8%;
    width: 2px;
    height: 84%;
    border-radius: 1px;
    background: var(--accent);
  }
  .tile {
    flex: none;
    transform-origin: bottom center;
    filter: drop-shadow(0 3px 5px rgb(0 0 0 / 0.28));
  }
  .tile img {
    width: 100%;
    height: 100%;
    display: block;
    -webkit-user-drag: none;
  }
  .launcher {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    border-radius: 23%;
    color: #fff;
    background:
      linear-gradient(180deg, rgb(255 255 255 / 0.35), transparent 50%),
      linear-gradient(160deg, #6e8bff, #a259ff 60%, #ff6bcb);
    box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.4);
  }
  .launcher.pad {
    background:
      linear-gradient(180deg, rgb(255 255 255 / 0.3), transparent 50%),
      linear-gradient(160deg, #8e9aaf, #4a5163);
  }
  .menu.stack {
    width: 420px;
    max-width: none;
    padding: 10px;
  }
  .stack-head {
    position: relative;
    z-index: 3;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 4px 8px;
    font-weight: 650;
  }
  .menu .open-all {
    width: auto;
    height: 22px;
    padding: 0 9px;
    border-radius: 11px;
    background: var(--fill-2);
    font-size: 11.5px;
  }
  .stack-grid {
    position: relative;
    z-index: 3;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 4px;
  }
  .menu .stack-file {
    flex-direction: column;
    height: auto;
    gap: 5px;
    padding: 6px 2px;
    border-radius: 8px;
  }
  .stack-file img {
    width: 48px;
    height: 48px;
    object-fit: contain;
  }
  .stack-file span {
    max-width: 100%;
    font-size: 11px;
    text-align: center;
  }
  .stack-empty {
    position: relative;
    z-index: 3;
    padding: 18px;
    text-align: center;
    color: var(--text-2);
  }
  .launcher.generic {
    background: linear-gradient(180deg, #9aa3b5, #5d6577);
  }
  .bounce {
    animation: bounce 0.62s var(--ease) 3;
  }
  .left .bounce {
    transform-origin: left center;
    animation-name: bounce-x;
  }
  .right .bounce {
    transform-origin: right center;
    animation-name: bounce-xr;
  }
  @keyframes bounce {
    0%,
    100% {
      transform: translateY(0);
    }
    40% {
      transform: translateY(calc(var(--base) * -0.55));
    }
  }
  @keyframes bounce-x {
    0%,
    100% {
      transform: translateX(0);
    }
    40% {
      transform: translateX(calc(var(--base) * 0.55));
    }
  }
  @keyframes bounce-xr {
    0%,
    100% {
      transform: translateX(0);
    }
    40% {
      transform: translateX(calc(var(--base) * -0.55));
    }
  }
  .pulse {
    animation: dock-pulse 0.8s ease-in-out 3;
  }
  @keyframes dock-pulse {
    50% {
      opacity: 0.45;
      transform: scale(0.92);
    }
  }
  .dot {
    position: absolute;
    bottom: calc(var(--pad) * -1 + 2px);
    left: 50%;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.55);
    box-shadow: 0 0 3px rgb(0 0 0 / 0.4);
  }
  :global(:root[data-theme="light"]) .dot {
    background: rgb(0 0 0 / 0.55);
    box-shadow: none;
  }
  .dot.active {
    background: rgb(255 255 255 / 0.95);
  }
  :global(:root[data-theme="light"]) .dot.active {
    background: rgb(0 0 0 / 0.85);
  }
  /* Caelestia: the front app's indicator stretches into a pastel pill. */
  :global(:root[data-style="caelestia"]) .dot.active {
    width: 12px;
    margin-left: -6px;
    border-radius: 99px;
    background: rgb(var(--tone-1-rgb));
  }
  /* Serpantinum: sharp bars, amber for the app in front. */
  :global(:root[data-style="serpantinum"]) .dot {
    width: 8px;
    height: 2px;
    margin-left: -4px;
    border-radius: 0;
    box-shadow: none;
    background: rgb(var(--tone-2-rgb) / 0.8);
  }
  :global(:root[data-style="serpantinum"]) .dot.active {
    width: 14px;
    margin-left: -7px;
    background: rgb(var(--tone-1-rgb));
  }
  .left .dot {
    bottom: auto;
    top: 50%;
    left: calc(var(--pad) * -1 + 2px);
    margin: -2px 0 0;
  }
  .right .dot {
    bottom: auto;
    top: 50%;
    left: auto;
    right: calc(var(--pad) * -1 + 2px);
    margin: -2px 0 0;
  }
  .sep {
    display: flex;
    align-items: center;
    justify-content: center;
    align-self: stretch;
  }
  .sep i {
    width: 1px;
    height: 70%;
    margin-bottom: 0;
    align-self: center;
    background: rgb(255 255 255 / 0.3);
    box-shadow: 0.5px 0 0 rgb(0 0 0 / 0.12);
  }
  .left .sep i,
  .right .sep i {
    width: 70%;
    height: 1px;
  }
  :global(:root[data-theme="light"]) .sep i {
    background: rgb(0 0 0 / 0.2);
  }
  .label {
    position: absolute;
    bottom: calc(100% + 14px);
    left: 50%;
    transform: translateX(-50%);
    padding: 5px 11px;
    border-radius: 8px;
    white-space: nowrap;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    background: rgb(var(--glass-rgb) / 0.88);
    box-shadow:
      0 6px 18px -4px rgb(0 0 0 / 0.35),
      inset 0 0.5px 0 rgb(255 255 255 / 0.3),
      0 0 0 0.5px var(--stroke-2);
    pointer-events: none;
    animation: fade-up calc(0.16s * var(--speed)) var(--ease-out);
  }
  .left .label {
    bottom: auto;
    left: calc(100% + 16px);
    top: 50%;
    transform: translateY(-50%);
  }
  .right .label {
    bottom: auto;
    left: auto;
    right: calc(100% + 16px);
    top: 50%;
    transform: translateY(-50%);
  }
  .ghost {
    position: fixed;
    pointer-events: none;
    z-index: 10;
    filter: drop-shadow(0 8px 16px rgb(0 0 0 / 0.35));
    transition: opacity 0.2s, transform 0.2s;
  }
  .ghost img {
    width: 100%;
    height: 100%;
  }
  .ghost.out {
    opacity: 0.7;
    transform: scale(0.85);
  }
  .poof {
    position: absolute;
    top: -26px;
    left: 50%;
    transform: translateX(-50%);
    padding: 3px 8px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 600;
    color: #fff;
    background: rgb(255 69 58 / 0.9);
  }
  .menu {
    position: fixed;
    min-width: 200px;
    max-width: 260px;
    padding: 5px;
    pointer-events: auto;
    z-index: 20;
    --radius: 12px;
    --glass-a: 0.9;
    animation: fade-up calc(0.16s * var(--speed)) var(--ease-out);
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
    text-align: left;
    font-size: 13px;
  }
  .menu button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .menu button:hover {
    background: var(--accent);
    color: #fff;
  }
  .menu button.danger:hover {
    background: #ff453a;
  }
  .menu hr {
    border: 0;
    height: 1px;
    background: var(--sep);
    margin: 4px 8px;
  }
</style>
