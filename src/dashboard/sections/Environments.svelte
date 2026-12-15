<script lang="ts">
  // Desktop modes: Windows, Glasswork Classic, Caelestia and Serpantinum.
  // Each keeps its own settings, Dock and panels, widgets, wallpaper,
  // workspaces, window manager and shortcuts; switching saves the one you
  // leave and never closes apps.
  import { call, type Bind, type DesktopMode, type Diagnostics, type Environment, type Settings, type WindowRule } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { SCHEMES, palette } from "../../lib/scheme";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Seg from "../ui/Seg.svelte";
  import Slider from "../ui/Slider.svelte";
  import Toggle from "../ui/Toggle.svelte";

  let { d = $bindable(), notify, dirty }: { d: Settings; notify: (t: string, k?: "ok" | "error" | "info") => void; dirty: boolean } = $props();

  const ENVS: { id: DesktopMode; name: string; tag: string; desc: string }[] = [
    { id: "windows", name: "Windows", tag: "Plain desktop", desc: "The normal Windows desktop: taskbar, Start and every Windows shortcut. Glasswork waits in the tray." },
    { id: "classic", name: "Glasswork Classic", tag: "macOS-style", desc: "Dock, menu bar, Dynamic Island, widgets and Spotlight over the Windows desktop." },
    { id: "caelestia", name: "Caelestia", tag: "Material You · tiling", desc: "Vertical side bar in a rounded screen frame, dwindle tiling, dashboard, sidebar, launcher and overview, colours from your wallpaper." },
    { id: "serpantinum", name: "Serpantinum", tag: "Modular · Catppuccin", desc: "Top bar of floating modules with media visualizer, master-stack tiling, system and info panels, Dock and a mono type style." },
  ];
  const active = $derived((live.settings?.shell.environment ?? "") as Environment);
  const windowsMode = $derived(live.settings?.shell.windowsMode ?? false);
  const mode = $derived<DesktopMode>(windowsMode ? "windows" : active || "classic");
  const nameOf = (m: DesktopMode) => ENVS.find((e) => e.id === m)?.name;
  let switching = $state<DesktopMode | null>(null);
  let query = $state("");

  async function switchTo(to: DesktopMode) {
    if (to === mode || switching !== null) return;
    if (dirty) {
      notify("Apply or revert your changes first: switching saves the environment you leave.", "info");
      return;
    }
    switching = to;
    try {
      await call("mode_set", { mode: to });
      notify(`Switched to ${nameOf(to)}`, "ok");
    } catch (e) {
      notify(String(e), "error");
    } finally {
      switching = null;
    }
  }

  async function reset() {
    if (!confirm(`Reset ${nameOf(active || "classic")} to its defaults? Its saved widgets, shortcuts and window rules are replaced.`)) return;
    try {
      await call("environment_reset", { env: active });
      notify("Environment reset", "ok");
    } catch (e) {
      notify(String(e), "error");
    }
  }

  // ------------------------------------------------------------ shortcuts
  let actions = $state<[string, string][]>([]);
  call<[string, string][]>("shortcut_actions").then((a) => (actions = a)).catch(() => {});
  const binds = $derived(
    (d.mode?.binds ?? []).map((b, i) => ({ b, i })).filter(({ b }) => !query || (b.keys + " " + b.action).toLowerCase().includes(query.toLowerCase())),
  );
  const describe = (a: string) => {
    const [verb, arg] = a.split(" ");
    const hit = actions.find(([k]) => k === a) ?? actions.find(([k]) => k.split(" ")[0] === verb && /[A-Z]/.test(k.split(" ")[1] ?? ""));
    return hit ? hit[1].replace(/\bN\b/, arg ?? "N").replace(/left\/right\/up\/down/, arg ?? "") : "Unknown action";
  };
  // "Win" alone is the Super key pressed and released by itself.
  const validKeys = (k: string) => /^(win|super|meta)$/i.test(k.trim()) || /^((win|super|meta|ctrl|control|alt|shift)\s*\+\s*)+\S+$/i.test(k.trim());
  async function resetBinds() {
    d.mode.binds = await call<Bind[]>("shortcut_defaults", { env: active });
  }
  // ------------------------------------------------------------- Super key
  const isSuper = (b: Bind) => /^(win|super|meta)$/i.test(b.keys.trim());
  const superAction = $derived((d.mode?.binds ?? []).find(isSuper)?.action ?? "");
  function setSuper(a: string) {
    const rest = d.mode.binds.filter((b) => !isSuper(b));
    d.mode.binds = a ? [{ keys: "Win", action: a }, ...rest] : rest;
  }

  // ----------------------------------------------------------- diagnostics
  let diag = $state<Diagnostics | null>(null);
  let diagOpen = $state(false);
  $effect(() => {
    if (!diagOpen) return;
    const read = () => call<Diagnostics>("desktop_diagnostics").then((v) => (diag = v)).catch(() => {});
    read();
    const t = setInterval(read, 1000);
    return () => clearInterval(t);
  });
  const checks = $derived.by(() => {
    if (!diag) return [];
    const { hook: h, taskbar: t } = diag;
    const off = diag.mode === "windows" || !d.shell.shortcuts;
    return [
      { ok: h.installed !== off, name: "Keyboard hook", value: h.installed ? (h.paused ? "Paused (fullscreen app)" : "Running") : off ? "Off" : "Not installed" },
      { ok: true, name: "Super key", value: h.ownsSuper && h.enabled ? `Glasswork (${h.superTaps} taps)` : "Windows (Start)" },
      { ok: h.slowestUs < 50_000, name: "Time added per key", value: h.events ? `${h.averageUs.toFixed(0)} µs average, ${(h.slowestUs / 1000).toFixed(1)} ms slowest` : "No keys yet" },
      { ok: h.installFailures === 0, name: "Hook restarts", value: `${h.reinstalls}${h.installFailures ? `, ${h.installFailures} failed` : ""}` },
      { ok: t.shown !== t.wantHidden || t.startOpen, name: "Windows taskbar", value: t.shown ? "Visible" : "Hidden" },
      { ok: true, name: "Glasswork windows", value: diag.overlays.join(", ") || "None" },
      { ok: true, name: "Reserved edges", value: diag.reserved ? diag.reserved.map((v) => `${v}`).join(" / ") + " px" : "None" },
      { ok: true, name: "Tiling", value: diag.tiling ? "On" : "Off" },
    ];
  });

  const addBind = () => (d.mode.binds = [...d.mode.binds, { keys: "Win+Alt+", action: "launcher" }]);
  const delBind = (i: number) => (d.mode.binds = d.mode.binds.filter((_, k) => k !== i));

  // ----------------------------------------------------------------- rules
  const addRule = () => (d.mode.wm.rules = [...d.mode.wm.rules, { field: "exe", pattern: "", action: "float" } as WindowRule]);
  const delRule = (i: number) => (d.mode.wm.rules = d.mode.wm.rules.filter((_, k) => k !== i));

  // ------------------------------------------------------------ workspaces
  const wsCount = $derived(Math.max(d.mode?.workspaces.shown ?? 5, d.mode?.workspaces.names.length ?? 0));
  function setName(i: number, v: string) {
    const n = [...d.mode.workspaces.names];
    while (n.length <= i) n.push("");
    n[i] = v;
    d.mode.workspaces.names = n;
  }
  const swatch = (id: string) => {
    const p = palette(id, d.appearance.accent);
    return [p.surface, p.primary, p.tertiary, p.secondary];
  };
