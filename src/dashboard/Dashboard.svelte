<script lang="ts">
  // The customization dashboard. Edits go into a draft that drives a live
  // preview (this window's theme and the preview scenes); nothing reaches
  // the real overlays or Windows until Apply.
  import { onMount, untrack } from "svelte";
  import { call, on, type Settings } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import Icon from "../lib/Icon.svelte";
  import Appearance from "./sections/Appearance.svelte";
  import Island from "./sections/Island.svelte";
  import Dock from "./sections/Dock.svelte";
  import Widgets from "./sections/Widgets.svelte";
  import Wallpapers from "./sections/Wallpapers.svelte";
  import ControlCenter from "./sections/ControlCenter.svelte";
  import Spotlight from "./sections/Spotlight.svelte";
  import Animations from "./sections/Animations.svelte";
  import Themes from "./sections/Themes.svelte";
  import Extensions from "./sections/Extensions.svelte";
  import Performance from "./sections/Performance.svelte";
  import Startup from "./sections/Startup.svelte";
  import About from "./sections/About.svelte";
  import MenuBarSection from "./sections/MenuBar.svelte";
  import LaunchpadSection from "./sections/Launchpad.svelte";
  import NotificationsSection from "./sections/Notifications.svelte";
  import StageSection from "./sections/Stage.svelte";
  import StudioSection from "./sections/Studio.svelte";
  import VisualizerSection from "./sections/Visualizer.svelte";
  import ProfilesSection from "./sections/Profiles.svelte";
  import EnvironmentsSection from "./sections/Environments.svelte";

  const SECTIONS = [
    { id: "environments", label: "Desktop Environments", icon: "monitor", color: "#30b0c7" },
    { id: "appearance", label: "Appearance", icon: "palette", color: "#0a84ff" },
    { id: "island", label: "Dynamic Island", icon: "island", color: "#1c1c1e" },
    { id: "dock", label: "Dock", icon: "dock", color: "#5e5ce6" },
    { id: "menubar", label: "Menu Bar", icon: "display", color: "#0071e3" },
    { id: "widgets", label: "Widgets", icon: "widgets", color: "#ff9f0a" },
    { id: "studio", label: "Widget Studio", icon: "puzzle", color: "#ff6b3d" },
    { id: "visualizer", label: "Visualizer", icon: "activity", color: "#bf5af2" },
    { id: "profiles", label: "Desktop Profiles", icon: "layers", color: "#5e5ce6" },
    { id: "launchpad", label: "Launchpad", icon: "launcher", color: "#ff6b3d" },
    { id: "notifications", label: "Notification Center", icon: "bell", color: "#ff3b30" },
    { id: "stage", label: "Stage Manager", icon: "window", color: "#32ade6" },
    { id: "wallpapers", label: "Wallpapers", icon: "image", color: "#30b0c7" },
    { id: "controlCenter", label: "Control Center", icon: "sliders", color: "#8e8e93" },
    { id: "spotlight", label: "Spotlight", icon: "search", color: "#636366" },
    { id: "animations", label: "Animations", icon: "sparkles", color: "#ff375f" },
    { id: "themes", label: "Themes & Presets", icon: "star", color: "#bf5af2" },
    { id: "extensions", label: "Extensions", icon: "puzzle", color: "#34c759" },
    { id: "performance", label: "Performance", icon: "gauge", color: "#ff453a" },
    { id: "startup", label: "Startup", icon: "rocket", color: "#ff9f0a" },
    { id: "about", label: "About", icon: "info", color: "#8e8e93" },
  ] as const;
  type SectionId = (typeof SECTIONS)[number]["id"];

  let section = $state<SectionId>("appearance");
  let draft = $state<Settings | null>(null);
  let base: Settings | null = null;
  let rt = $state<any>(null);
  let toast = $state<{ text: string; kind: "ok" | "error" | "info" } | null>(null);
  let applying = $state(false);
  let maximized = $state(false);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let contentEl: HTMLDivElement | undefined = $state();

  $effect(() => {
    void section;
    contentEl?.scrollTo(0, 0);
  });

  const json = (v: unknown) => JSON.stringify(v);
  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
  const dirty = $derived(!!draft && !!live.settings && json(draft) !== json(live.settings));

  function notify(text: string, kind: "ok" | "error" | "info" = "info", ms = 3200) {
    toast = { text, kind };
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), ms);
  }

  // When settings change underneath (dock edits, widget moves, presets),
  // take the new values for every section the user has not touched.
  function rebase(next: Settings) {
    if (!draft || !base) {
      draft = clone(next);
      base = clone(next);
      return;
    }
    const d = draft as any, b = base as any, n = next as any;
    for (const k of Object.keys(n)) {
      if (json(d[k]) === json(b[k])) d[k] = clone(n[k]);
    }
    base = clone(next);
  }

  $effect(() => {
    const next = live.settings;
    // Only incoming settings trigger this; the draft is read untracked.
    if (next) untrack(() => rebase(next));
  });

  // Live preview: this window renders the draft.
  $effect(() => {
    const next = dirty && draft ? ($state.snapshot(draft) as Settings) : null;
    untrack(() => {
      live.previewSettings = next;
      live.applyTheme();
    });
  });

  async function apply() {
    if (!draft || applying) return;
    applying = true;
    try {
      const saved = await call<Settings>("save_settings", { settings: $state.snapshot(draft) });
      draft = clone(saved);
      base = clone(saved);
      notify("Changes applied", "ok", 1800);
    } catch (e) {
      notify(String(e), "error", 6000);
    } finally {
      applying = false;
    }
  }

  function revert() {
    if (live.settings) {
      draft = clone(live.settings);
      base = clone(live.settings);
    }
  }

  /** Lets a section replace the whole draft (themes, presets, import). */
  function replaceDraft(s: Settings) {
    draft = clone(s);
  }

  onMount(() => {
    call<any>("get_runtime").then((r) => (rt = r));
    const subs = [
      on<string>("navigate", (s) => {
        if (SECTIONS.some((x) => x.id === s)) section = s as SectionId;
      }),
      on<string>("notice", (t) => notify(t, "info", 9000)),
      on<string>("apply-error", (t) => notify(t, "error", 9000)),
    ];
    const key = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "s") {
        e.preventDefault();
        apply();
      }
    };
    window.addEventListener("keydown", key);
    // Sections can send the user to another section.
    const go = (e: Event) => {
      const s = (e as CustomEvent<string>).detail;
      if (SECTIONS.some((x) => x.id === s)) section = s as SectionId;
    };
    window.addEventListener("gw-section", go);
    const params = new URLSearchParams(location.search);
    const s = params.get("section");
    if (s && SECTIONS.some((x) => x.id === s)) section = s as SectionId;
    return () => {
      window.removeEventListener("keydown", key);
      subs.forEach((p) => p.then((u) => u()));
    };
  });

  const current = $derived(SECTIONS.find((s) => s.id === section)!);
