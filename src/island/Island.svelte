<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { call, on } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { reportRegions } from "../lib/regions";
  import { clock, bytes, rate, pct } from "../lib/format";
  import { dominantColor } from "../lib/color";
  import Icon from "../lib/Icon.svelte";

  type Activity = { kind: string; [k: string]: any };

  let el: HTMLDivElement | undefined = $state();
  let expanded = $state(false);
  let hovering = $state(false);
  let activity = $state<Activity | null>(null);
  let history = $state<{ at: number; text: string; icon: string }[]>([]);
  let downloads = $state<{ name: string; received: number; speed: number }[]>([]);
  let modules = $state<Record<string, { title: string; glyph: string; text: string }>>({});
  let page = $state<string>("media");
  let now = $state(performance.now());
  let artColor = $state("#ffffff");
  let timerMinutes = $state(5);
  let timerMode = $state<"timer" | "stopwatch">("timer");
  let privacy = $state<{ mic: string[]; camera: string[] }>({ mic: [], camera: [] });
  let focus = $state(false);
  let wifi = $state<{ connected: boolean; ssid: string | null; signal: number } | null>(null);

  // Stopwatch: kept in localStorage so it survives the island reloading.
  type Stopwatch = { running: boolean; start: number; acc: number; laps: number[] };
  let sw = $state<Stopwatch>(JSON.parse(localStorage.getItem("gw-stopwatch") ?? "null") ?? { running: false, start: 0, acc: 0, laps: [] });
  const swSave = () => localStorage.setItem("gw-stopwatch", JSON.stringify(sw));
  // `now` ticks while the stopwatch runs, which re-evaluates this.
  const swElapsed = $derived((void now, sw.acc + (sw.running ? Math.max(0, Date.now() - sw.start) : 0)));
  function swToggle() {
    if (sw.running) sw = { ...sw, running: false, acc: sw.acc + (Date.now() - sw.start) };
    else sw = { ...sw, running: true, start: Date.now() };
    swSave();
  }
  function swLap() {
    if (sw.running) {
      sw = { ...sw, laps: [sw.acc + (Date.now() - sw.start), ...sw.laps].slice(0, 20) };
      swSave();
    }
  }
  function swReset() {
    sw = { running: false, start: 0, acc: 0, laps: [] };
    swSave();
  }
  const swText = (ms: number) => {
    const cs = Math.floor(ms / 10) % 100;
    return `${clock(Math.floor(ms / 1000))}.${String(cs).padStart(2, "0")}`;
  };
  let hoverTimer: number | undefined;
  let leaveTimer: number | undefined;
  let activityTimer: number | undefined;

  const s = $derived(live.effective?.island);
  const media = $derived(live.media);
  const timer = $derived(live.timer);
  const timerLeft = $derived(
    timer && timer.running ? (timer.paused ? timer.remaining : Math.max(0, timer.remaining - (now - live.timerAt) / 1000)) : 0,
  );
  const position = $derived(
    media ? Math.min(media.duration || Infinity, media.position + (media.playing ? (now - live.mediaAt) / 1000 : 0)) : 0,
  );

  const pages = $derived.by(() => {
    if (!s) return [] as string[];
    const out: string[] = [];
    for (const m of s.modules) {
      if (m === "media" && s.showMedia) out.push("media");
      if (m === "timer" && s.showTimer) out.push("timer");
      if (m === "system" && s.showSystem) out.push("system");
      if (m === "battery" && s.showBattery && live.battery?.present) out.push("battery");
    }
    if (s.showNetwork) out.push("network");
    if (s.showDownloads && downloads.length) out.push("downloads");
    if (s.showNotifications) out.push("notifications");
    if (Object.keys(modules).length) out.push("extensions");
    return out;
  });

  // What the collapsed island shows when nothing transient is happening.
  const compact = $derived.by(() => {
    if (!s) return "idle";
    if (s.showTimer && timer?.running) return "timer";
    if (s.showTimer && sw.running) return "stopwatch";
    if (s.showMedia && media?.playing) return "media";
    if (s.showDownloads && downloads.length) return "download";
    return "idle";
  });

  const view = $derived(expanded ? "expanded" : activity ? "activity" : compact);
  // Privacy and Focus dots ride on the right end of the collapsed island.
  const micOn = $derived(!!s?.showPrivacy && privacy.mic.length > 0);
  const camOn = $derived(!!s?.showPrivacy && privacy.camera.length > 0);
  const focusOn = $derived(!!s?.showFocus && focus);
  const live_dots = $derived(micOn || camOn || focusOn);
  const motion = $derived(
    s?.animation === "snappy"
      ? { d: 0.28, e: "var(--ease-out)" }
      : s?.animation === "smooth"
        ? { d: 0.45, e: "var(--ease)" }
        : { d: 0.5, e: "var(--spring)" },
  );
  const bg = $derived.by(() => {
    if (!s?.color) return "";
    const n = parseInt(s.color.slice(1), 16);
    return `rgb(${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255} / ${s.opacity})`;
  });

  // Serpantinum squares the island off into its 8px module grid.
  const corner = (r: number) => (live.effective?.appearance.style === "serpantinum" ? Math.min(r, 9) : r);
  const size = $derived.by(() => {
    const base = s?.width ?? 190;
    if (view === "expanded") {
      const h = page === "media" ? 188 : page === "timer" ? (timerMode === "stopwatch" && sw.laps.length ? 214 : 186) : page === "notifications" ? 196 : 164;
      return { w: Math.max(360, s?.expandedWidth ?? 420), h, r: 38 };
    }
    if (view === "activity" && activity) {
      switch (activity.kind) {
        case "volume":
        case "brightness":
          return { w: Math.max(base + 130, 320), h: 38, r: 19 };
        case "track":
          return { w: 380, h: 56, r: 28 };
        case "timer-done":
          return { w: 360, h: 64, r: 32 };
        default:
          return { w: Math.max(base + 110, 300), h: 40, r: 20 };
      }
    }
    if (view === "media" || view === "timer" || view === "stopwatch" || view === "download") return { w: base + 84 + (live_dots ? 16 : 0), h: 36, r: 18 };
    if (live_dots) return { w: base + 28, h: 34, r: 17 };
    return { w: base, h: 34, r: 17 };
  });

  function showActivity(a: Activity) {
    if (!s) return;
    if (a.kind === "timer-start") return;
    activity = a;
    const text = describe(a);
    if (text) history = [{ at: Date.now(), text: text.text, icon: text.icon }, ...history].slice(0, 6);
    clearTimeout(activityTimer);
    const secs = a.kind === "timer-done" ? 8 : s.activitySeconds;
    activityTimer = window.setTimeout(() => (activity = null), secs * 1000);
  }

  function describe(a: Activity): { text: string; icon: string } | null {
    switch (a.kind) {
      case "track":
        return { text: `${a.title} — ${a.artist}`, icon: "music" };
      case "power":
        return { text: a.plugged ? `Charging · ${a.percent}%` : `On battery · ${a.percent}%`, icon: "bolt" };
      case "battery-low":
        return { text: `Battery low · ${a.percent}%`, icon: "battery" };
      case "download-done":
        return { text: `Downloaded ${a.name}`, icon: "download" };
      case "download-stopped":
        return { text: `Download stopped: ${a.name}`, icon: "download" };
      case "timer-done":
        return { text: `${a.label} finished`, icon: "timer" };
      case "toggle":
        return { text: `${a.label} ${a.on ? "on" : "off"}`, icon: "sliders" };
      default:
        return null;
    }
  }

  function enter() {
    hovering = true;
    clearTimeout(leaveTimer);
    if (s?.expandOnHover && !expanded) {
      clearTimeout(hoverTimer);
      hoverTimer = window.setTimeout(() => open(), 260);
    }
  }

  function leave() {
    hovering = false;
    clearTimeout(hoverTimer);
    clearTimeout(leaveTimer);
    leaveTimer = window.setTimeout(() => (expanded = false), 420);
  }

  function open() {
    if (pages.length === 0) return;
    if (!expanded) {
      if (media?.playing && pages.includes("media")) page = "media";
      else if (timer?.running && pages.includes("timer")) page = "timer";
      else if (!pages.includes(page)) page = pages[0];
    }
    activity = null;
    expanded = true;
  }

  function wheel(e: WheelEvent) {
    if (!live.volume) return;
    e.preventDefault();
    const next = Math.min(1, Math.max(0, live.volume.level + (e.deltaY < 0 ? 0.04 : -0.04)));
    call("set_volume", { level: next });
  }

  const media_cmd = (action: string, value?: number) => call("media_command", { action, value }).catch(() => {});

  function seek(e: MouseEvent) {
    if (!media?.canSeek || !media.duration) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    media_cmd("seek", ((e.clientX - r.left) / r.width) * media.duration);
  }

  function startTimer(mins: number) {
    call("timer_start", { secs: Math.round(mins * 60), label: "Timer" });
  }

  const timerCtl = (action: string, secs?: number) => call("timer_control", { action, secs });

  // Keep hit regions in sync with the animated island.
  function sync() {
    if (el) reportRegions([el], 4);
  }

  $effect(() => {
    size.w;
    size.h;
    // Report the target size immediately (so the cursor can reach it), and
    // again after the spring settles.
    tick().then(sync);
    const t = setTimeout(sync, 520);
    return () => clearTimeout(t);
  });

  $effect(() => {
    if (live.art) dominantColor(live.art).then((c) => (artColor = c));
    else artColor = "#ffffff";
  });

  onMount(() => {
    // 4 updates a second is plenty for clocks and progress bars (motion
    // between them is CSS); a timer, unlike a frame loop, lets the GPU idle.
    const clockTimer = setInterval(() => {
      // Only the expanded view and a running timer show moving times.
      if (document.documentElement.dataset.hidden) return;
      if (expanded || (live.timer?.running && !live.timer.paused) || sw.running) now = performance.now();
    }, 250);
    const subs = [
      on<Activity>("activity", showActivity),
      on<any[]>("downloads", (d) => (downloads = d)),
      on<{ id: string; title: string; glyph: string; text: string }>("module", (m) => {
        modules = { ...modules, [m.id]: { title: m.title, glyph: m.glyph, text: m.text } };
      }),
      on<{ mic: string[]; camera: string[] }>("privacy", (p) => (privacy = p)),
      on<boolean>("focus", (f) => (focus = f)),
      on<boolean>("hover", (inside) => {
        if (!inside) leave();
      }),
    ];
    call<Activity | null>("last_activity");
    call<boolean>("focus_get").then((f) => (focus = f));
    call<any>("radios_get").then((r) => (wifi = r?.wifi ?? null)).catch(() => {});
    sync();
    return () => {
      clearInterval(clockTimer);
      subs.forEach((p) => p.then((u) => u()));
    };
  });

  const pageIcon: Record<string, string> = {
    media: "music",
    timer: "timer",
    system: "gauge",
    battery: "battery",
    downloads: "download",
    notifications: "bell",
    extensions: "puzzle",
    network: "wifi",
  };
