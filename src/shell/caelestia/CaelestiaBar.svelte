<script lang="ts">
  // Caelestia: a vertical bar on the left that flows into a rounded frame
  // around the screen; pop-outs and drawers grow out of the frame.
  import { onMount } from "svelte";
  import { call, on } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { shell, pad } from "../store.svelte";
  import { trackHits } from "../common/hits";
  import Toasts from "../common/Toasts.svelte";
  import GroupTabs from "../common/GroupTabs.svelte";
  import WsMenu from "../common/WsMenu.svelte";
  import Dashboard from "./Dashboard.svelte";
  import Sidebar from "./Sidebar.svelte";
  import Session from "./Session.svelte";

  let root: HTMLElement;
  const m = $derived(shell.mode);
  const B = $derived(m?.barSize ?? 48);
  const T = $derived(m?.frame ? (m?.frameThickness ?? 10) : 0);

  // ---------------------------------------------------------- workspaces
  const SLOT = 28;
  const GAP = 4;
  const slots = $derived(shell.indicators);
  let top = $state(0);
  let bottom = $state(0);
  let durTop = $state(500);
  let durBottom = $state(500);
  let prevIndex = 0;
  $effect(() => {
    const i = shell.ws.current;
    const start = i * (SLOT + GAP);
    const end = start + SLOT;
    const goingUp = i < prevIndex;
    // The leading edge moves first, the trailing one follows 1.5x slower.
    durTop = goingUp ? 500 : 750;
    durBottom = goingUp ? 750 : 500;
    prevIndex = i;
    top = start;
    bottom = end;
  });
  const occupied = (i: number) => (shell.ws.occupied[i] ?? 0) > 0;
  let menu = $state<{ at: { x: number; y: number }; index: number } | null>(null);
  let wheelAt = 0;
  function wheel(e: WheelEvent) {
    const now = performance.now();
    if (now - wheelAt < 220) return;
    wheelAt = now;
    shell.action(e.deltaY > 0 ? "workspace next" : "workspace prev");
  }

  // ------------------------------------------------------------- pop-outs
  type Pop = "window" | "audio" | "network" | "bluetooth" | "battery" | "clock";
  let pop = $state<{ kind: Pop; y: number } | null>(null);
  let popTimer: ReturnType<typeof setTimeout> | undefined;
  let thumb = $state<string | null>(null);
  function hover(kind: Pop, e: MouseEvent) {
    clearTimeout(popTimer);
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    pop = { kind, y: r.top + r.height / 2 };
    if (kind === "window" && shell.fg.hwnd) {
      thumb = null;
      call<string | null>("window_thumb", { hwnd: shell.fg.hwnd, width: 380 }).then((t) => (thumb = t)).catch(() => {});
    }
  }
  const leave = () => {
    clearTimeout(popTimer);
    popTimer = setTimeout(() => (pop = null), 260);
  };
  const stay = () => clearTimeout(popTimer);

  // --------------------------------------------------------------- drawers
  let drawer = $state<"" | "dashboard" | "sidebar" | "session">("");
  let entered = false;
  let drawerTimer: ReturnType<typeof setTimeout> | undefined;
  function openDrawer(d: typeof drawer) {
    clearTimeout(drawerTimer);
    drawer = drawer === d ? "" : d;
    entered = false;
    // Opened by a shortcut and never visited: close after a while.
    if (drawer) drawerTimer = setTimeout(() => { if (!entered) drawer = ""; }, 9000);
  }
  const drawerEnter = () => {
    entered = true;
    clearTimeout(drawerTimer);
  };
  const drawerLeave = () => {
    clearTimeout(drawerTimer);
    drawerTimer = setTimeout(() => (drawer = ""), 380);
  };
  let dashHover: ReturnType<typeof setTimeout> | undefined;

  // ------------------------------------------------------------------ OSD
  let osd = $state(false);
  let osdTimer: ReturnType<typeof setTimeout> | undefined;
  let lastVol = -1;
  $effect(() => {
    const v = live.volume ? live.volume.level + (live.volume.muted ? 1000 : 0) : -1;
    if (lastVol >= 0 && v !== lastVol && drawer === "") {
      osd = true;
      clearTimeout(osdTimer);
      osdTimer = setTimeout(() => (osd = false), 1600);
    }
    lastVol = v;
  });

  const vol = $derived(live.volume ? Math.round(live.volume.level * 100) : 0);
  const volIcon = $derived(!live.volume || live.volume.muted || vol === 0 ? "volume-mute" : vol < 45 ? "volume-low" : "volume");
  const wifi = $derived(shell.radios?.wifi);
  const bat = $derived(live.battery);
  const hh = $derived(pad(shell.now.getHours()));
  const mm = $derived(pad(shell.now.getMinutes()));

  onMount(() => {
    const stop = trackHits(root);
    on<string>("shell-drawer", (d) => openDrawer(d as typeof drawer));
    return stop;
  });
