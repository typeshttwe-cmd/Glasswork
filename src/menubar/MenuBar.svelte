<script lang="ts">
  // The menu bar: a thin glass strip across the top of the screen. Windows
  // apps have no global menu to show, so the left side names the app in
  // front and opens Stage Manager for it; the right side carries status and
  // opens Control Center, Spotlight and Notification Center.
  import { onMount } from "svelte";
  import { call, on } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import Icon from "../lib/Icon.svelte";

  type Fg = { name: string; exe: string; title: string };
  type Radios = { radios: { kind: string; on: boolean }[]; wifi: { connected: boolean; ssid: string | null; signal: number } | null };

  const m = $derived(live.effective?.menubar);
  let fg = $state<Fg>({ name: "Desktop", exe: "", title: "" });
  let radios = $state<Radios | null>(null);
  let now = $state(new Date());
  let focus = $state(false);
  let bar: HTMLDivElement | undefined = $state();

  const wifi = $derived(radios?.wifi ?? null);
  const bt = $derived(radios?.radios.find((r) => r.kind === "bluetooth") ?? null);
  const bat = $derived(live.battery);
  const vol = $derived(live.volume);

  const time = $derived.by(() => {
    if (!m) return "";
    const opts: Intl.DateTimeFormatOptions = { hour: "numeric", minute: "2-digit", hour12: !m.clock24h };
    if (m.showSeconds) opts.second = "2-digit";
    return now.toLocaleTimeString(undefined, opts);
  });
  const date = $derived(now.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" }));

  const open = (name: string) => call("open_panel", { name });

  async function loadRadios() {
    try {
      radios = await call<Radios>("radios_get");
    } catch {
      radios = null;
    }
  }

  onMount(() => {
    on<Fg>("foreground", (v) => (fg = v));
    on<boolean>("focus", (v) => (focus = v));
    call<boolean>("focus_get").then((v) => (focus = v));
    loadRadios();
    // The clock ticks on the second only when seconds are shown; otherwise
    // it wakes once a minute, on the minute.
    let t: ReturnType<typeof setTimeout>;
    const tickClock = () => {
      now = new Date();
      const ms = m?.showSeconds ? 1000 - now.getMilliseconds() : 60000 - now.getSeconds() * 1000 - now.getMilliseconds();
      t = setTimeout(tickClock, ms + 5);
    };
    tickClock();
    // Radios change rarely; refresh slowly and whenever the pointer arrives.
    const r = setInterval(loadRadios, 60000);
    on<boolean>("hover", (h) => h && loadRadios());
    const ro = new ResizeObserver(() => reportRegions([bar]));
    if (bar) ro.observe(bar);
    reportRegions([bar]);
    return () => {
      clearTimeout(t);
      clearInterval(r);
      ro.disconnect();
    };
  });

  $effect(() => {
    // Re-report when the bar's content (and so nothing else) changes.
    void m;
    queueMicrotask(() => reportRegions([bar]));
  });
</script>

{#if m}
  <div class="bar" bind:this={bar} style:--bar-a={m.opacity}>
    <div class="left">
      <button class="item logo" title="Launchpad" onclick={() => open("launchpad")}>
        <Icon name="launcher" size={15} />
      </button>
      {#if m.showAppName}
        <button class="item app" title={fg.title || fg.name} onclick={() => open("stage")}>{fg.name}</button>
        {#if fg.title && fg.title !== fg.name}
          <span class="title">{fg.title}</span>
        {/if}
      {/if}
    </div>

    <div class="right">
      {#if focus}
        <button class="item" title="Focus is on" onclick={() => open("notifications")}><Icon name="moon" size={14} /></button>
      {/if}
      {#if m.showCpu && live.metrics}
        <span class="item stat tabular" title="Processor">{Math.round(live.metrics.cpu)}%</span>
      {/if}
      {#if m.showBattery && bat?.present}
        <button class="item" title="{Math.round(bat.percent)}%{bat.charging ? ', charging' : ''}" onclick={() => open("control")}>
          <span class="stat tabular">{Math.round(bat.percent)}%</span>
          <span class="battery" class:low={bat.percent <= 20 && !bat.pluggedIn} class:charging={bat.charging}>
            <span class="fill" style:width="{Math.max(6, bat.percent)}%"></span>
          </span>
        </button>
      {/if}
      {#if m.showBluetooth && bt}
        <button class="item" class:off={!bt.on} title="Bluetooth {bt.on ? 'on' : 'off'}" onclick={() => open("control")}>
          <Icon name="bluetooth" size={14} />
        </button>
      {/if}
      {#if m.showWifi}
        <button
          class="item"
          class:off={!wifi?.connected}
          title={wifi?.connected ? `Wi-Fi: ${wifi.ssid ?? "connected"}` : "Not connected to Wi-Fi"}
          onclick={() => open("control")}
        >
          <Icon name="wifi" size={15} />
        </button>
      {/if}
      {#if m.showVolume && vol}
        <button class="item" class:off={vol.muted} title="Volume {Math.round(vol.level * 100)}%" onclick={() => open("control")}>
          <Icon name="volume" size={15} />
        </button>
      {/if}
      <button class="item" title="Control Center" onclick={() => open("control")}><Icon name="sliders" size={14} /></button>
      <button class="item" title="Spotlight" onclick={() => open("spotlight")}><Icon name="search" size={14} /></button>
      <button class="item clock tabular" title="Notification Center" onclick={() => open("notifications")}>
        {#if m.showDate}<span>{date}</span>{/if}
        <span>{time}</span>
      </button>
    </div>
  </div>
{/if}

<style>
  .bar {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 8px;
    background:
      linear-gradient(180deg, rgb(var(--glass-hi) / calc(0.05 * var(--refraction))), transparent),
      rgb(var(--glass-rgb) / var(--bar-a));
    box-shadow: inset 0 -0.5px 0 rgb(255 255 255 / calc(0.14 * var(--rim)));
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    text-shadow: 0 0 10px rgb(0 0 0 / 0.15);
  }
  :global(:root[data-preview]) .bar {
    bottom: auto;
    height: 30px;
    backdrop-filter: blur(30px) saturate(1.6);
  }
  .left,
  .right {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
    height: 100%;
  }
  .left {
    flex: 1 1 auto;
    overflow: hidden;
  }
  .right {
    flex: none;
  }
  .item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: calc(100% - 6px);
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    white-space: nowrap;
    transition: background calc(0.12s * var(--speed));
  }
  button.item:hover {
    background: var(--fill-2);
  }
  button.item:active {
    background: var(--fill-3);
  }
  .item.off {
    opacity: 0.45;
  }
  .logo {
    padding: 0 10px;
  }
  .app {
    font-weight: 700;
  }
  .title {
    padding: 0 6px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .stat {
    font-size: 12px;
  }
  .clock {
    gap: 8px;
  }
  .battery {
    position: relative;
    width: 24px;
    height: 11px;
    border-radius: 3.5px;
    box-shadow: inset 0 0 0 1px var(--text-2);
    padding: 2px;
    display: flex;
  }
  .battery::after {
    content: "";
    position: absolute;
    right: -3px;
    top: 3.5px;
    width: 1.5px;
    height: 4px;
    border-radius: 0 1px 1px 0;
    background: var(--text-2);
  }
  .battery .fill {
    height: 100%;
    border-radius: 1.5px;
    background: var(--text);
  }
  .battery.low .fill {
    background: #ff453a;
  }
  .battery.charging .fill {
    background: #30d158;
  }
</style>
