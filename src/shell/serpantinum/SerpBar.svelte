<script lang="ts">
  // Serpantinum: a top bar of separate modules ("modular" style: floating
  // pills; "fill": one strip; "solid": edge to edge). Left: launcher,
  // workspaces, media with a visualizer. Centre: time/date, info, weather.
  // Right: keyboard, Wi-Fi, Bluetooth, volume, battery → system panel.
  import { onMount } from "svelte";
  import { call, on } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { audio } from "../../lib/audio.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { shell, pad, DAYS, MONTHS } from "../store.svelte";
  import { trackHits } from "../common/hits";
  import Toasts from "../common/Toasts.svelte";
  import GroupTabs from "../common/GroupTabs.svelte";
  import WsMenu from "../common/WsMenu.svelte";
  import SysPanel from "./SysPanel.svelte";
  import InfoPanel from "./InfoPanel.svelte";

  let root: HTMLElement;
  const m = $derived(shell.mode);
  const H = $derived(m?.barSize ?? 40);
  const style = $derived(m?.barStyle ?? "modular");
  const wsStyle = $derived(m?.workspaceStyle ?? "pills");

  let panel = $state<"" | "sys" | "info" | "session">("");
  let menu = $state<{ at: { x: number; y: number }; index: number } | null>(null);
  const toggle = (p: typeof panel) => (panel = panel === p ? "" : p);

  // ------------------------------------------------------------- visualizer
  let bars = $state<number[]>(Array(16).fill(0));
  let raf = 0;
  $effect(() => {
    if (!live.media?.playing) {
      bars = Array(16).fill(0);
      return;
    }
    const stop = audio.use("system");
    const loop = () => {
      const b = audio.frame.b;
      // 64 bins → 16 bars, low end weighted.
      bars = Array.from({ length: 16 }, (_, i) => {
        const a = Math.floor((i / 16) ** 1.6 * 56);
        const z = Math.max(a + 1, Math.floor(((i + 1) / 16) ** 1.6 * 56));
        let s = 0;
        for (let k = a; k < z; k++) s = Math.max(s, b[k] ?? 0);
        return s / 255;
      });
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      stop();
    };
  });

  const vol = $derived(live.volume ? Math.round(live.volume.level * 100) : 0);
  const volIcon = $derived(!live.volume || live.volume.muted || vol === 0 ? "volume-mute" : vol < 45 ? "volume-low" : "volume");
  const bat = $derived(live.battery);
  const wifi = $derived(shell.radios?.wifi);
  const met = $derived(live.metrics);
  const kb = $derived((navigator.language || "en").slice(0, 2).toUpperCase());
  let wheelAt = 0;
  function wheel(e: WheelEvent) {
    if (performance.now() - wheelAt < 200) return;
    wheelAt = performance.now();
    shell.action(e.deltaY > 0 ? "workspace next" : "workspace prev");
  }
  function volWheel(e: WheelEvent) {
    const v = Math.min(100, Math.max(0, vol + (e.deltaY < 0 ? 5 : -5)));
    call("set_volume", { level: v / 100 }).catch(() => {});
  }

  onMount(() => {
    const stop = trackHits(root);
    on<string>("shell-drawer", (d) => toggle(d === "sidebar" || d === "dashboard" ? (d === "dashboard" ? "info" : "sys") : "session"));
    return stop;
  });
</script>

