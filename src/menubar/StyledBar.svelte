<script lang="ts">
  // The menu bar for the two desktop styles.
  //   Caelestia: one floating pill: launcher, workspaces with a stretching
  //   active pill, the front app; the clock in the middle; telemetry chips
  //   and status on the right.
  //   Serpantinum: separate dark-glass segments: numbered workspaces, the
  //   active window, a mono clock, now playing with a live equalizer, mono
  //   telemetry and status.
  // Both float inside a transparent strip; only the glass is clickable.
  import { onMount } from "svelte";
  import { call, on, type Desktops } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import { frosted } from "../lib/frosted.svelte";
  import { audio } from "../lib/audio.svelte";
  import Icon from "../lib/Icon.svelte";

  let { variant }: { variant: "caelestia" | "serpantinum" } = $props();

  type Fg = { name: string; exe: string; title: string };
  type Radios = { radios: { kind: string; on: boolean }[]; wifi: { connected: boolean; ssid: string | null; signal: number } | null };

  const m = $derived(live.effective?.menubar);
  let fg = $state<Fg>({ name: "Desktop", exe: "", title: "" });
  let radios = $state<Radios | null>(null);
  let desks = $state<Desktops>({ count: 1, current: 0, names: [""] });
  let now = $state(new Date());
  let focus = $state(false);
  let root: HTMLDivElement | undefined = $state();
  let eq: HTMLDivElement | undefined = $state();

  const wifi = $derived(radios?.wifi ?? null);
  const bt = $derived(radios?.radios.find((r) => r.kind === "bluetooth") ?? null);
  const bat = $derived(live.battery);
  const vol = $derived(live.volume);
  const met = $derived(live.metrics);
  const media = $derived(live.media);
  const playing = $derived(!!media?.playing && !!media.title);

  const time = $derived.by(() => {
    if (!m) return "";
    const opts: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit", hour12: !m.clock24h };
    if (m.showSeconds) opts.second = "2-digit";
    return now.toLocaleTimeString(undefined, opts);
  });
  const date = $derived(now.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" }));

  const cpu = $derived(met ? Math.round(met.cpu) : null);
  const gpu = $derived(met?.gpu != null ? Math.round(met.gpu) : null);
  const ram = $derived(met ? met.memUsed / 1073741824 : null);
  const ramPct = $derived(met && met.memTotal ? Math.round((met.memUsed / met.memTotal) * 100) : null);

  const open = (name: string) => call("open_panel", { name });

  function goDesk(i: number) {
    if (i === desks.current) return;
    desks = { ...desks, current: i };
    call("desktop_switch", { index: i }).catch(() => call<Desktops>("desktops_get").then((d) => (desks = d)));
  }

  async function loadRadios() {
    try {
      radios = await call<Radios>("radios_get");
    } catch {
      radios = null;
    }
  }

  function regions() {
    reportRegions(root ? [...root.querySelectorAll<HTMLElement>(".seg")] : []);
  }

  onMount(() => {
    frosted.use();
    on<Fg>("foreground", (v) => (fg = v));
    on<boolean>("focus", (v) => (focus = v));
    on<Desktops>("desktops", (d) => (desks = d));
    call<boolean>("focus_get").then((v) => (focus = v));
    call<Desktops>("desktops_get").then((d) => (desks = d)).catch(() => {});
    loadRadios();
    let t: ReturnType<typeof setTimeout>;
    const tickClock = () => {
      now = new Date();
      const ms = m?.showSeconds ? 1000 - now.getMilliseconds() : 60000 - now.getSeconds() * 1000 - now.getMilliseconds();
      t = setTimeout(tickClock, ms + 5);
    };
    tickClock();
    const r = setInterval(loadRadios, 60000);
    on<boolean>("hover", (h) => h && loadRadios());
    const ro = new ResizeObserver(regions);
    if (root) ro.observe(root);
    const mo = new MutationObserver(() => queueMicrotask(regions));
    if (root) mo.observe(root, { childList: true, subtree: true });
    regions();
    return () => {
      clearTimeout(t);
      clearInterval(r);
      ro.disconnect();
      mo.disconnect();
    };
  });

  $effect(() => {
    void m;
    void playing;
    void desks.count;
    queueMicrotask(regions);
  });

  // Serpantinum's equalizer: listens to audio only while something plays
  // and the bar is on screen; bars are moved directly, not through state.
  $effect(() => {
    if (variant !== "serpantinum" || !playing) return;
    const stop = audio.use("system");
    let raf = 0;
    const bars = () => (eq ? [...eq.children] as HTMLElement[] : []);
    const bands = [2, 6, 12, 22, 36];
    const draw = () => {
      raf = requestAnimationFrame(draw);
      if (document.documentElement.dataset.hidden) return;
      const b = audio.frame.b;
      bars().forEach((el, i) => {
        const v = b.length ? (b[bands[i]] ?? 0) / 255 : 0.15;
        el.style.transform = `scaleY(${Math.max(0.12, Math.min(1, v * 1.25))})`;
      });
    };
    raf = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(raf);
      stop();
    };
  });