</script>

<div class="app">
  <aside class="side">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="drag" onmousedown={(e) => e.button === 0 && e.target === e.currentTarget && call("window_start_drag")}>
      <div class="lights">
        <button class="l close" aria-label="Close" onclick={() => call("window_close")}></button>
        <button class="l min" aria-label="Minimize" onclick={() => call("window_minimize")}></button>
        <button
          class="l max"
          aria-label="Zoom"
          onclick={() => {
            maximized = !maximized;
            call("window_toggle_maximize");
          }}
        ></button>
      </div>
    </div>
    <nav class="scroll">
      {#each SECTIONS as s}
        <button class:on={section === s.id} onclick={() => (section = s.id)}>
          <span class="si" style="background:{s.color}"><Icon name={s.icon} size={13} stroke={2.1} /></span>
          {s.label}
        </button>
      {/each}
    </nav>
    <div class="foot tertiary">Glasswork {rt?.version ?? ""}</div>
  </aside>

  <main>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header ondblclick={() => call("window_toggle_maximize")} onmousedown={(e) => e.button === 0 && !(e.target as HTMLElement).closest("button") && call("window_start_drag")}>
      <h1>{current.label}</h1>
    </header>
    <div class="content scroll" bind:this={contentEl}>
      {#if draft}
        <div class="inner">
          {#if section === "appearance"}<Appearance bind:d={draft} {rt} />
          {:else if section === "island"}<Island bind:d={draft} {rt} />
          {:else if section === "dock"}<Dock bind:d={draft} {rt} />
          {:else if section === "menubar"}<MenuBarSection bind:d={draft} {rt} />
          {:else if section === "launchpad"}<LaunchpadSection bind:d={draft} />
          {:else if section === "notifications"}<NotificationsSection bind:d={draft} />
          {:else if section === "stage"}<StageSection bind:d={draft} />
          {:else if section === "widgets"}<Widgets bind:d={draft} {rt} {notify} />
          {:else if section === "studio"}<StudioSection {notify} />
          {:else if section === "visualizer"}<VisualizerSection bind:d={draft} />
          {:else if section === "profiles"}<ProfilesSection {notify} />
          {:else if section === "environments"}<EnvironmentsSection bind:d={draft} {notify} {dirty} />
          {:else if section === "wallpapers"}<Wallpapers bind:d={draft} {rt} />
          {:else if section === "controlCenter"}<ControlCenter bind:d={draft} />
          {:else if section === "spotlight"}<Spotlight bind:d={draft} />
          {:else if section === "animations"}<Animations bind:d={draft} />
          {:else if section === "themes"}<Themes bind:d={draft} {replaceDraft} {notify} {dirty} />
          {:else if section === "extensions"}<Extensions bind:d={draft} {notify} />
          {:else if section === "performance"}<Performance bind:d={draft} {rt} />
          {:else if section === "startup"}<Startup bind:d={draft} {rt} {notify} />
          {:else}<About {rt} />{/if}
        </div>
      {/if}
    </div>

    {#if dirty}
      <div class="applybar glass">
        <span class="dot"></span>
        <span class="msg">Previewing changes. They are not applied yet.</span>
        <button class="btn ghost" onclick={revert}>Revert</button>
        <button class="btn primary" onclick={apply} disabled={applying}>{applying ? "Applying…" : "Apply"}</button>
      </div>
    {/if}

    {#if toast}
      <div class="toast {toast.kind}">
        <Icon name={toast.kind === "ok" ? "check" : toast.kind === "error" ? "info" : "bell"} size={14} stroke={2.2} />
        <span>{toast.text}</span>
      </div>
    {/if}
  </main>
</div>

<style>
  :global(body.dashboard) {
    --card: rgb(255 255 255 / 0.05);
  }
  :global(:root[data-theme="light"] body.dashboard) {
    --card: rgb(255 255 255 / 0.72);
  }
  .app {
    position: fixed;
    inset: 0;
    display: flex;
    /* Painted here, not by Windows: readable with blur on or off. */
    background: rgb(var(--glass-rgb) / var(--panel-a, 0.95));
  }
  :global(:root[data-preview]) .app {
    background: rgb(var(--glass-rgb) / 0.86);
    backdrop-filter: blur(40px);
  }
  .side {
    width: 228px;
    flex: none;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--sep);
    background: rgb(var(--glass-rgb) / 0.35);
  }
  .drag {
    height: 52px;
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 18px;
  }
  .lights {
    display: flex;
    gap: 8px;
  }
  .l {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 0;
    padding: 0;
    box-shadow: inset 0 0 0 0.5px rgb(0 0 0 / 0.2);
  }
  .close {
    background: #ff5f57;
  }
  .min {
    background: #febc2e;
  }
  .max {
    background: #28c840;
  }
  .lights:hover .l {
    filter: brightness(0.92);
  }
  nav {
    flex: 1;
    overflow-y: auto;
    padding: 4px 10px;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 30px;
    padding: 0 8px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text);
    text-align: left;
    font-size: 13px;
  }
  nav button:hover {
    background: var(--fill);
  }
  nav button.on {
    background: var(--accent);
    color: #fff;
  }
  .si {
    display: grid;
    place-items: center;
    width: 21px;
    height: 21px;
    border-radius: 6px;
    color: #fff;
    flex: none;
  }
  .foot {
    padding: 12px 20px;
    font-size: 11px;
  }
  main {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  header {
    height: 52px;
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 28px;
    border-bottom: 1px solid var(--sep);
  }
  h1 {
    margin: 0;
    font-size: 15px;
    font-weight: 700;
  }
  .content {
    flex: 1;
    overflow-y: auto;
  }
  .inner {
    max-width: 760px;
    margin: 0 auto;
    padding: 22px 28px 90px;
    animation: fade-up calc(0.3s * var(--speed)) var(--ease-out);
  }
  .applybar {
    position: absolute;
    left: 50%;
    bottom: 18px;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 8px 8px 16px;
    --radius: 14px;
    --glass-a: 0.9;
    animation: fade-up calc(0.25s * var(--speed)) var(--ease-out);
    z-index: 10;
    white-space: nowrap;
  }
  .applybar > * {
    position: relative;
    z-index: 3;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #ff9f0a;
  }
  .msg {
    font-size: 12.5px;
    margin-right: 8px;
  }
  .toast {
    position: absolute;
    top: 62px;
    right: 22px;
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 420px;
    padding: 9px 14px;
    border-radius: 10px;
    font-size: 12.5px;
    color: #fff;
    background: #3a3a3c;
    box-shadow: var(--shadow);
    animation: fade-up 0.25s var(--ease-out);
    z-index: 20;
    white-space: pre-line;
  }
  .toast.ok {
    background: #248a3d;
  }
  .toast.error {
    background: #c9342d;
  }
</style>