</script>

<Group title="Desktop mode" note="Each mode is a complete desktop with its own settings. Switching keeps every app running; the one you leave is saved and comes back exactly as it was.">
  <div class="envs">
    {#each ENVS as e (e.id)}
      <button class="env" class:on={mode === e.id} disabled={switching !== null} onclick={() => switchTo(e.id)}>
        <div class="pv pv-{e.id}">
          {#if e.id === "caelestia"}
            <i class="c-bar"><b></b><b class="a"></b><b></b><b></b></i><i class="c-hole"><i class="t1"></i><i class="t2"></i><i class="t3"></i></i>
          {:else if e.id === "serpantinum"}
            <i class="s-top"><b></b><b class="w"></b><b class="m"></b><b class="c"></b><b class="r"></b></i><i class="s-t1"></i><i class="s-t2"></i><i class="s-t3"></i><i class="s-dock"></i>
          {:else if e.id === "windows"}
            <i class="w-win"></i><i class="w-bar"><b></b><b></b><b></b><b></b></i>
          {:else}
            <i class="k-menu"></i><i class="k-win"></i><i class="k-island"></i><i class="k-dock"></i>
          {/if}
        </div>
        <div class="et">
          <b>{e.name}</b>
          <span class="tag">{switching === e.id ? "Switching…" : mode === e.id ? "Active" : e.tag}</span>
        </div>
        <small>{e.desc}</small>
      </button>
    {/each}
  </div>
  <Row label="Windows mode shortcut" desc="Switches to the plain Windows desktop and back, from anywhere.">
    <input class="field small wide" bind:value={d.shell.modeHotkey} />
  </Row>
  <Row label="Global workspace shortcuts" desc="Win+1…0, Win+Shift+1…0 and the rest of the key table. Off leaves every Win shortcut to Windows.">
    <Toggle bind:value={d.shell.shortcuts} />
  </Row>
  <Row label="Pause shortcuts in fullscreen apps" desc="Games and fullscreen video keep their keys. Changing workspace with Win (Win+1…0, Win+wheel) still works.">
    <Toggle bind:value={d.shell.pauseInFullscreen} />
  </Row>
</Group>

{#if windowsMode}
  <Group title="Windows mode" note="Glasswork shows nothing, takes no keys and moves no windows. Pick another mode above to change its settings.">
    <Row label="Desktop to return to"><span class="what">{nameOf(active || "classic")}</span></Row>
  </Group>
{:else if active && d.mode}
  <Group title="Appearance" note={active === "caelestia" ? "Caelestia draws a vertical bar on the left and a rounded frame around the screen; apps are kept inside it." : "Serpantinum draws a bar of modules at the top; the Dock stays at the bottom."}>
    <Row label="Colour scheme" stack>
      <div class="schemes">
        {#each SCHEMES as s (s.id)}
          <button class="scheme" class:on={d.mode.scheme === s.id} onclick={() => (d.mode.scheme = s.id)}>
            <span class="sw">{#each (s.swatch.length ? s.swatch : swatch(s.id)) as c, i (i)}<i style="background:{c}"></i>{/each}</span>
            {s.name}
          </button>
        {/each}
      </div>
    </Row>
    <Row label="Light scheme"><Toggle bind:value={d.mode.schemeLight} /></Row>
    <Row label="Bar size"><Slider bind:value={d.mode.barSize} min={32} max={72} step={1} format={(v) => `${v} px`} /></Row>
    {#if active === "serpantinum"}
      <Row label="Bar style">
        <Seg bind:value={d.mode.barStyle} options={[{ value: "modular", label: "Modules" }, { value: "fill", label: "Fill" }, { value: "solid", label: "Solid" }]} />
      </Row>
    {:else}
      <Row label="Screen frame" desc="The rounded border around the screen that panels grow out of."><Toggle bind:value={d.mode.frame} /></Row>
      <Row label="Frame thickness" disabled={!d.mode.frame}><Slider bind:value={d.mode.frameThickness} min={2} max={24} step={1} format={(v) => `${v} px`} /></Row>
    {/if}
    <Row label="Workspace indicator">
      <Seg bind:value={d.mode.workspaceStyle} options={[{ value: "pills", label: "Pills" }, { value: "numbers", label: "Numbers" }, { value: "dots", label: "Dots" }]} />
    </Row>
    <Row label="Corner radius"><Slider bind:value={d.mode.radius} min={0} max={32} step={1} format={(v) => `${v} px`} /></Row>
    <Row label="Panel opacity"><Slider bind:value={d.mode.opacity} min={0.5} max={1} /></Row>
    <Row label="Hide the Windows taskbar" desc="Restored when Glasswork closes, crashes or you switch back to Classic.">
      <Toggle bind:value={d.mode.hideTaskbar} />
    </Row>
  </Group>

  <Group title="Window manager" note="Tiles the normal windows of each monitor. Dialogs, tool windows, fullscreen games and anything matching a float rule stay where they are. Drag a window onto another to swap them.">
    <Row label="Tiling"><Toggle bind:value={d.mode.wm.tiling} /></Row>
    <Row label="Layout" disabled={!d.mode.wm.tiling}>
      <Seg bind:value={d.mode.wm.layout} options={[{ value: "dwindle", label: "Dwindle" }, { value: "master", label: "Master" }, { value: "columns", label: "Columns" }, { value: "grid", label: "Grid" }, { value: "monocle", label: "Monocle" }]} />
    </Row>
    <Row label="Inner gaps" disabled={!d.mode.wm.tiling}><Slider bind:value={d.mode.wm.gapsIn} min={0} max={40} step={1} format={(v) => `${v} px`} /></Row>
    <Row label="Outer gaps" disabled={!d.mode.wm.tiling}><Slider bind:value={d.mode.wm.gapsOut} min={0} max={60} step={1} format={(v) => `${v} px`} /></Row>
    <Row label="Master / split ratio" disabled={!d.mode.wm.tiling}><Slider bind:value={d.mode.wm.ratio} min={0.15} max={0.85} /></Row>
    <Row label="Animate window moves"><Toggle bind:value={d.mode.wm.animate} /></Row>
    <Row label="Coloured border on the focused window"><Toggle bind:value={d.mode.wm.borders} /></Row>
    <Row label="Border colour" desc="Empty uses the scheme's accent." disabled={!d.mode.wm.borders}>
      <input class="field small" placeholder="#9bd0cc" bind:value={d.mode.wm.borderColor} />
    </Row>
    <Row label="Window corners">
      <Seg bind:value={d.mode.wm.corners} options={[{ value: "default", label: "Windows" }, { value: "round", label: "Round" }, { value: "small", label: "Small" }, { value: "square", label: "Square" }]} />
    </Row>
  </Group>

  <Group title="Window rules" note="Match a window by program (exe), class or title. * and ? are wildcards. The first matching rule wins.">
    {#each d.mode.wm.rules as r, i (i)}
      <div class="rule">
        <select class="field" bind:value={r.field}>
          <option value="exe">Program</option><option value="class">Class</option><option value="title">Title</option>
        </select>
        <input class="field" placeholder="steam*.exe" bind:value={r.pattern} />
        <select class="field" bind:value={r.action}>
          <option value="float">Float</option><option value="tile">Tile</option><option value="ignore">Ignore</option><option value="pin">All workspaces</option>
          {#each Array.from({ length: 10 }, (_, k) => k + 1) as n (n)}<option value="workspace {n}">Open on workspace {n}</option>{/each}
        </select>
        <button class="icon-btn" title="Remove rule" onclick={() => delRule(i)}><Icon name="trash" size={14} /></button>
      </div>
    {/each}
    <div class="pad"><button class="btn" onclick={addRule}><Icon name="plus" size={13} /> Add rule</button></div>
  </Group>

  <Group title="Workspaces" note="Workspaces are real Windows virtual desktops: Task View, Alt+Tab and Windows' own shortcuts see the same ones. A desktop spans every monitor.">
    <Row label="Indicators shown"><Slider bind:value={d.mode.workspaces.shown} min={1} max={10} step={1} format={(v) => `${v}`} /></Row>
    <Row label="Create missing workspaces" desc="Win+7 with five desktops creates up to the seventh."><Toggle bind:value={d.mode.workspaces.autoCreate} /></Row>
    <Row label="Follow a window you move"><Toggle bind:value={d.mode.workspaces.follow} /></Row>
    <Row label="Slide animation when switching"><Toggle bind:value={d.mode.workspaces.animate} /></Row>
    <Row label="Return to the last workspace on start"><Toggle bind:value={d.mode.workspaces.restoreLast} /></Row>
    <Row label="Names" stack>
      <div class="names">
        {#each Array.from({ length: wsCount }, (_, i) => i) as i (i)}
          <label><span>{i + 1}</span><input class="field" placeholder="Workspace {i + 1}" value={d.mode.workspaces.names[i] ?? ""} oninput={(e) => setName(i, (e.currentTarget as HTMLInputElement).value)} /></label>
        {/each}
      </div>
    </Row>
  </Group>

  <Group title="Shortcuts" note="Combinations need at least one modifier (Win, Ctrl, Alt, Shift); LMB, RMB, MMB, WheelUp and WheelDown are the mouse. The action none blocks one of Windows' own shortcuts. Glasswork's shortcuts win over Windows' while this environment runs; Ctrl+Alt+Del and Win+L always stay with Windows.">
    <Row label="Super key" desc="What pressing and releasing the Windows key on its own does.">
      <select class="field" value={superAction} onchange={(e) => setSuper((e.currentTarget as HTMLSelectElement).value)}>
        <option value="launcher">Launcher</option>
        <option value="overview">Overview</option>
        <option value="dashboard">Dashboard</option>
        <option value="none">Nothing</option>
        <option value="">Windows Start menu</option>
        {#if superAction && !["launcher", "overview", "dashboard", "none"].includes(superAction)}<option value={superAction}>{describe(superAction)}</option>{/if}
      </select>
    </Row>
    <div class="sc-head">
      <input class="field" placeholder="Filter shortcuts" bind:value={query} />
      <button class="btn" onclick={addBind}><Icon name="plus" size={13} /> Add</button>
      <button class="btn" onclick={resetBinds}>Defaults</button>
    </div>
    <datalist id="gw-actions">
      {#each actions as [a] (a)}<option value={a}></option>{/each}
    </datalist>
    <div class="binds">
      {#each binds as { b, i } (i)}
        <div class="bind">
          <input class="field keys" class:bad={!validKeys(b.keys)} bind:value={d.mode.binds[i].keys} />
          <input class="field act" list="gw-actions" bind:value={d.mode.binds[i].action} />
          <span class="what">{describe(b.action)}</span>
          <button class="icon-btn" title="Remove" onclick={() => delBind(i)}><Icon name="trash" size={13} /></button>
        </div>
      {/each}
    </div>
  </Group>

  <Group title="Reset">
    <Row label="Reset this environment" desc="Back to its built-in look, layout, rules and shortcuts.">
      <button class="btn" onclick={reset}>Reset…</button>
    </Row>
  </Group>
{:else}
  <Group title="Workspaces in Classic" note="Classic keeps Windows' own Win+Tab and Win+arrows. Win+1…0 still switch virtual desktops when global workspace shortcuts are on.">
    <Row label="Workspace shortcuts" desc="Win+1…0 go to a desktop, Win+Shift+1…0 move the window there, Win+Alt+1…0 move it without following.">
      <Toggle bind:value={d.shell.shortcuts} />
    </Row>
  </Group>
{/if}

<Group title="Diagnostics" note="Live state of the desktop integration. No keys are ever recorded, only which shortcuts ran.">
  <Row label="Show diagnostics"><Toggle bind:value={diagOpen} /></Row>
  {#if diagOpen && diag}
    <div class="diag">
      {#each checks as c (c.name)}
        <span class="dot" class:bad={!c.ok}></span><span>{c.name}</span><span class="what">{c.value}</span>
      {/each}
    </div>
    <div class="recent">
      {#each diag.hook.recent.slice(0, 8) as r (r.at + r.action)}
        <span>{new Date(r.at).toLocaleTimeString()} <b>{r.action}</b></span>
      {:else}
        <span>No shortcut has run yet.</span>
      {/each}
    </div>
    <Row label="Log file" desc={diag.log}>
      <button class="btn" onclick={() => call("reveal_path", { path: diag?.log })}>Show</button>
    </Row>
  {/if}
</Group>

<style>
  .diag {
    display: grid;
    grid-template-columns: 10px 190px 1fr;
    gap: 7px 10px;
    align-items: center;
    padding: 10px 14px;
    font-size: 12.5px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 99px;
    background: #30d158;
  }
  .dot.bad {
    background: #ff453a;
  }
  .recent {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    padding: 4px 14px 12px;
    font-size: 11.5px;
    color: var(--text-2, rgb(128 128 128));
  }
  .pv-windows {
    background: linear-gradient(150deg, #0a4fa8, #4cb4ff);
  }
  .w-win {
    left: 22%;
    top: 16px;
    width: 56%;
    height: 62px;
    border-radius: 5px;
    background: rgb(255 255 255 / 0.88);
  }
  .w-bar {
    left: 0;
    right: 0;
    bottom: 0;
    height: 13px;
    background: rgb(240 244 250 / 0.92);
  }
  .w-bar b {
    top: 3px;
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: #2f6fd0;
  }
  .w-bar b:nth-child(1) {
    left: calc(50% - 19px);
  }
  .w-bar b:nth-child(2) {
    left: calc(50% - 8px);
  }
  .w-bar b:nth-child(3) {
    left: calc(50% + 3px);
  }
  .w-bar b:nth-child(4) {
    left: calc(50% + 14px);
  }
  .field.small.wide {
    width: 170px;
  }
  .envs {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
    padding: 14px;
  }
  .env {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 14px;
    background: var(--fill-2);
    text-align: left;
    outline: 2px solid transparent;
    transition: outline-color 0.2s, transform 0.2s;
  }
  .env:hover:not(:disabled) {
    transform: translateY(-2px);
  }
  .env.on {
    outline-color: var(--accent);
  }
  .env small {
    font-size: 11.5px;
    color: var(--text-2, rgb(128 128 128));
    line-height: 1.35;
  }
  .et {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 6px;
  }
  .tag {
    white-space: nowrap;
    flex: none;
    font-size: 10.5px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--fill-1, rgb(128 128 128 / 0.15));
  }
  .env.on .tag {
    background: var(--accent);
    color: #fff;
  }
  /* Miniature previews */
  .pv {
    position: relative;
    height: 110px;
    border-radius: 10px;
    overflow: hidden;
  }
  .pv i,
  .pv b {
    position: absolute;
    display: block;
  }
  .pv-classic {
    background: linear-gradient(135deg, #ff9a6b, #7a5cff 60%, #1fb6ff);
  }
  .k-menu {
    left: 0;
    right: 0;
    top: 0;
    height: 7px;
    background: rgb(255 255 255 / 0.55);
  }
  .k-island {
    left: 50%;
    top: 10px;
    width: 40px;
    height: 9px;
    margin-left: -20px;
    border-radius: 9px;
    background: #000;
  }
  .k-win {
    left: 18%;
    top: 26px;
    width: 64%;
    height: 54px;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.85);
  }
  .k-dock {
    left: 25%;
    right: 25%;
    bottom: 5px;
    height: 14px;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.5);
  }
  .pv-caelestia {
    background: #0a0f0f;
  }
  .c-bar {
    left: 0;
    top: 0;
    bottom: 0;
    width: 16px;
  }
  .c-bar b {
    left: 5px;
    width: 6px;
    height: 6px;
    border-radius: 99px;
    background: #3f4a49;
  }
  .c-bar b:nth-child(1) {
    top: 30px;
  }
  .c-bar b:nth-child(2) {
    top: 39px;
    height: 12px;
    background: #9bd0cc;
  }
  .c-bar b:nth-child(3) {
    top: 54px;
  }
  .c-bar b:nth-child(4) {
    top: 63px;
  }
  .c-hole {
    left: 16px;
    top: 4px;
    right: 4px;
    bottom: 4px;
    border-radius: 10px;
    background: linear-gradient(135deg, #2b5876, #4e4376);
  }
  .c-hole i {
    background: rgb(220 232 230 / 0.88);
    border-radius: 4px;
    outline: 1.5px solid #9bd0cc;
  }
  .t1 {
    left: 4px;
    top: 4px;
    width: calc(50% - 6px);
    bottom: 4px;
  }
  .t2 {
    right: 4px;
    top: 4px;
    width: calc(50% - 6px);
    height: calc(50% - 6px);
    outline-color: transparent !important;
  }
  .t3 {
    right: 4px;
    bottom: 4px;
    width: calc(50% - 6px);
    height: calc(50% - 6px);
    outline-color: transparent !important;
  }
  .pv-serpantinum {
    background: linear-gradient(160deg, #1e1e2e, #3b2652);
  }
  .s-top b {
    top: 4px;
    height: 9px;
    border-radius: 3px;
    background: #313244;
  }
  .s-top b:nth-child(1) {
    left: 4px;
    width: 10px;
    background: #cba6f7;
  }
  .s-top .w {
    left: 17px;
    width: 26px;
  }
  .s-top .m {
    left: 46px;
    width: 30px;
  }
  .s-top .c {
    left: calc(50% - 14px);
    width: 28px;
  }
  .s-top .r {
    right: 4px;
    width: 34px;
  }
  .s-t1,
  .s-t2,
  .s-t3 {
    background: #cdd6f4;
    border-radius: 3px;
    opacity: 0.85;
  }
  .s-t1 {
    left: 5px;
    top: 18px;
    width: 54%;
    bottom: 24px;
    outline: 1.5px solid #cba6f7;
  }
  .s-t2 {
    right: 5px;
    top: 18px;
    width: calc(46% - 14px);
    height: 30px;
  }
  .s-t3 {
    right: 5px;
    bottom: 24px;
    width: calc(46% - 14px);
    height: 28px;
  }
  .s-dock {
    left: 32%;
    right: 32%;
    bottom: 5px;
    height: 12px;
    border-radius: 4px;
    background: #313244;
  }
  .schemes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .scheme {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 6px 10px 6px 6px;
    border-radius: 10px;
    background: var(--fill-2);
    font-size: 12px;
    outline: 2px solid transparent;
  }
  .scheme.on {
    outline-color: var(--accent);
  }
  .sw {
    display: flex;
    border-radius: 6px;
    overflow: hidden;
  }
  .sw i {
    width: 10px;
    height: 22px;
  }
  .field.small {
    width: 120px;
  }
  .rule,
  .bind {
    display: grid;
    gap: 8px;
    align-items: center;
    padding: 6px 14px;
  }
  .rule {
    grid-template-columns: 110px 1fr 190px 30px;
  }
  .bind {
    grid-template-columns: 170px 210px 1fr 30px;
    padding: 4px 14px;
  }
  .what {
    font-size: 11.5px;
    color: var(--text-2, rgb(128 128 128));
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .keys.bad {
    outline: 1.5px solid #ff453a;
  }
  .pad {
    padding: 10px 14px;
  }
  .sc-head {
    display: flex;
    gap: 8px;
    padding: 10px 14px;
  }
  .sc-head .field {
    flex: 1;
  }
  .binds {
    max-height: 420px;
    overflow-y: auto;
    padding-bottom: 8px;
  }
  .names {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px 12px;
  }
  .names label {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .names span {
    width: 18px;
    text-align: right;
    font-weight: 600;
    color: var(--accent);
  }
  .names .field {
    flex: 1;
  }
</style>