</script>

{#snippet status()}
  {#if focus}
    <button class="item" title="Focus is on" onclick={() => open("notifications")}><Icon name="moon" size={13} /></button>
  {/if}
  {#if m?.showBattery && bat?.present}
    <button class="item" title="{Math.round(bat.percent)}%{bat.charging ? ', charging' : ''}" onclick={() => open("control")}>
      <Icon name={bat.charging ? "bolt" : "battery"} size={14} /><span class="tabular small">{Math.round(bat.percent)}%</span>
    </button>
  {/if}
  {#if m?.showBluetooth && bt}
    <button class="item" class:off={!bt.on} title="Bluetooth {bt.on ? 'on' : 'off'}" onclick={() => open("control")}><Icon name="bluetooth" size={13} /></button>
  {/if}
  {#if m?.showWifi}
    <button class="item" class:off={!wifi?.connected} title={wifi?.connected ? `Wi-Fi: ${wifi.ssid ?? "connected"}` : "Not connected"} onclick={() => open("control")}>
      <Icon name="wifi" size={14} />
    </button>
  {/if}
  {#if m?.showVolume && vol}
    <button class="item" class:off={vol.muted} title="Volume {Math.round(vol.level * 100)}%" onclick={() => open("control")}><Icon name="volume" size={14} /></button>
  {/if}
  <button class="item" title="Control Center" onclick={() => open("control")}><Icon name="sliders" size={13} /></button>
  <button class="item" title="Spotlight" onclick={() => open("spotlight")}><Icon name="search" size={13} /></button>
{/snippet}

{#if m}
  <div
    class="strip {variant}"
    bind:this={root}
    style:--bar-a={Math.max(m.opacity, variant === "serpantinum" ? 0.72 : 0.3)}
    style:--frost={frosted.url ? `url(${frosted.url})` : "none"}
    style:--screen-h="{screen.height}px"
  >
    {#if variant === "caelestia"}
      <div class="seg pill">
        <div class="bd"></div>
        <div class="side">
          <button class="item logo" title="Launchpad" onclick={() => open("launchpad")}><Icon name="launcher" size={15} /></button>
          {#if m.showWorkspaces}
            <div class="ws" role="group" aria-label="Desktops">
              {#each Array(desks.count) as _, i (i)}
                <button class="dot" class:on={i === desks.current} title={desks.names[i] || `Desktop ${i + 1}`} aria-label={desks.names[i] || `Desktop ${i + 1}`} onclick={() => goDesk(i)}></button>
              {/each}
            </div>
          {/if}
          {#if m.showAppName}
            <button class="item app" title={fg.title || fg.name} onclick={() => open("stage")}>{fg.name}</button>
          {/if}
        </div>
        <button class="item clock tabular" title="Notification Center" onclick={() => open("notifications")}>
          <b>{time}</b>{#if m.showDate}<span>{date}</span>{/if}
        </button>
        <div class="side right">
          {#if m.showTelemetry && met}
            <div class="chips tabular">
              <span class="chip t1" title="Processor"><Icon name="cpu" size={11} />{cpu}%</span>
              <span class="chip t2" title="Memory {ramPct}%"><Icon name="memory" size={11} />{ram?.toFixed(1)}G</span>
              {#if gpu != null}<span class="chip t3" title="Graphics"><Icon name="gpu" size={11} />{gpu}%</span>{/if}
            </div>
          {/if}
          {@render status()}
        </div>
      </div>
    {:else}
      <div class="row">
        <div class="seg">
          <div class="bd"></div>
          <button class="item logo" title="Launchpad" onclick={() => open("launchpad")}><Icon name="launcher" size={14} /></button>
          {#if m.showWorkspaces}
            <div class="ws">
              {#each Array(desks.count) as _, i (i)}
                <button class="num mono" class:on={i === desks.current} title={desks.names[i] || `Desktop ${i + 1}`} onclick={() => goDesk(i)}>{i + 1}</button>
              {/each}
            </div>
          {/if}
        </div>
        {#if m.showAppName}
          <button class="seg win" title={fg.title || fg.name} onclick={() => open("stage")}>
            <div class="bd"></div>
            <b>{fg.name}</b>
            {#if fg.title && fg.title !== fg.name}<span>{fg.title}</span>{/if}
          </button>
        {/if}
      </div>
      <button class="seg clock mono" title="Notification Center" onclick={() => open("notifications")}>
        <div class="bd"></div>
        <b>{time}</b>{#if m.showDate}<span>{date}</span>{/if}
      </button>
      <div class="row right">
        {#if playing && media}
          <button class="seg media" title="{media.title} — {media.artist}" onclick={() => open("control")}>
            <div class="bd"></div>
            <div class="eq" bind:this={eq} aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
            <span>{media.title}</span>
          </button>
        {/if}
        {#if m.showTelemetry && met}
          <div class="seg tele mono">
            <div class="bd"></div>
            <span title="Processor">CPU <b class="t1">{String(cpu).padStart(2, " ")}%</b></span>
            <span title="Memory {ramPct}%">RAM <b class="t2">{ram?.toFixed(1)}G</b></span>
            {#if gpu != null}<span title="Graphics">GPU <b class="t3">{String(gpu).padStart(2, " ")}%</b></span>{/if}
          </div>
        {/if}
        <div class="seg">
          <div class="bd"></div>
          {@render status()}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .strip {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
  }
  :global(:root[data-preview]) .strip {
    bottom: auto;
    height: 44px;
  }
  :global(:root[data-preview]) .strip.serpantinum {
    height: 36px;
  }
  .seg {
    position: relative;
    isolation: isolate;
    display: flex;
    align-items: center;
    height: 100%;
    border: 0;
    color: inherit;
  }
  /* Frosted: the wallpaper, pre-blurred and aligned to the screen. */
  .bd {
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    background-image: var(--frost);
    background-attachment: fixed;
    background-size: 100vw var(--screen-h, 100vh);
    opacity: 0.85;
    pointer-events: none;
  }
  .seg::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    background: rgb(var(--glass-rgb) / var(--bar-a));
    pointer-events: none;
  }
  .seg {
    background: transparent;
  }
  button.seg:hover::after {
    background: rgb(var(--glass-rgb) / calc(var(--bar-a) + 0.08));
  }
  :global(:root[data-preview]) .seg::after {
    backdrop-filter: blur(24px) saturate(1.6);
  }
  .item {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: calc(100% - 8px);
    padding: 0 7px;
    border: 0;
    background: transparent;
    white-space: nowrap;
    border-radius: var(--pill);
    transition: background calc(0.14s * var(--speed));
  }
  button.item:hover {
    background: var(--fill-2);
  }
  .item.off {
    opacity: 0.45;
  }
  .small {
    font-size: 11.5px;
  }

  /* ---------------------------------------------------- Caelestia */
  .caelestia {
    padding: 6px 8px;
  }
  .pill {
    width: 100%;
    justify-content: space-between;
    padding: 0 6px;
    border-radius: 999px;
    box-shadow:
      0 8px 24px -10px rgb(0 0 0 / calc(0.55 * var(--shadow-k))),
      inset 0 0 0 1px rgb(255 255 255 / calc(0.1 + 0.12 * var(--rim)));
  }
  .side {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 100%;
    min-width: 0;
    flex: 1 1 0;
  }
  .side.right {
    justify-content: flex-end;
  }
  .caelestia .logo {
    color: rgb(var(--tone-1-rgb));
  }
  .ws {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 0 8px;
    height: 100%;
  }
  .dot {
    width: 9px;
    height: 9px;
    padding: 0;
    border: 0;
    border-radius: 99px;
    background: rgb(var(--tone-1-rgb) / 0.32);
    transition:
      width calc(0.42s * var(--speed)) var(--spring),
      background calc(0.25s * var(--speed));
  }
  .dot:hover {
    background: rgb(var(--tone-1-rgb) / 0.55);
  }
  .dot.on {
    width: 26px;
    background: rgb(var(--tone-1-rgb));
  }
  .app {
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .caelestia .clock {
    flex: none;
    gap: 8px;
    padding: 0 14px;
  }
  .caelestia .clock b {
    font-weight: 650;
  }
  .caelestia .clock span {
    color: var(--text-2);
  }
  .chips {
    display: flex;
    gap: 4px;
    margin-right: 4px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 8px;
    border-radius: 99px;
    font-size: 11px;
    font-weight: 600;
  }
  .chip.t1 {
    background: rgb(var(--tone-1-rgb) / 0.2);
    color: rgb(var(--tone-1-rgb));
  }
  .chip.t2 {
    background: rgb(var(--tone-2-rgb) / 0.2);
    color: rgb(var(--tone-2-rgb));
  }
  .chip.t3 {
    background: rgb(var(--tone-3-rgb) / 0.2);
    color: rgb(var(--tone-3-rgb));
  }

  /* -------------------------------------------------- Serpantinum */
  .serpantinum {
    padding: 4px 6px;
    justify-content: space-between;
    gap: 6px;
  }
  .serpantinum .seg {
    border-radius: 6px;
    padding: 0 4px;
    box-shadow:
      0 6px 18px -10px rgb(0 0 0 / calc(0.7 * var(--shadow-k))),
      inset 0 0 0 1px rgb(255 255 255 / 0.07);
  }
  .row {
    display: flex;
    gap: 6px;
    height: 100%;
    min-width: 0;
    flex: 1 1 0;
  }
  .row.right {
    justify-content: flex-end;
  }
  .serpantinum .item {
    border-radius: 4px;
  }
  .serpantinum .logo {
    color: rgb(var(--tone-1-rgb));
  }
  .serpantinum .ws {
    gap: 3px;
    padding: 0 4px 0 2px;
  }
  .num {
    position: relative;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: transparent;
    color: var(--text-3);
    font-size: 11px;
    font-weight: 700;
  }
  .num:hover {
    background: var(--fill-2);
    color: var(--text);
  }
  .num.on {
    background: rgb(var(--tone-1-rgb));
    color: #141414;
  }
  .win {
    gap: 8px;
    max-width: 38vw;
    min-width: 0;
    padding: 0 12px 0 14px !important;
    font-size: 12px;
  }
  /* Sharp active-window marker. */
  .win::before {
    content: "";
    position: absolute;
    left: 5px;
    top: 7px;
    bottom: 7px;
    width: 2px;
    border-radius: 1px;
    background: rgb(var(--tone-2-rgb));
  }
  .win b {
    font-weight: 700;
    white-space: nowrap;
  }
  .win span {
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .serpantinum .clock {
    position: absolute;
    left: 50%;
    top: 4px;
    bottom: 4px;
    height: auto;
    transform: translateX(-50%);
    gap: 10px;
    padding: 0 14px !important;
    font-size: 12px;
  }
  .serpantinum .clock b {
    color: rgb(var(--tone-1-rgb));
    font-weight: 700;
  }
  .serpantinum .clock span {
    color: var(--text-2);
  }
  .media {
    gap: 8px;
    max-width: 240px;
    padding: 0 12px 0 10px !important;
    font-size: 12px;
  }
  .media span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .eq {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 13px;
  }
  .eq i {
    width: 3px;
    height: 100%;
    border-radius: 1px;
    transform-origin: bottom;
    transform: scaleY(0.2);
    background: rgb(var(--tone-3-rgb));
    transition: transform 60ms linear;
  }
  .eq i:nth-child(2n) {
    background: rgb(var(--tone-1-rgb));
  }
  .eq i:nth-child(3) {
    background: rgb(var(--tone-2-rgb));
  }
  .tele {
    gap: 12px;
    padding: 0 12px !important;
    font-size: 11.5px;
    color: var(--text-3);
    white-space: pre;
  }
  .tele b {
    font-weight: 700;
  }
  .t1 {
    color: rgb(var(--tone-1-rgb));
  }
  .t2 {
    color: rgb(var(--tone-2-rgb));
  }
  .t3 {
    color: rgb(var(--tone-3-rgb));
  }
</style>