</script>

{#if s}
  <div class="stage" style="padding-top:{s.offsetY}px">
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div
      bind:this={el}
      class="island {s.style}"
      class:expanded
      class:dotted={live_dots && !expanded}
      style="width:{size.w}px;height:{size.h}px;border-radius:{corner(size.r)}px;--art:{artColor};--mdur:{motion.d}s;--mease:{motion.e}{bg ? `;background:${bg}` : ''}"
      onmouseenter={enter}
      onmouseleave={leave}
      onwheel={wheel}
      onclick={() => !expanded && open()}
      ondblclick={() => call("open_panel", { name: "control" })}
    >
      {#if live_dots && !expanded && view !== "activity"}
        <div class="dots" transition:fade={{ duration: 150 }}>
          {#if focusOn}<span class="focus-dot" title="Focus"><Icon name="moon" size={10} /></span>{/if}
          {#if camOn}<span class="pdot cam" title="Camera in use: {privacy.camera.join(', ')}"></span>{/if}
          {#if micOn}<span class="pdot mic" title="Microphone in use: {privacy.mic.join(', ')}"></span>{/if}
        </div>
      {/if}
      {#key view + (view === "activity" ? activity?.kind : "") + (view === "expanded" ? page + timerMode : "")}
        <div class="content" in:fade={{ duration: 200, delay: 110 }} out:fade={{ duration: 70 }}>
          {#if view === "idle"}
            <div class="idle"></div>
          {:else if view === "stopwatch"}
            <div class="row compact">
              <Icon name="clock" size={15} style="color:#ff9f0a" />
              <span class="tabular timer-s">{clock(Math.floor(swElapsed / 1000))}</span>
            </div>
          {:else if view === "media" && media}
            <div class="row compact">
              {#if live.art}<img class="art-s" src={live.art} alt="" />{:else}<span class="art-s ph"><Icon name="music" size={12} /></span>{/if}
              <div class="eq" class:paused={!media.playing}><i></i><i></i><i></i><i></i></div>
            </div>
          {:else if view === "timer" && timer}
            <div class="row compact">
              <Icon name="timer" size={16} style="color:#ff9f0a" />
              <span class="tabular timer-s" class:paused={timer.paused}>{clock(timerLeft)}</span>
            </div>
          {:else if view === "download"}
            <div class="row compact">
              <span class="dl-ring"><Icon name="download" size={13} /></span>
              <span class="tabular small">{rate(downloads.reduce((a, d) => a + d.speed, 0))}</span>
            </div>
          {:else if view === "activity" && activity}
            {#if activity.kind === "volume" || activity.kind === "brightness"}
              {@const level = activity.level as number}
              <div class="row hud">
                <Icon
                  name={activity.kind === "brightness" ? "sun" : activity.muted || level === 0 ? "volume-mute" : level < 0.5 ? "volume-low" : "volume"}
                  size={17}
                />
                <div class="hud-bar"><div style="width:{activity.muted ? 0 : level * 100}%"></div></div>
                <span class="tabular small">{activity.muted ? "Muted" : pct(level * 100)}</span>
              </div>
            {:else if activity.kind === "track"}
              <div class="row track">
                {#if live.art}<img class="art-m" src={live.art} alt="" />{/if}
                <div class="col">
                  <span class="t1">{activity.title}</span>
                  <span class="t2">{activity.artist}</span>
                </div>
                <div class="eq big"><i></i><i></i><i></i><i></i></div>
              </div>
            {:else if activity.kind === "timer-done"}
              <div class="row done">
                <span class="badge orange"><Icon name="timer" size={18} /></span>
                <div class="col">
                  <span class="t1">{activity.label} finished</span>
                  <span class="t2">Time's up</span>
                </div>
                <button class="pill-btn" onclick={(e) => { e.stopPropagation(); activity = null; }}>Dismiss</button>
              </div>
            {:else}
              {@const d = describe(activity)}
              <div class="row hud">
                {#if activity.kind === "power"}
                  <Icon name="bolt" size={16} style="color:#30d158" />
                  <span class="grow">{activity.plugged ? "Charging" : "On Battery"}</span>
                  <span class="tabular small" style="color:#30d158">{activity.percent}%</span>
                {:else if activity.kind === "battery-low"}
                  <Icon name="battery" size={18} style="color:#ff453a" />
                  <span class="grow">Low Battery</span>
                  <span class="tabular small" style="color:#ff453a">{activity.percent}%</span>
                {:else if activity.kind === "toggle"}
                  <span class="grow">{activity.label}</span>
                  <span class="small" style="color:{activity.on ? '#30d158' : 'rgba(255,255,255,.5)'}">{activity.on ? "On" : "Off"}</span>
                {:else if d}
                  <Icon name={d.icon} size={16} style="color:#0a84ff" />
                  <span class="grow ellipsis">{d.text}</span>
                {/if}
              </div>
            {/if}
          {:else if view === "expanded"}
            <div class="exp">
              {#if pages.length > 1}
                <nav class="tabs">
                  {#each pages as p (p)}
                    <button class:on={p === page} onclick={(e) => { e.stopPropagation(); page = p; }} title={p}>
                      <Icon name={pageIcon[p]} size={14} />
                    </button>
                  {/each}
                </nav>
              {/if}

              {#if page === "media"}
                {#if media}
                  <div class="media">
                    {#if live.art}<img class="art-l" src={live.art} alt="" />{:else}<div class="art-l ph"><Icon name="music" size={26} /></div>{/if}
                    <div class="meta">
                      <span class="t1 big">{media.title}</span>
                      <span class="t2">{media.artist}{media.album && media.album !== media.title ? ` — ${media.album}` : ""}</span>
                      <span class="src">{media.source}</span>
                    </div>
                    <div class="eq big" class:paused={!media.playing}><i></i><i></i><i></i><i></i></div>
                  </div>
                  {#if media.duration > 0}
                    <div class="progress">
                      <span class="tabular tiny">{clock(position)}</span>
                      <!-- svelte-ignore a11y_click_events_have_key_events -->
                      <!-- svelte-ignore a11y_no_static_element_interactions -->
                      <div class="bar" onclick={(e) => { e.stopPropagation(); seek(e); }}>
                        <div style="width:{(position / media.duration) * 100}%"></div>
                      </div>
                      <span class="tabular tiny">-{clock(media.duration - position)}</span>
                    </div>
                  {/if}
                  <div class="controls">
                    <button class="ctl" disabled={!media.canPrevious} onclick={(e) => { e.stopPropagation(); media_cmd("previous"); }}><Icon name="prev" size={22} /></button>
                    <button class="ctl main" onclick={(e) => { e.stopPropagation(); media_cmd("toggle"); }}>
                      <Icon name={media.playing ? "pause" : "play"} size={28} />
                    </button>
                    <button class="ctl" disabled={!media.canNext} onclick={(e) => { e.stopPropagation(); media_cmd("next"); }}><Icon name="next" size={22} /></button>
                  </div>
                {:else}
                  <div class="empty"><Icon name="music" size={22} /><span>Nothing playing</span><span class="t2">Play music in Spotify, a browser or any media app</span></div>
                {/if}
              {:else if page === "timer"}
                <div class="mode">
                  <button class:on={timerMode === "timer"} onclick={(e) => { e.stopPropagation(); timerMode = "timer"; }}>Timer</button>
                  <button class:on={timerMode === "stopwatch"} onclick={(e) => { e.stopPropagation(); timerMode = "stopwatch"; }}>Stopwatch</button>
                </div>
                {#if timerMode === "stopwatch"}
                  <div class="timer-run">
                    <div class="col">
                      <span class="t2">{sw.running ? "Running" : sw.acc ? "Paused" : "Stopwatch"}</span>
                      <span class="tabular huge">{swText(swElapsed)}</span>
                    </div>
                    <div class="timer-btns">
                      <button class="round" disabled={!sw.running} onclick={(e) => { e.stopPropagation(); swLap(); }}>Lap</button>
                      <button class="round accent" onclick={(e) => { e.stopPropagation(); swToggle(); }}><Icon name={sw.running ? "pause" : "play"} size={18} /></button>
                      <button class="round danger" disabled={!sw.acc && !sw.running} onclick={(e) => { e.stopPropagation(); swReset(); }}><Icon name="close" size={16} /></button>
                    </div>
                  </div>
                  {#if sw.laps.length}
                    <div class="laps">
                      {#each sw.laps.slice(0, 3) as l, i (i)}
                        <span><span class="t2">Lap {sw.laps.length - i}</span> <b class="tabular">{swText(l)}</b></span>
                      {/each}
                    </div>
                  {/if}
                {:else if timer?.running}
                  <div class="timer-run">
                    <div class="ring" style="--p:{timer.total ? (timerLeft / timer.total) * 100 : 0}">
                      <Icon name="timer" size={20} />
                    </div>
                    <div class="col">
                      <span class="t2">{timer.label}{timer.paused ? " · Paused" : ""}</span>
                      <span class="tabular huge">{clock(timerLeft)}</span>
                    </div>
                    <div class="timer-btns">
                      <button class="round" onclick={(e) => { e.stopPropagation(); timerCtl("add", 60); }}>+1</button>
                      <button class="round accent" onclick={(e) => { e.stopPropagation(); timerCtl(timer.paused ? "resume" : "pause"); }}>
                        <Icon name={timer.paused ? "play" : "pause"} size={18} />
                      </button>
                      <button class="round danger" onclick={(e) => { e.stopPropagation(); timerCtl("cancel"); }}><Icon name="close" size={16} /></button>
                    </div>
                  </div>
                {:else}
                  <div class="timer-set">
                    <div class="stepper">
                      <button class="round" onclick={(e) => { e.stopPropagation(); timerMinutes = Math.max(1, timerMinutes - (timerMinutes > 10 ? 5 : 1)); }}><Icon name="minus" size={16} /></button>
                      <span class="tabular huge">{timerMinutes}<small> min</small></span>
                      <button class="round" onclick={(e) => { e.stopPropagation(); timerMinutes = Math.min(600, timerMinutes + (timerMinutes >= 10 ? 5 : 1)); }}><Icon name="plus" size={16} /></button>
                      <button class="round accent start" onclick={(e) => { e.stopPropagation(); startTimer(timerMinutes); }}><Icon name="play" size={18} /></button>
                    </div>
                    <div class="chips">
                      {#each [1, 3, 5, 10, 15, 25, 45, 60] as m}
                        <button onclick={(e) => { e.stopPropagation(); startTimer(m); }}>{m}m</button>
                      {/each}
                    </div>
                  </div>
                {/if}
              {:else if page === "system"}
                {@const m = live.metrics}
                <div class="sys">
                  {#each [
                    { k: "CPU", v: m?.cpu ?? 0, c: "#0a84ff" },
                    { k: "RAM", v: m ? (m.memUsed / m.memTotal) * 100 : 0, c: "#bf5af2" },
                    { k: "GPU", v: m?.gpu ?? 0, c: "#30d158" },
                  ] as g}
                    <div class="gauge" style="--p:{g.v};--c:{g.c}">
                      <div class="g-ring"><span class="tabular">{Math.round(g.v)}</span></div>
                      <span class="t2">{g.k}</span>
                    </div>
                  {/each}
                  <div class="net">
                    <span><Icon name="arrow-down" size={13} /> <b class="tabular">{rate(m?.netDown ?? 0)}</b></span>
                    <span><Icon name="arrow-up" size={13} /> <b class="tabular">{rate(m?.netUp ?? 0)}</b></span>
                    <span class="t2">{m ? `${bytes(m.memUsed)} of ${bytes(m.memTotal, 0)}` : ""}</span>
                  </div>
                </div>
              {:else if page === "battery" && live.battery}
                {@const b = live.battery}
                <div class="batt">
                  <div class="batt-big" class:low={b.percent <= 20 && !b.pluggedIn}>
                    <div style="width:{Math.max(0, b.percent)}%"></div>
                    {#if b.charging}<Icon name="bolt" size={18} />{/if}
                  </div>
                  <div class="col">
                    <span class="tabular huge">{b.percent}%</span>
                    <span class="t2">{b.charging ? "Charging" : b.pluggedIn ? "Plugged in" : b.secondsLeft ? `${clock(b.secondsLeft)} remaining` : "On battery"}{b.saver ? " · Energy saver" : ""}</span>
                  </div>
                </div>
              {:else if page === "network"}
                {@const m = live.metrics}
                <div class="netpage">
                  <div class="net-head">
                    <span class="badge blue"><Icon name="wifi" size={17} /></span>
                    <div class="col">
                      <span class="t1">{wifi?.connected ? (wifi.ssid ?? "Wi-Fi") : m?.netKind || "Network"}</span>
                      <span class="t2">{wifi?.connected ? `Signal ${wifi.signal}%` : m?.netKind ? "Connected" : "Offline"}</span>
                    </div>
                  </div>
                  <div class="rates">
                    <div><span class="t2"><Icon name="arrow-down" size={12} /> Download</span><b class="tabular">{rate(m?.netDown ?? 0)}</b></div>
                    <div><span class="t2"><Icon name="arrow-up" size={12} /> Upload</span><b class="tabular">{rate(m?.netUp ?? 0)}</b></div>
                  </div>
                </div>
              {:else if page === "downloads"}
                <div class="list">
                  {#each downloads as d}
                    <div class="li"><span class="dl-ring"><Icon name="download" size={13} /></span><span class="grow ellipsis">{d.name}</span><span class="tabular t2">{bytes(d.received)} · {rate(d.speed)}</span></div>
                  {/each}
                </div>
              {:else if page === "notifications"}
                <div class="list">
                  {#if history.length === 0}
                    <div class="empty small-empty"><Icon name="bell" size={20} /><span class="t2">No recent activity</span></div>
                  {/if}
                  {#each history.slice(0, 4) as h}
                    <div class="li"><Icon name={h.icon} size={15} /><span class="grow ellipsis">{h.text}</span><span class="t2 tiny">{new Date(h.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}</span></div>
                  {/each}
                </div>
              {:else if page === "extensions"}
                <div class="list">
                  {#each Object.entries(modules) as [, m]}
                    <div class="li"><span class="glyph">{m.glyph || "◆"}</span><span class="t2">{m.title}</span><span class="grow ellipsis right">{m.text}</span></div>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/key}
    </div>
  </div>
{/if}

<style>
  .stage {
    position: fixed;
    inset: 0;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    pointer-events: none;
  }
  .island {
    pointer-events: auto;
    position: relative;
    overflow: hidden;
    background: #000;
    color: #f5f5f7;
    box-shadow:
      0 10px 30px -6px rgb(0 0 0 / 0.5),
      inset 0 0 0 0.5px rgb(255 255 255 / 0.06);
    transition:
      width calc(var(--mdur, 0.5s) * var(--speed)) var(--mease, var(--spring)),
      height calc(var(--mdur, 0.5s) * var(--speed)) var(--mease, var(--spring)),
      border-radius calc(var(--mdur, 0.5s) * var(--speed)) var(--mease, var(--spring)),
      box-shadow calc(0.3s * var(--speed));
    will-change: width, height;
  }
  :global(:root[data-style="caelestia"]) .island {
    box-shadow:
      0 10px 30px -10px rgb(0 0 0 / 0.45),
      inset 0 0 0 1px rgb(var(--tone-1-rgb) / 0.22);
  }
  :global(:root[data-style="serpantinum"]) .island {
    box-shadow:
      0 10px 26px -10px rgb(0 0 0 / 0.7),
      inset 0 0 0 1px rgb(255 255 255 / 0.08),
      inset 0 -2px 0 rgb(var(--tone-1-rgb) / 0.7);
  }
  .island.glass {
    background: linear-gradient(180deg, rgb(48 48 56 / 0.92), rgb(18 18 22 / 0.94));
    box-shadow:
      0 14px 36px -8px rgb(0 0 0 / 0.55),
      inset 0 1px 0 rgb(255 255 255 / 0.16),
      inset 0 0 0 0.5px rgb(255 255 255 / 0.12);
  }
  .island.expanded {
    box-shadow:
      0 24px 60px -12px rgb(0 0 0 / 0.65),
      inset 0 0 0 0.5px rgb(255 255 255 / 0.08);
  }
  .island.dotted .row.compact {
    padding-right: 34px;
  }
  .dots {
    position: absolute;
    right: 10px;
    top: 0;
    bottom: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 5px;
    pointer-events: none;
  }
  .pdot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .pdot.mic {
    background: #ff9f0a;
    box-shadow: 0 0 6px #ff9f0a;
  }
  .pdot.cam {
    background: #30d158;
    box-shadow: 0 0 6px #30d158;
  }
  .focus-dot {
    display: grid;
    place-items: center;
    color: #a29bfe;
  }
  .mode {
    display: flex;
    gap: 2px;
    margin: 0 auto 4px;
    padding: 2px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.08);
    width: max-content;
  }
  .mode button {
    border: 0;
    background: transparent;
    color: rgb(255 255 255 / 0.6);
    padding: 3px 12px;
    border-radius: 7px;
    font-size: 11.5px;
    font-weight: 600;
  }
  .mode button.on {
    background: rgb(255 255 255 / 0.16);
    color: #fff;
  }
  .laps {
    display: flex;
    justify-content: center;
    gap: 16px;
    font-size: 11.5px;
    padding: 2px 18px 0;
  }
  .netpage {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 6px 22px;
  }
  .net-head {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .rates {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .rates > div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.07);
  }
  .rates b {
    font-size: 18px;
    font-weight: 650;
  }
  .content {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 100%;
    padding: 0 14px;
  }
  .row.compact {
    justify-content: space-between;
    padding: 0 12px 0 8px;
  }
  .row.hud {
    padding: 0 16px;
  }
  .col {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .ellipsis,
  .t1,
  .t2 {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .right {
    text-align: right;
  }
  .t1 {
    font-weight: 600;
    font-size: 13px;
  }
  .t1.big {
    font-size: 15px;
  }
  .t2 {
    color: rgb(255 255 255 / 0.58);
    font-size: 12px;
  }
  .small {
    font-size: 12px;
    font-weight: 600;
  }
  .tiny {
    font-size: 10.5px;
    color: rgb(255 255 255 / 0.55);
  }
  .art-s {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    object-fit: cover;
  }
  .art-m {
    width: 38px;
    height: 38px;
    border-radius: 9px;
    object-fit: cover;
  }
  .art-l {
    width: 64px;
    height: 64px;
    border-radius: 14px;
    object-fit: cover;
    box-shadow: 0 6px 18px -4px rgb(0 0 0 / 0.6);
    flex: none;
  }
  .ph {
    display: grid;
    place-items: center;
    background: rgb(255 255 255 / 0.1);
  }
  .timer-s {
    font-weight: 600;
    color: #ff9f0a;
    font-size: 14px;
  }
  .timer-s.paused {
    opacity: 0.55;
  }

  /* Equalizer bars tinted with the album art color. */
  .eq {
    display: flex;
    align-items: center;
    gap: 2.5px;
    height: 16px;
  }
  .eq i {
    width: 3px;
    height: 100%;
    border-radius: 2px;
    background: var(--art);
    transform-origin: center;
    animation: eq 0.9s ease-in-out infinite alternate;
  }
  .eq.big {
    height: 20px;
    gap: 3px;
  }
  .eq.big i {
    width: 3.5px;
  }
  .eq i:nth-child(2) {
    animation-duration: 0.7s;
    animation-delay: -0.3s;
  }
  .eq i:nth-child(3) {
    animation-duration: 1.1s;
    animation-delay: -0.5s;
  }
  .eq i:nth-child(4) {
    animation-duration: 0.8s;
    animation-delay: -0.1s;
  }
  .eq.paused i {
    animation-play-state: paused;
    transform: scaleY(0.25);
  }
  @keyframes eq {
    0% {
      transform: scaleY(0.25);
    }
    100% {
      transform: scaleY(1);
    }
  }

  .hud-bar {
    flex: 1;
    height: 5px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.18);
    overflow: hidden;
  }
  .hud-bar div {
    height: 100%;
    background: #fff;
    border-radius: 3px;
    transition: width calc(0.15s * var(--speed)) var(--ease);
  }

  .badge {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
  }
  .badge.blue {
    background: rgb(10 132 255 / 0.2);
    color: #0a84ff;
  }
  .badge.orange {
    background: rgb(255 159 10 / 0.2);
    color: #ff9f0a;
  }
  .pill-btn {
    border: 0;
    height: 28px;
    padding: 0 14px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.16);
    font-weight: 600;
    font-size: 12px;
  }
  .pill-btn:hover {
    background: rgb(255 255 255 / 0.24);
  }
  .row.done {
    padding: 0 12px 0 13px;
  }

  /* Expanded */
  .exp {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 16px 22px 14px;
  }
  .tabs {
    position: absolute;
    top: 10px;
    right: 16px;
    display: flex;
    gap: 2px;
    z-index: 2;
  }
  .tabs button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: rgb(255 255 255 / 0.4);
    transition: all calc(0.15s * var(--speed));
  }
  .tabs button:hover {
    color: #fff;
    background: rgb(255 255 255 / 0.1);
  }
  .tabs button.on {
    color: #fff;
    background: rgb(255 255 255 / 0.16);
  }
  .media {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 6px;
    padding-right: 4px;
  }
  .meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
    gap: 1px;
    padding-right: 70px;
  }
  .src {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--art);
    font-weight: 600;
    margin-top: 3px;
  }
  .progress {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 14px;
  }
  .bar {
    flex: 1;
    height: 5px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.18);
    overflow: hidden;
    cursor: pointer;
    transition: height calc(0.15s * var(--speed));
  }
  .bar:hover {
    height: 7px;
  }
  .bar div {
    height: 100%;
    background: rgb(255 255 255 / 0.92);
    border-radius: 3px;
  }
  .controls {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 26px;
    margin-top: 8px;
  }
  .ctl {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: #fff;
    transition: transform calc(0.2s * var(--speed)) var(--ease), background calc(0.15s * var(--speed));
  }
  .ctl:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .ctl:active {
    transform: scale(0.88);
  }
  .ctl:disabled {
    opacity: 0.3;
  }
  .ctl.main {
    width: 46px;
    height: 46px;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: rgb(255 255 255 / 0.8);
  }
  .small-empty {
    padding-top: 26px;
  }

  .timer-run {
    display: flex;
    align-items: center;
    gap: 16px;
    flex: 1;
  }
  .ring {
    --p: 0;
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 50%;
    color: #ff9f0a;
    background:
      radial-gradient(closest-side, #000 82%, transparent 84% 100%),
      conic-gradient(#ff9f0a calc(var(--p) * 1%), rgb(255 159 10 / 0.2) 0);
    flex: none;
  }
  .huge {
    font-size: 34px;
    font-weight: 300;
    letter-spacing: -0.02em;
    line-height: 1.1;
  }
  .huge small {
    font-size: 15px;
    font-weight: 500;
    color: rgb(255 255 255 / 0.5);
  }
  .timer-btns,
  .stepper {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .stepper {
    margin-top: 10px;
    justify-content: center;
    gap: 14px;
  }
  .round {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.14);
    font-weight: 650;
    font-size: 13px;
    transition: transform calc(0.18s * var(--speed)) var(--ease), filter calc(0.15s * var(--speed));
  }
  .round:hover {
    filter: brightness(1.25);
  }
  .round:active {
    transform: scale(0.9);
  }
  .round.accent {
    background: rgb(255 159 10 / 0.28);
    color: #ff9f0a;
  }
  .round.danger {
    background: rgb(255 69 58 / 0.22);
    color: #ff453a;
  }
  .round.start {
    margin-left: 6px;
  }
  .timer-set .huge {
    min-width: 120px;
    text-align: center;
  }
  .chips {
    display: flex;
    gap: 6px;
    justify-content: center;
    margin-top: 16px;
  }
  .chips button {
    border: 0;
    height: 26px;
    padding: 0 10px;
    border-radius: 13px;
    background: rgb(255 255 255 / 0.1);
    font-size: 12px;
    font-weight: 600;
    color: rgb(255 255 255 / 0.85);
  }
  .chips button:hover {
    background: rgb(255 255 255 / 0.2);
  }

  .sys {
    display: flex;
    align-items: center;
    gap: 18px;
    flex: 1;
    padding-top: 10px;
  }
  .gauge {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .g-ring {
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 50%;
    background:
      radial-gradient(closest-side, #000 80%, transparent 82% 100%),
      conic-gradient(var(--c) calc(var(--p) * 1%), rgb(255 255 255 / 0.12) 0);
    font-weight: 650;
    font-size: 15px;
  }
  .net {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-left: auto;
    font-size: 12px;
  }
  .net span {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .batt {
    display: flex;
    align-items: center;
    gap: 20px;
    flex: 1;
  }
  .batt-big {
    position: relative;
    display: grid;
    place-items: center;
    width: 92px;
    height: 44px;
    border-radius: 12px;
    border: 2px solid rgb(255 255 255 / 0.35);
    overflow: hidden;
  }
  .batt-big div {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #30d158;
  }
  .batt-big.low div {
    background: #ff453a;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 30px;
  }
  .li {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 30px;
    padding: 0 10px;
    border-radius: 10px;
    background: rgb(255 255 255 / 0.06);
    font-size: 12.5px;
  }
  .glyph {
    width: 16px;
    text-align: center;
  }
  .dl-ring {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    color: #0a84ff;
    background: rgb(10 132 255 / 0.18);
    animation: pulse 1.6s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      box-shadow: 0 0 0 4px rgb(10 132 255 / 0.12);
    }
  }
</style>