<div class="serp {style}" class:leaving={shell.leaving} bind:this={root} style="--H:{H}px; --R:{m?.radius ?? 10}px">
  <header class="bar">
    <div class="grp left">
      <button class="mod logo" data-hit title="Launcher" onclick={() => call("shell_open", { drawer: "launcher" })}>
        <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M4 7c3-3 6 3 9 0s5-3 7-1M4 12c3-3 6 3 9 0s5-3 7-1M4 17c3-3 6 3 9 0s5-3 7-1" /></svg>
      </button>
      <div class="mod ws {wsStyle}" data-hit onwheel={wheel}>
        {#each shell.indicators as n, i (n)}
          <button
            class="w"
            class:active={i === shell.ws.current}
            class:occ={(shell.ws.occupied[i] ?? 0) > 0}
            title={shell.name(i) || `Workspace ${n}`}
            onclick={() => shell.go(i)}
            oncontextmenu={(e) => { e.preventDefault(); menu = { at: { x: e.clientX - 20, y: H + 14 }, index: i }; }}
          >
            {#if wsStyle === "numbers"}{n}{/if}
          </button>
        {/each}
      </div>
      {#if live.media}
        <div class="mod media" data-hit>
          <button class="mp" aria-label="Play or pause" onclick={() => call("media_command", { action: "toggle" })}><Icon name={live.media.playing ? "pause" : "play"} size={12} /></button>
          <span class="mt">{live.media.title}{live.media.artist ? ` — ${live.media.artist}` : ""}</span>
          <div class="viz">
            {#each bars as b, i (i)}<i style="height:{Math.max(2, b * 18)}px"></i>{/each}
          </div>
        </div>
      {/if}
    </div>

    <div class="grp center">
      <button class="mod clock" data-hit onclick={() => toggle("info")}>
        <b>{pad(shell.now.getHours())}:{pad(shell.now.getMinutes())}</b>
        <span>{DAYS[shell.now.getDay()].slice(0, 3)} {shell.now.getDate()} {MONTHS[shell.now.getMonth()].slice(0, 3)}</span>
      </button>
      <button class="mod info" data-hit onclick={() => toggle("info")}>
        <Icon name="cpu" size={13} /><span>{Math.round(met?.cpu ?? 0)}%</span>
        <Icon name="memory" size={13} /><span>{met ? Math.round((met.memUsed / met.memTotal) * 100) : 0}%</span>
      </button>
      {#if shell.weather?.configured}
        <button class="mod wx" data-hit onclick={() => toggle("info")}>
          <Icon name={shell.weather.icon || "cloud"} size={14} /><span>{shell.weather.temp}°</span>
        </button>
      {/if}
    </div>

    <div class="grp right">
      {#if shell.wm.on}
        <button class="mod layout" data-hit title="Layout: {shell.wm.layout} (click for next)" onclick={() => shell.action("layout")}>
          <Icon name="layers" size={13} /><span>{shell.wm.layout}</span>
        </button>
      {/if}
      <div class="mod status" data-hit>
        <button class="s" title="Keyboard layout" onclick={() => call("open_target", { target: "ms-settings:keyboard" })}><span class="kb">{kb}</span></button>
        <button class="s" class:off={!wifi?.connected} title={wifi?.connected ? wifi.ssid ?? "Wi-Fi" : "Wi-Fi"} onclick={() => toggle("sys")}><Icon name={wifi?.connected ? "wifi" : "wifi-off"} size={15} /></button>
        <button class="s" class:off={!shell.radio("bluetooth")} title="Bluetooth" onclick={() => toggle("sys")}><Icon name="bluetooth" size={15} /></button>
        <button class="s" title="Volume {vol}%" onwheel={volWheel} onclick={() => toggle("sys")}><Icon name={volIcon} size={15} /></button>
        {#if bat?.present}
          <button class="s bat" class:low={bat.percent < 20 && !bat.charging} title="Battery" onclick={() => toggle("sys")}>
            <Icon name={bat.charging ? "bolt" : "battery"} size={15} /><span>{Math.round(bat.percent)}</span>
          </button>
        {/if}
        <button class="s" title="Notifications" onclick={() => toggle("sys")}>
          <Icon name="bell" size={15} />{#if shell.notices.length}<i class="dot"></i>{/if}
        </button>
      </div>
      <button class="mod pw" data-hit title="Power" onclick={() => toggle("session")}><Icon name="power" size={15} /></button>
    </div>
  </header>

  {#if panel === "sys"}
    <div class="pop right-pop" data-hit><SysPanel onclose={() => (panel = "")} /></div>
  {:else if panel === "info"}
    <div class="pop center-pop" data-hit><InfoPanel /></div>
  {:else if panel === "session"}
    <div class="pop right-pop session" data-hit>
      {#each [["lock", "Lock", "lock"], ["sleep", "Sleep", "moon"], ["signout", "Sign out", "logout"], ["restart", "Restart", "restart"], ["shutdown", "Shut down", "power"]] as [id, label, icon] (id)}
        <button onclick={() => { panel = ""; if (id === "lock") call("shell_open", { drawer: "lock" }); else call("builtin", { name: id }); }}>
          <Icon name={icon} size={16} /> {label}
        </button>
      {/each}
    </div>
  {/if}
  {#if panel}
    <!-- Click anywhere else on the bar's screen closes the pop-up. -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="scrim" data-hit onclick={() => (panel = "")}></div>
  {/if}

  <Toasts top={H + 18} right={10} />
  <GroupTabs />
  <WsMenu at={menu?.at ?? null} index={menu?.index ?? 0} onclose={() => (menu = null)} />
</div>

<style>
  .serp {
    --bg: rgb(var(--p-base) / var(--shell-alpha, 0.9));
    --mod: rgb(var(--p-surface0));
    --fg: rgb(var(--p-text));
    --dim: rgb(var(--p-subtext0));
    --acc: rgb(var(--p-mauve));
    position: fixed;
    inset: 0;
    color: var(--fg);
    font-family: "Cascadia Mono", "JetBrains Mono", "Adwaita Mono", Consolas, monospace;
    font-size: 12.5px;
    transition: opacity 0.26s, transform 0.26s;
    animation: s-in 0.6s cubic-bezier(0.22, 1, 0.36, 1);
    --toast-bg: rgb(var(--p-base) / 0.96);
    --toast-fg: var(--fg);
    --toast-border: rgb(var(--p-surface1));
    --toast-radius: var(--R);
    --toast-icon-bg: rgb(var(--p-surface0));
    --toast-icon-fg: var(--acc);
    --toast-icon-radius: 8px;
    --toast-w: 360px;
    --tab-bg: rgb(var(--p-base) / 0.95);
    --tab-fg: var(--fg);
    --tab-active-bg: var(--acc);
    --tab-active-fg: rgb(var(--p-crust));
    --tab-radius: 6px;
    --menu-bg: rgb(var(--p-base) / 0.97);
    --menu-fg: var(--fg);
    --menu-radius: var(--R);
    --menu-hover: rgb(var(--p-surface0));
    --menu-danger: rgb(var(--p-red));
  }
  .serp.leaving {
    opacity: 0;
    transform: translateY(-20px);
  }
  @keyframes s-in {
    from {
      opacity: 0;
      transform: translateY(-30px);
    }
  }
  .bar {
    position: fixed;
    left: 0;
    right: 0;
    top: 0;
    height: var(--H);
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    column-gap: 6px;
    align-items: center;
    pointer-events: none;
  }
  .modular .bar {
    top: 8px;
    left: 8px;
    right: 8px;
  }
  .fill .bar {
    top: 6px;
    left: 8px;
    right: 8px;
    border-radius: var(--R);
    background: var(--bg);
    pointer-events: auto;
  }
  .solid .bar {
    background: var(--bg);
    pointer-events: auto;
  }
  .fill .bar,
  .solid .bar {
    padding: 0 6px;
  }
  .grp {
    display: flex;
    gap: 6px;
    align-items: center;
    height: 100%;
    min-width: 0;
  }
  .center {
    justify-content: center;
  }
  .right {
    justify-content: flex-end;
  }
  .mod {
    pointer-events: auto;
    height: calc(var(--H) - 8px);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    border-radius: var(--R);
    background: var(--bg);
    color: var(--fg);
    transition: background 0.2s, transform 0.8s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .modular .mod {
    height: var(--H);
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.25);
  }
  .fill .mod,
  .solid .mod {
    background: var(--mod);
  }
  button.mod:hover {
    background: rgb(var(--p-surface1));
  }
  .logo {
    color: var(--acc);
    padding: 0 12px;
  }
  .ws {
    gap: 5px;
    padding: 0 10px;
  }
  .w {
    height: 10px;
    width: 10px;
    border-radius: 999px;
    background: rgb(var(--p-surface2));
    transition: width 0.4s cubic-bezier(0.22, 1, 0.36, 1), background 0.3s;
    font-size: 0;
  }
  .w.occ {
    background: rgb(var(--p-overlay0));
  }
  .w.active {
    width: 32px;
    background: var(--acc);
  }
  .w:hover:not(.active) {
    background: rgb(var(--p-blue));
  }
  .ws.numbers .w {
    width: 22px;
    height: 22px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--dim);
    background: transparent;
  }
  .ws.numbers .w.occ {
    color: var(--fg);
  }
  .ws.numbers .w.active {
    background: var(--acc);
    color: rgb(var(--p-crust));
    width: 30px;
  }
  .ws.dots .w.active {
    width: 10px;
    transform: scale(1.4);
  }
  .media {
    max-width: 340px;
    min-width: 90px;
    flex: 0 1 auto;
  }
  .mod:not(.media) {
    flex: none;
  }
  .mp {
    width: 22px;
    height: 22px;
    flex: none;
    border-radius: 6px;
    display: grid;
    place-items: center;
    background: var(--acc);
    color: rgb(var(--p-crust));
  }
  .mt {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .viz {
    display: flex;
    gap: 2px;
    align-items: center;
    height: 20px;
    flex: none;
  }
  .viz i {
    width: 3px;
    border-radius: 2px;
    background: linear-gradient(var(--acc), rgb(var(--p-blue)));
    transition: height 0.08s linear;
  }
  .clock b {
    font-weight: 800;
    color: var(--acc);
  }
  .clock span,
  .info span,
  .layout span {
    color: var(--dim);
  }
  .info,
  .wx {
    color: rgb(var(--p-peach));
  }
  .wx span {
    color: var(--fg);
  }
  .status {
    gap: 2px;
    padding: 0 6px;
  }
  .s {
    position: relative;
    height: 26px;
    min-width: 26px;
    padding: 0 5px;
    display: flex;
    gap: 3px;
    align-items: center;
    justify-content: center;
    border-radius: 6px;
    color: var(--fg);
  }
  .s:hover {
    background: rgb(var(--p-surface1));
  }
  .s.off {
    color: rgb(var(--p-overlay0));
  }
  .kb {
    font-weight: 700;
    font-size: 11px;
    color: rgb(var(--p-teal));
  }
  .bat span {
    font-size: 11px;
  }
  .bat.low {
    color: rgb(var(--p-red));
  }
  .dot {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: rgb(var(--p-red));
  }
  .pw {
    color: rgb(var(--p-red));
  }
  .pop {
    position: fixed;
    top: calc(var(--H) + 18px);
    z-index: 30;
    padding: 14px;
    border-radius: calc(var(--R) + 2px);
    background: rgb(var(--p-base) / 0.97);
    border: 1px solid rgb(var(--p-surface1));
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.45);
    animation: drop 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-12px) scale(0.97);
    }
  }
  .right-pop {
    right: 8px;
    transform-origin: top right;
  }
  .center-pop {
    left: 50%;
    translate: -50% 0;
  }
  .session {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    min-width: 180px;
  }
  .session button {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 9px 12px;
    border-radius: 6px;
    color: var(--fg);
    text-align: left;
  }
  .session button:hover {
    background: rgb(var(--p-surface0));
  }
  .session button:last-child {
    color: rgb(var(--p-red));
  }
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 20;
  }
</style>