</script>

<div class="cae" class:leaving={shell.leaving} bind:this={root} style="--B:{B}px; --T:{T}px">
  <!-- Everything outside the rounded hole is the shell's surface. -->
  <div class="frame"><div class="hole"></div></div>

  <!-- Top-centre hover zone: the dashboard slides down from the frame. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="dash-zone"
    data-hit
    style="height:{Math.max(T, 3)}px"
    onmouseenter={() => (dashHover = setTimeout(() => { if (!drawer) openDrawer("dashboard"); entered = true; }, 180))}
    onmouseleave={() => clearTimeout(dashHover)}
  ></div>

  <nav class="bar" data-hit onwheel={wheel}>
    <button class="logo" title="Launcher" aria-label="Launcher" onclick={() => call("shell_open", { drawer: "launcher" })}>
      <svg viewBox="0 0 24 24" width="22" height="22"><path d="M12 2.5c1.2 4.6 4.9 8.3 9.5 9.5-4.6 1.2-8.3 4.9-9.5 9.5-1.2-4.6-4.9-8.3-9.5-9.5 4.6-1.2 8.3-4.9 9.5-9.5Z" fill="currentColor" /></svg>
    </button>

    {#if shell.wm.special.count > 0}
      <button class="special" class:on={shell.wm.special.shown} title="Special workspace" onclick={() => shell.action("togglespecial")}>
        <Icon name="star" size={15} />
      </button>
    {/if}

    <div class="ws" style="height:{slots.length * (SLOT + GAP) - GAP + 8}px">
      <div class="ind" style="top:{top + 4}px; height:{bottom - top}px; transition: top {durTop}ms var(--expr), height {Math.max(durTop, durBottom)}ms var(--expr)"></div>
      {#each slots as n, i (n)}
        <button
          class="slot"
          class:active={i === shell.ws.current}
          class:occ={occupied(i)}
          style="top:{i * (SLOT + GAP) + 4}px"
          title={shell.name(i) || `Workspace ${n}`}
          onclick={() => shell.go(i)}
          oncontextmenu={(e) => { e.preventDefault(); menu = { at: { x: B + 6, y: e.clientY - 10 }, index: i }; }}
        >
          {#if m?.workspaceStyle === "numbers"}
            {n}
          {:else if i === shell.ws.current}
            <span class="pip big"></span>
          {:else}
            <span class="pip" class:filled={occupied(i)}></span>
          {/if}
        </button>
      {/each}
    </div>

    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="win" onmouseenter={(e) => hover("window", e)} onmouseleave={leave}>
      <span class="wtext">{shell.fg.title || shell.fg.name || "Desktop"}</span>
    </div>

    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="clock" onmouseenter={(e) => hover("clock", e)} onmouseleave={leave}>
      <span>{hh}</span><span>{mm}</span>
    </div>

    <div class="status">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <button aria-label="Network" onmouseenter={(e) => hover("network", e)} onmouseleave={leave}>
        <Icon name={wifi?.connected ? "wifi" : "wifi-off"} size={17} />
      </button>
      <button aria-label="Bluetooth" class:dim={!shell.radio("bluetooth")} onmouseenter={(e) => hover("bluetooth", e)} onmouseleave={leave}>
        <Icon name="bluetooth" size={17} />
      </button>
      <button aria-label="Volume" onmouseenter={(e) => hover("audio", e)} onmouseleave={leave} onclick={() => call("set_mute", { muted: !live.volume?.muted })}>
        <Icon name={volIcon} size={17} />
      </button>
      {#if bat?.present}
        <button aria-label="Battery" onmouseenter={(e) => hover("battery", e)} onmouseleave={leave}>
          <Icon name={bat.charging ? "bolt" : "battery"} size={17} />
        </button>
      {/if}
      <button aria-label="Notifications" onclick={() => openDrawer("sidebar")}>
        <Icon name="bell" size={17} />
        {#if shell.notices.length}<i class="badge"></i>{/if}
      </button>
    </div>

    <button class="power" aria-label="Power" onclick={() => openDrawer("session")}><Icon name="power" size={18} /></button>
  </nav>

  {#if pop}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="pop attach-left" data-hit style="top:{pop.y}px" onmouseenter={stay} onmouseleave={leave}>
      {#if pop.kind === "window"}
        <div class="pw">
          <b>{shell.fg.name}</b>
          <span class="sub">{shell.fg.title}</span>
          {#if thumb}<img src={thumb} alt="" />{:else}<div class="noprev"><Icon name="window" size={28} /></div>{/if}
          <div class="row">
            <button class="chip" onclick={() => shell.action("togglefloating")}>{shell.wm.floating ? "Tile" : "Float"}</button>
            <button class="chip" onclick={() => shell.action("pin")}>Pin</button>
            <button class="chip" onclick={() => shell.action("fullscreen")}>Fullscreen</button>
            <button class="chip danger" onclick={() => shell.action("close")}>Close</button>
          </div>
        </div>
      {:else if pop.kind === "audio"}
        <div class="pa">
          <div class="row between"><b>Volume</b><span class="num">{vol}%</span></div>
          <input type="range" min="0" max="100" value={vol} oninput={(e) => call("set_volume", { level: +(e.currentTarget as HTMLInputElement).value / 100 })} />
          <div class="row">
            <button class="chip" onclick={() => call("set_mute", { muted: !live.volume?.muted })}>{live.volume?.muted ? "Unmute" : "Mute"}</button>
            <button class="chip" onclick={() => call("open_target", { target: "ms-settings:sound" })}>Sound settings</button>
          </div>
          {#if live.media}
            <div class="np"><Icon name="music" size={14} /><span>{live.media.title} · {live.media.artist}</span></div>
          {/if}
        </div>
      {:else if pop.kind === "network"}
        <div class="pa">
          <div class="row between"><b>Wi-Fi</b>
            <button class="tgl" class:on={shell.radio("wifi")} aria-label="Wi-Fi" onclick={() => shell.toggleRadio("wifi")}><i></i></button>
          </div>
          <span class="sub">{wifi?.connected ? `Connected to ${wifi.ssid ?? "network"} · ${wifi.signal}%` : "Not connected"}</span>
          <button class="chip" onclick={() => call("open_target", { target: "ms-settings:network" })}>Network settings</button>
        </div>
      {:else if pop.kind === "bluetooth"}
        <div class="pa">
          <div class="row between"><b>Bluetooth</b>
            <button class="tgl" class:on={shell.radio("bluetooth")} aria-label="Bluetooth" onclick={() => shell.toggleRadio("bluetooth")}><i></i></button>
          </div>
          <button class="chip" onclick={() => call("open_target", { target: "ms-settings:bluetooth" })}>Bluetooth devices</button>
        </div>
      {:else if pop.kind === "battery" && bat}
        <div class="pa">
          <div class="row between"><b>Battery</b><span class="num">{Math.round(bat.percent)}%</span></div>
          <div class="meter"><i style="width:{bat.percent}%"></i></div>
          <span class="sub">{bat.charging ? "Charging" : bat.secondsLeft ? `${Math.floor(bat.secondsLeft / 3600)} h ${Math.floor((bat.secondsLeft % 3600) / 60)} min left` : "On battery"}</span>
        </div>
      {:else if pop.kind === "clock"}
        <div class="pa">
          <b class="big">{hh}:{mm}</b>
          <span class="sub">{shell.now.toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "long" })}</span>
        </div>
      {/if}
    </div>
  {/if}

  {#if drawer === "dashboard"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="drawer top attach-top" data-hit onmouseenter={drawerEnter} onmouseleave={drawerLeave}>
      <Dashboard />
    </div>
  {:else if drawer === "sidebar"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="drawer side attach-right" data-hit onmouseenter={drawerEnter} onmouseleave={drawerLeave}>
      <Sidebar />
    </div>
  {:else if drawer === "session"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="drawer session attach-right" data-hit onmouseenter={drawerEnter} onmouseleave={drawerLeave}>
      <Session />
    </div>
  {/if}

  {#if osd && live.volume}
    <div class="osd attach-right">
      <div class="vslider"><i style="height:{live.volume.muted ? 0 : vol}%"></i></div>
      <Icon name={volIcon} size={18} />
    </div>
  {/if}

  <Toasts top={T + 12} right={T + 12} />
  <GroupTabs />
  <WsMenu at={menu?.at ?? null} index={menu?.index ?? 0} onclose={() => (menu = null)} />
</div>

<style>
  .cae {
    --expr: cubic-bezier(0.38, 1.21, 0.22, 1);
    --surf: rgb(var(--p-surface) / var(--shell-alpha, 0.88));
    --cont: rgb(var(--p-surface-container));
    --cont-hi: rgb(var(--p-surface-container-high));
    --on: rgb(var(--p-on-surface));
    --on-v: rgb(var(--p-on-surface-variant));
    --pri: rgb(var(--p-primary));
    --on-pri: rgb(var(--p-on-primary));
    --R: var(--shell-radius, 25px);
    position: fixed;
    inset: 0;
    color: var(--on);
    font-family: "Inter Variable", "Segoe UI Variable", sans-serif;
    transition: opacity 0.26s ease, transform 0.26s ease;
    --toast-bg: var(--surf);
    --toast-fg: var(--on);
    --toast-radius: 20px;
    --toast-icon-bg: rgb(var(--p-primary-container));
    --toast-icon-fg: rgb(var(--p-on-primary-container));
    --toast-w: 400px;
    --tab-bg: var(--surf);
    --tab-fg: var(--on);
    --tab-active-bg: var(--pri);
    --tab-active-fg: var(--on-pri);
    --tab-radius: 999px;
    --menu-bg: var(--surf);
    --menu-fg: var(--on);
    --menu-radius: 18px;
    animation: cae-in 0.6s var(--expr);
  }
  .cae.leaving {
    opacity: 0;
    transform: translateX(-24px);
  }
  @keyframes cae-in {
    from {
      opacity: 0;
      transform: translateX(-30px);
    }
  }
  .frame {
    position: fixed;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }
  .hole {
    position: absolute;
    left: var(--B);
    top: var(--T);
    right: var(--T);
    bottom: var(--T);
    border-radius: var(--R);
    box-shadow: 0 0 0 200vmax var(--surf);
  }
  .dash-zone {
    position: fixed;
    top: 0;
    left: calc(50% - 220px);
    width: 440px;
  }

  /* ----------------------------------------------------------- the bar */
  .bar {
    position: fixed;
    left: 0;
    top: 0;
    bottom: 0;
    width: var(--B);
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 12px 0;
    gap: 10px;
  }
  .bar button {
    color: var(--on);
  }
  .logo {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    color: var(--pri) !important;
    border-radius: 999px;
    transition: transform 0.35s var(--expr), background 0.2s;
  }
  .logo:hover {
    background: rgb(var(--p-primary) / 0.14);
    transform: rotate(45deg) scale(1.08);
  }
  .special {
    width: 32px;
    height: 32px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    background: var(--cont);
    color: var(--on-v) !important;
  }
  .special.on {
    background: rgb(var(--p-tertiary));
    color: rgb(var(--p-surface)) !important;
  }
  .ws {
    position: relative;
    width: 36px;
    border-radius: 999px;
    background: var(--cont);
  }
  .ind {
    position: absolute;
    left: 4px;
    width: 28px;
    border-radius: 999px;
    background: var(--pri);
    box-shadow: 0 2px 10px rgb(var(--p-primary) / 0.35);
  }
  .slot {
    position: absolute;
    left: 4px;
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    font-size: 12px;
    font-weight: 600;
    color: var(--on-v) !important;
    transition: color 0.3s;
  }
  .slot.active {
    color: var(--on-pri) !important;
  }
  .pip {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    border: 1.5px solid currentColor;
    opacity: 0.55;
    transition: all 0.4s var(--expr);
  }
  .pip.filled {
    background: currentColor;
    opacity: 0.9;
  }
  .pip.big {
    width: 8px;
    height: 8px;
    background: currentColor;
    opacity: 1;
  }
  .slot:hover:not(.active) .pip {
    transform: scale(1.5);
  }
  .win {
    flex: 1;
    min-height: 0;
    display: flex;
    justify-content: center;
    padding: 6px 0;
    overflow: hidden;
  }
  .wtext {
    writing-mode: vertical-rl;
    font-size: 13px;
    font-weight: 500;
    color: var(--on-v);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-height: 100%;
  }
  .clock {
    display: flex;
    flex-direction: column;
    align-items: center;
    font-size: 15px;
    font-weight: 650;
    line-height: 1.05;
    color: var(--pri);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }
  .status {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 0;
    width: 36px;
    align-items: center;
    border-radius: 999px;
    background: var(--cont);
  }
  .status button {
    position: relative;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 999px;
  }
  .status button:hover {
    background: rgb(var(--p-on-surface) / 0.08);
  }
  .dim {
    opacity: 0.45;
  }
  .badge {
    position: absolute;
    top: 6px;
    right: 6px;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: rgb(var(--p-error));
  }
  .power {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border-radius: 999px;
    color: rgb(var(--p-error)) !important;
  }
  .power:hover {
    background: rgb(var(--p-error) / 0.14);
  }

  /* ---------------------------------------------- pop-outs and drawers */
  .pop,
  .drawer,
  .osd {
    position: fixed;
    background: var(--surf);
    color: var(--on);
  }
  /* Concave corners where a panel meets the bar or frame. */
  .attach-left::before,
  .attach-left::after,
  .attach-top::before,
  .attach-top::after,
  .attach-right::before,
  .attach-right::after {
    content: "";
    position: absolute;
    width: var(--R);
    height: var(--R);
    pointer-events: none;
  }
  .attach-left {
    left: var(--B);
    transform: translateY(-50%);
    border-radius: 0 var(--R) var(--R) 0;
    animation: grow-x 0.45s var(--expr);
    transform-origin: left center;
  }
  .attach-left::before {
    left: 0;
    top: calc(var(--R) * -1);
    background: radial-gradient(circle at 100% 0, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .attach-left::after {
    left: 0;
    bottom: calc(var(--R) * -1);
    background: radial-gradient(circle at 100% 100%, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .attach-top {
    top: var(--T);
    left: 50%;
    translate: -50% 0;
    border-radius: 0 0 var(--R) var(--R);
    animation: grow-y 0.5s var(--expr);
    transform-origin: top center;
  }
  .attach-top::before {
    top: 0;
    left: calc(var(--R) * -1);
    background: radial-gradient(circle at 0 100%, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .attach-top::after {
    top: 0;
    right: calc(var(--R) * -1);
    background: radial-gradient(circle at 100% 100%, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .attach-right {
    right: var(--T);
    border-radius: var(--R) 0 0 var(--R);
    animation: grow-xr 0.45s var(--expr);
    transform-origin: right center;
  }
  .attach-right::before {
    right: 0;
    top: calc(var(--R) * -1);
    background: radial-gradient(circle at 0 0, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .attach-right::after {
    right: 0;
    bottom: calc(var(--R) * -1);
    background: radial-gradient(circle at 0 100%, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  /* Both ends are spelled out: a clip cannot be blended with "none". The
     negative sides leave room for the concave corners outside the box. */
  @keyframes grow-x {
    from {
      clip-path: inset(calc(var(--R) * -1) 100% calc(var(--R) * -1) 0);
    }
    to {
      clip-path: inset(calc(var(--R) * -1) 0 calc(var(--R) * -1) 0);
    }
  }
  @keyframes grow-xr {
    from {
      clip-path: inset(calc(var(--R) * -1) 0 calc(var(--R) * -1) 100%);
    }
    to {
      clip-path: inset(calc(var(--R) * -1) 0 calc(var(--R) * -1) 0);
    }
  }
  @keyframes grow-y {
    from {
      clip-path: inset(0 calc(var(--R) * -1) 100%);
    }
    to {
      clip-path: inset(0 calc(var(--R) * -1) 0);
    }
  }
  .pop {
    padding: 16px 18px;
    min-width: 250px;
    max-width: 420px;
  }
  .pa,
  .pw {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .pw img,
  .noprev {
    width: 380px;
    max-width: 100%;
    border-radius: 14px;
    background: var(--cont);
  }
  .noprev {
    height: 160px;
    display: grid;
    place-items: center;
    color: var(--on-v);
  }
  b {
    font-weight: 600;
    font-size: 14px;
  }
  .big {
    font-size: 30px;
    color: var(--pri);
    font-variant-numeric: tabular-nums;
  }
  .sub {
    font-size: 12.5px;
    color: var(--on-v);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row {
    display: flex;
    gap: 6px;
    align-items: center;
    flex-wrap: wrap;
  }
  .between {
    justify-content: space-between;
  }
  .num {
    font-variant-numeric: tabular-nums;
    color: var(--pri);
    font-weight: 600;
  }
  .chip {
    padding: 7px 14px;
    border-radius: 999px;
    background: var(--cont-hi);
    font-size: 12.5px;
    color: var(--on);
    transition: background 0.2s;
  }
  .chip:hover {
    background: rgb(var(--p-primary) / 0.22);
  }
  .chip.danger:hover {
    background: rgb(var(--p-error) / 0.25);
  }
  .np {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 12px;
    color: var(--on-v);
  }
  .np span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meter {
    height: 8px;
    border-radius: 999px;
    background: var(--cont-hi);
    overflow: hidden;
  }
  .meter i {
    display: block;
    height: 100%;
    background: var(--pri);
    border-radius: 999px;
  }
  .tgl {
    width: 44px;
    height: 26px;
    border-radius: 999px;
    background: var(--cont-hi);
    position: relative;
    transition: background 0.25s;
  }
  .tgl i {
    position: absolute;
    top: 5px;
    left: 5px;
    width: 16px;
    height: 16px;
    border-radius: 999px;
    background: var(--on-v);
    transition: all 0.35s var(--expr);
  }
  .tgl.on {
    background: var(--pri);
  }
  .tgl.on i {
    left: 23px;
    background: var(--on-pri);
    width: 16px;
  }
  input[type="range"] {
    width: 100%;
    accent-color: var(--pri);
  }
  .drawer.top {
    padding: 18px 20px 20px;
  }
  .drawer.side {
    top: calc(var(--T) + 140px);
    bottom: calc(var(--T) + 140px);
    width: 430px;
    padding: 18px;
    display: flex;
  }
  .drawer.session {
    top: 50%;
    translate: 0 -50%;
    padding: 18px 16px;
  }
  .osd {
    top: 50%;
    translate: 0 -50%;
    padding: 16px 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }
  .vslider {
    width: 30px;
    height: 150px;
    border-radius: 999px;
    background: var(--cont-hi);
    display: flex;
    align-items: flex-end;
    overflow: hidden;
  }
  .vslider i {
    width: 100%;
    background: var(--pri);
    border-radius: 999px;
    transition: height 0.3s var(--expr);
  }
</style>
