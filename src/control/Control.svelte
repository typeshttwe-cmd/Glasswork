<script lang="ts">
  // Control Center. Every control here drives a real Windows API through
  // Rust. Things Windows offers no public API for (Focus, Night light,
  // Airplane mode, Cast) open the matching Settings page instead, and say so.
  import { onMount, tick } from "svelte";
  import { call, on } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { clock } from "../lib/format";
  import Icon from "../lib/Icon.svelte";

  type Radio = { kind: "wifi" | "bluetooth"; name: string; on: boolean; controllable: boolean };
  type Radios = { radios: Radio[]; wifi: { connected: boolean; ssid: string | null; signal: number } | null };

  let radios = $state<Radios | null>(null);
  let busy = $state<string | null>(null);
  let error = $state("");
  let content: HTMLDivElement | undefined = $state();
  let now = $state(performance.now());

  const tiles = $derived(live.effective?.controlCenter.tiles ?? []);
  const has = (t: string) => tiles.includes(t);
  const radio = (k: string) => radios?.radios.find((r) => r.kind === k) ?? null;

  async function loadRadios() {
    radios = await call<Radios>("radios_get");
  }

  async function toggleRadio(r: Radio | null, kind: string) {
    if (!r) return;
    if (!r.controllable) {
      call("open_target", { target: kind === "wifi" ? "ms-settings:network-wifi" : "ms-settings:bluetooth" });
      return;
    }
    busy = kind;
    error = "";
    try {
      radios = await call<Radios>("radio_set", { kind, on: !r.on });
    } catch (e) {
      error = String(e);
    } finally {
      busy = null;
    }
  }

  const settingsPage = (uri: string) => {
    call("open_target", { target: uri });
    call("hide_panel");
  };

  // Sliders: apply immediately for volume; brightness over DDC/CI is slow,
  // so it is throttled and the last value always lands.
  let bTimer: ReturnType<typeof setTimeout> | undefined;
  let bPending: number | null = null;
  let bLast = 0;
  let bLocal = $state<number | null>(null);
  function setBrightness(v: number) {
    bLocal = v;
    bPending = v;
    const go = () => {
      if (bPending === null) return;
      const val = bPending;
      bPending = null;
      bLast = performance.now();
      call("set_brightness", { level: val }).catch((e) => (error = String(e)));
    };
    clearTimeout(bTimer);
    const wait = Math.max(0, 140 - (performance.now() - bLast));
    bTimer = setTimeout(go, wait);
  }
  const brightness = $derived(bLocal ?? live.brightness?.level ?? 0);

  let vLocal = $state<number | null>(null);
  function setVolume(v: number) {
    vLocal = v;
    call("set_volume", { level: v });
  }
  const volume = $derived(vLocal ?? live.volume?.level ?? 0);

  const media = $derived(live.media);
  const pos = $derived(media ? Math.min(media.duration || Infinity, media.position + (media.playing ? (now - live.mediaAt) / 1000 : 0)) : 0);

  // Panel height follows the content.
  $effect(() => {
    void tiles.length;
    void media;
    void error;
    void live.battery?.present;
    tick().then(() => {
      if (content) call("resize_panel", { height: Math.ceil(content.getBoundingClientRect().height) });
    });
  });

  onMount(() => {
    loadRadios();
    const subs = [
      on<Radios>("radios", (r) => (radios = r)),
      on("control-open", () => {
        error = "";
        loadRadios();
      }),
    ];
    const t = setInterval(() => (now = performance.now()), 1000);
    window.addEventListener("keydown", (e) => e.key === "Escape" && call("hide_panel"));
    return () => {
      clearInterval(t);
      subs.forEach((p) => p.then((u) => u()));
    };
  });

  const wifi = $derived(radio("wifi"));
  const bt = $derived(radio("bluetooth"));
  const wifiSub = $derived(
    !wifi ? "Not available" : !wifi.on ? "Off" : radios?.wifi?.connected ? (radios.wifi.ssid ?? "Connected") : "Not connected",
  );
  const volIcon = $derived(live.volume?.muted || volume === 0 ? "volume-mute" : volume < 0.4 ? "volume-low" : "volume");
  const b = $derived(live.battery);

  // Mini calendar (Monday first); refreshed each time the panel opens.
  let today = $state(new Date());
  on("control-open", () => (today = new Date()));
  const monthName = $derived(today.toLocaleDateString(undefined, { month: "long" }));
  const calDays = $derived.by(() => {
    const first = new Date(today.getFullYear(), today.getMonth(), 1);
    const lead = (first.getDay() + 6) % 7;
    const n = new Date(today.getFullYear(), today.getMonth() + 1, 0).getDate();
    return [...Array(lead).fill(0), ...Array.from({ length: n }, (_, i) => i + 1)];
  });
</script>

<div class="panel" style="--panel-w:356px">
  <div class="cc" bind:this={content}>
    {#if has("connectivity")}
      <div class="row2">
        <div class="tile conn">
          <button class="item" onclick={() => toggleRadio(wifi, "wifi")} disabled={!wifi || busy === "wifi"}>
            <span class="circ" class:on={wifi?.on}><Icon name={wifi?.on ? "wifi" : "wifi-off"} size={16} stroke={2.2} /></span>
            <span class="lbl"><b>Wi-Fi</b><small>{wifiSub}</small></span>
          </button>
          <button class="item" onclick={() => toggleRadio(bt, "bluetooth")} disabled={!bt || busy === "bluetooth"}>
            <span class="circ" class:on={bt?.on}><Icon name="bluetooth" size={16} stroke={2.2} /></span>
            <span class="lbl"><b>Bluetooth</b><small>{!bt ? "Not available" : bt.on ? "On" : "Off"}</small></span>
          </button>
          <button class="item" onclick={() => settingsPage("ms-settings:network-airplanemode")}>
            <span class="circ"><Icon name="airplane" size={16} stroke={2.2} /></span>
            <span class="lbl"><b>Airplane Mode</b><small>Opens Settings</small></span>
          </button>
        </div>
        <div class="col">
          <button class="tile small" onclick={() => call("set_dark_mode", { dark: !live.systemDark })}>
            <span class="circ" class:on={live.systemDark}><Icon name="contrast" size={16} stroke={2.2} /></span>
            <span class="lbl"><b>Dark Mode</b><small>{live.systemDark ? "On" : "Off"}</small></span>
          </button>
          <button class="tile small" onclick={() => settingsPage("ms-settings:quiethours")}>
            <span class="circ"><Icon name="moon" size={16} stroke={2.2} /></span>
            <span class="lbl"><b>Focus</b><small>Opens Settings</small></span>
          </button>
        </div>
      </div>
    {:else if has("appearance")}
      <button class="tile small wide" onclick={() => call("set_dark_mode", { dark: !live.systemDark })}>
        <span class="circ" class:on={live.systemDark}><Icon name="contrast" size={16} stroke={2.2} /></span>
        <span class="lbl"><b>Dark Mode</b><small>{live.systemDark ? "On" : "Off"}</small></span>
      </button>
    {/if}

    {#if has("display")}
      <div class="tile slider-tile">
        <div class="head">
          <b>Display</b>
          <button class="link" onclick={() => settingsPage("ms-settings:nightlight")}>Night Light ↗</button>
        </div>
        {#if live.brightness}
          <div class="slide">
            <Icon name="sun" size={14} />
            <input
              type="range"
              class="slider"
              min="0"
              max="1"
              step="0.01"
              value={brightness}
              style="--p:{brightness * 100}%"
              oninput={(e) => setBrightness(+(e.currentTarget as HTMLInputElement).value)}
              onchange={() => setTimeout(() => (bLocal = null), 1500)}
            />
          </div>
        {:else}
          <div class="na">Brightness control is not available for this display. Windows exposes it for built-in panels and for monitors with DDC/CI enabled.</div>
        {/if}
      </div>
    {/if}

    {#if has("sound")}
      <div class="tile slider-tile">
        <div class="head">
          <b>Sound</b>
          <button class="link" onclick={() => settingsPage("ms-settings:sound")}>Output ↗</button>
        </div>
        <div class="slide">
          <button class="mute" aria-label={live.volume?.muted ? "Unmute" : "Mute"} onclick={() => call("set_mute", { muted: !live.volume?.muted })}>
            <Icon name={volIcon} size={15} />
          </button>
          <input
            type="range"
            class="slider"
            min="0"
            max="1"
            step="0.01"
            value={volume}
            style="--p:{volume * 100}%"
            oninput={(e) => setVolume(+(e.currentTarget as HTMLInputElement).value)}
            onchange={() => setTimeout(() => (vLocal = null), 600)}
          />
        </div>
      </div>
    {/if}

    {#if has("media")}
      <div class="tile media">
        {#if media}
          <div class="art">
            {#if live.art}<img src={live.art} alt="" />{:else}<Icon name="music" size={20} />{/if}
          </div>
          <div class="mi">
            <b class="ell">{media.title || "Unknown"}</b>
            <small class="ell">{media.artist || media.source}</small>
            {#if media.duration > 0}
              <div class="prog"><div style="width:{(pos / media.duration) * 100}%"></div></div>
              <small class="tabular t">{clock(pos)} / {clock(media.duration)}</small>
            {/if}
          </div>
          <div class="mc">
            <button aria-label="Previous" disabled={!media.canPrevious} onclick={() => call("media_command", { action: "previous" })}><Icon name="prev" size={15} /></button>
            <button aria-label="Play or pause" onclick={() => call("media_command", { action: "toggle" })}><Icon name={media.playing ? "pause" : "play"} size={19} /></button>
            <button aria-label="Next" disabled={!media.canNext} onclick={() => call("media_command", { action: "next" })}><Icon name="next" size={15} /></button>
          </div>
        {:else}
          <div class="art"><Icon name="music" size={20} /></div>
          <div class="mi"><b>Not Playing</b><small>Play something in any app</small></div>
        {/if}
      </div>
    {/if}

    {#if has("battery") && b?.present}
      <button class="tile line" onclick={() => settingsPage("ms-settings:batterysaver")}>
        <Icon name="battery" size={18} />
        <span class="grow"><b>Battery</b> <small>{b.charging ? "Charging" : b.pluggedIn ? "Plugged in" : b.saver ? "Battery saver on" : "On battery"}</small></span>
        <b class="tabular">{Math.round(b.percent)}%</b>
      </button>
    {/if}

    {#if has("shortcuts")}
      <div class="shortcuts">
        <button title="Lock" onclick={() => call("builtin", { name: "lock" })}><Icon name="lock" size={17} /><small>Lock</small></button>
        <button title="Screenshot" onclick={() => { call("hide_panel"); setTimeout(() => call("builtin", { name: "screenshot" }), 250); }}><Icon name="camera" size={17} /><small>Snip</small></button>
        <button title="Cast" onclick={() => settingsPage("ms-settings:project")}><Icon name="cast" size={17} /><small>Project</small></button>
        <button title="Glasswork settings" onclick={() => { call("open_panel", { name: "dashboard", section: "controlCenter" }); call("hide_panel"); }}><Icon name="sliders" size={17} /><small>Edit</small></button>
        <button title="Windows Settings" onclick={() => settingsPage("ms-settings:")}><Icon name="gear" size={17} /><small>Settings</small></button>
      </div>
    {/if}

    {#if has("calendar")}
      <div class="tile cal">
        <div class="calhead"><b>{monthName}</b><small>{today.getFullYear()}</small></div>
        <div class="grid">
          {#each ["M", "T", "W", "T", "F", "S", "S"] as d, i (i)}<span class="dow">{d}</span>{/each}
          {#each calDays as d, i (i)}
            <span class="day tabular" class:today={d === today.getDate()} class:empty={!d}>{d || ""}</span>
          {/each}
        </div>
      </div>
    {/if}

    {#if error}<div class="error">{error}</div>{/if}
  </div>
</div>

<style>
  /* Caelestia: rounder, pastel tonal toggles, accent progress. */
  :global(:root[data-style="caelestia"]) .tile {
    border-radius: 22px;
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.1);
  }
  :global(:root[data-style="caelestia"]) .circ.on {
    background: rgb(var(--tone-1-rgb));
    color: #1d1b26;
  }
  :global(:root[data-style="caelestia"]) .prog div {
    background: rgb(var(--tone-1-rgb));
  }
  :global(:root[data-style="caelestia"]) .media .art {
    border-radius: 16px;
  }
  /* Serpantinum: modular 6px cards, square toggles, amber/olive marks. */
  :global(:root[data-style="serpantinum"]) .tile {
    border-radius: 6px;
    background: rgb(255 255 255 / 0.04);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.07);
  }
  :global(:root[data-style="serpantinum"]) .shortcuts button {
    border-radius: 6px;
  }
  :global(:root[data-style="caelestia"]) .shortcuts button {
    border-radius: 18px;
  }
  :global(:root[data-style="serpantinum"]) .circ {
    border-radius: 5px;
  }
  :global(:root[data-style="serpantinum"]) .circ.on {
    background: rgb(var(--tone-1-rgb));
    color: #141414;
  }
  :global(:root[data-style="serpantinum"]) .prog div {
    background: linear-gradient(90deg, rgb(var(--tone-3-rgb)), rgb(var(--tone-1-rgb)));
  }
  :global(:root[data-style="serpantinum"]) .media .art {
    border-radius: 4px;
  }
  :global(:root[data-style="serpantinum"]) .t {
    font-family: var(--mono);
  }
  .cal {
    padding: 12px 14px;
  }
  .calhead {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-bottom: 6px;
  }
  .calhead small {
    color: var(--text-3);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
    text-align: center;
    font-size: 11.5px;
  }
  .dow {
    color: var(--text-3);
    font-size: 10px;
    font-weight: 600;
  }
  .day {
    height: 22px;
    line-height: 22px;
    border-radius: 99px;
  }
  .day.today {
    background: var(--accent);
    color: #fff;
    font-weight: 700;
  }
  :global(:root[data-style="caelestia"]) .day.today {
    background: rgb(var(--tone-1-rgb));
    color: #1d1b26;
  }
  :global(:root[data-style="serpantinum"]) .day.today {
    border-radius: 3px;
    color: #141414;
  }
  .cc {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
  }
  .tile {
    position: relative;
    border: 0;
    border-radius: 16px;
    background: var(--fill-2);
    box-shadow: inset 0 0 0 0.5px var(--stroke);
    color: var(--text);
    text-align: left;
    padding: 10px;
  }
  :global(:root[data-theme="light"]) .tile {
    background: rgb(255 255 255 / 0.55);
  }
  button.tile:hover {
    background: var(--fill-3);
  }
  .row2 {
    display: grid;
    grid-template-columns: 1.15fr 1fr;
    gap: 10px;
  }
  .conn {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    border: 0;
    background: transparent;
    border-radius: 10px;
    padding: 4px;
    text-align: left;
    color: var(--text);
    min-width: 0;
  }
  .item:hover:not(:disabled) {
    background: var(--fill);
  }
  .item:disabled {
    opacity: 0.6;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .small {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .wide {
    width: 100%;
  }
  .circ {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--control-off);
    color: var(--text);
    transition: background 0.2s;
  }
  .circ.on {
    background: var(--accent);
    color: #fff;
  }
  .lbl {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.25;
  }
  .lbl b {
    font-size: 12.5px;
    font-weight: 600;
  }
  .lbl small,
  .mi small,
  .line small {
    font-size: 11px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .slider-tile {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px 12px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12.5px;
  }
  .link {
    border: 0;
    background: transparent;
    color: var(--text-2);
    font-size: 11px;
    padding: 2px 4px;
    border-radius: 5px;
  }
  .link:hover {
    background: var(--fill);
    color: var(--text);
  }
  .slide {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-2);
  }
  .slide input {
    flex: 1;
  }
  .mute {
    display: grid;
    place-items: center;
    border: 0;
    background: transparent;
    color: var(--text-2);
    width: 22px;
    height: 22px;
    padding: 0;
    border-radius: 6px;
  }
  .mute:hover {
    background: var(--fill);
  }
  .na {
    font-size: 11px;
    color: var(--text-2);
    line-height: 1.4;
  }
  .media {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .art {
    flex: none;
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 9px;
    overflow: hidden;
    background: var(--fill-2);
    color: var(--text-2);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .mi {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    font-size: 12.5px;
  }
  .ell {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .prog {
    height: 3px;
    margin: 5px 0 2px;
    border-radius: 2px;
    background: var(--fill-3);
    overflow: hidden;
  }
  .prog div {
    height: 100%;
    background: var(--text);
    transition: width 1s linear;
  }
  .t {
    font-size: 10px !important;
  }
  .mc {
    display: flex;
    align-items: center;
  }
  .mc button {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
  }
  .mc button:hover {
    background: var(--fill);
  }
  .mc button:disabled {
    opacity: 0.35;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    font-size: 12.5px;
  }
  .grow {
    flex: 1;
  }
  .shortcuts {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 6px;
  }
  .shortcuts button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 9px 0 7px;
    border: 0;
    border-radius: 14px;
    background: var(--fill-2);
    box-shadow: inset 0 0 0 0.5px var(--stroke);
    color: var(--text);
  }
  :global(:root[data-theme="light"]) .shortcuts button {
    background: rgb(255 255 255 / 0.55);
  }
  .shortcuts button:hover {
    background: var(--fill-3);
  }
  .shortcuts small {
    font-size: 10px;
    color: var(--text-2);
  }
  .error {
    font-size: 11.5px;
    color: #ff453a;
    padding: 0 4px;
  }
</style>
