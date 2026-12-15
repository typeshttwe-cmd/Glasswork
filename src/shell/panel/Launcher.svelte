<script lang="ts">
  // The environment launcher: apps, files and Spotlight results, plus
  // ">" actions (shell commands) and "@" wallpapers / settings search.
  import { onMount } from "svelte";
  import { call, iconUrl, type SpotlightItem } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";

  let { env, onclose, onswitch }: { env: string; onclose: () => void; onswitch: (d: string) => void } = $props();

  const ACTIONS = [
    { id: "overview", title: "Overview", sub: "All workspaces and windows", icon: "grid" },
    { id: "dashboard", title: "Dashboard", sub: "Media, performance, weather", icon: "gauge" },
    { id: "sidebar", title: "Notifications", sub: "Sidebar with quick toggles", icon: "bell" },
    { id: "clipboard", title: "Clipboard", sub: "Clipboard history", icon: "copy" },
    { id: "wallpapers", title: "Wallpapers", sub: "Pick a wallpaper", icon: "image" },
    { id: "layout", title: "Next layout", sub: "Dwindle → master → columns → grid → monocle", icon: "layers" },
    { id: "toggletiling", title: "Toggle tiling", sub: "Tile or float every window", icon: "window" },
    { id: "togglespecial", title: "Special workspace", sub: "Show or hide the scratchpad", icon: "star" },
    { id: "lock", title: "Lock", sub: "Lock the PC", icon: "lock" },
    { id: "settings", title: "Glasswork settings", sub: "Desktop Environments", icon: "gear" },
    { id: "windows", title: "Windows mode", sub: "The plain Windows desktop, until you switch back", icon: "window" },
    { id: "classic", title: "Switch to Glasswork Classic", sub: "Back to the Dock and menu bar", icon: "dock" },
  ];

  // With nothing typed: every app, the most used first (as in Caelestia).
  type App = { name: string; id: string; target: string };
  const NOT_APPS = /\b(uninstall|readme|read me|release notes|license|documentation|website|help|manual|faqs?)\b/i;
  const used: Record<string, number> = (() => {
    try {
      return JSON.parse(localStorage.getItem("launcher-used") ?? "{}");
    } catch {
      return {};
    }
  })();
  const count1 = (target: string) => {
    used[target] = (used[target] ?? 0) + 1;
    localStorage.setItem("launcher-used", JSON.stringify(used));
  };
  async function allApps(): Promise<SpotlightItem[]> {
    const apps = await call<App[]>("apps_list");
    return apps
      .filter((a) => !NOT_APPS.test(a.name))
      .sort((a, b) => (used[b.target] ?? 0) - (used[a.target] ?? 0) || a.name.localeCompare(b.name))
      .map((a) => ({ kind: "app", title: a.name, subtitle: "", icon: iconUrl(a.target, 64), confirm: false, reveal: null, action: { launch: a.target } }));
  }

  let q = $state("");
  let items = $state<SpotlightItem[]>([]);
  let sel = $state(0);
  let input = $state<HTMLInputElement>();
  let seq = 0;

  const mode = $derived(q.startsWith(">") ? "actions" : "search");
  const actions = $derived(
    ACTIONS.filter((a) => {
      const t = q.slice(1).trim().toLowerCase();
      return !t || a.title.toLowerCase().includes(t) || a.sub.toLowerCase().includes(t);
    }),
  );
  const count = $derived(mode === "actions" ? actions.length : items.length);

  $effect(() => {
    const text = q;
    if (text.startsWith(">")) return;
    const my = ++seq;
    const t = setTimeout(async () => {
      try {
        const r = text.trim() ? await call<SpotlightItem[]>("spotlight_search", { query: text }) : await allApps();
        if (my === seq) {
          items = text.trim() ? r.slice(0, 40) : r;
          sel = 0;
        }
      } catch {}
    }, text ? 60 : 0);
    return () => clearTimeout(t);
  });

  async function runAction(id: string) {
    if (["overview", "clipboard", "wallpapers"].includes(id)) return onswitch(id);
    onclose();
    if (id === "dashboard" || id === "sidebar") return void call("shell_open", { drawer: id });
    if (id === "settings") call("open_panel", { name: "dashboard", section: "environments" });
    else if (id === "classic") call("environment_set", { env: "" });
    else if (id === "windows") call("mode_set", { mode: "windows" });
    else if (id === "lock") call("shell_open", { drawer: "lock" });
    else call("shell_action", { action: id });
  }

  async function run(i: number, alt = false) {
    if (mode === "actions") {
      const a = actions[i];
      if (a) runAction(a.id);
      return;
    }
    const it = items[i];
    if (!it) return;
    try {
      if (it.action?.launch) {
        count1(it.action.launch);
        await call("launch_app", { target: it.action.launch });
      } else {
        await call<string>("spotlight_run", { index: i, alt });
      }
    } catch {}
    onclose();
  }

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      sel = (sel + 1) % Math.max(1, count);
      e.preventDefault();
    } else if (e.key === "ArrowUp") {
      sel = (sel - 1 + count) % Math.max(1, count);
      e.preventDefault();
    } else if (e.key === "Enter") {
      run(sel, e.altKey);
      e.preventDefault();
    } else if (e.key === "Tab" && !q.startsWith(">")) {
      q = ">" + q;
      e.preventDefault();
    }
  }

  // Typing starts right away: the first letters must not get lost.
  onMount(() => input?.focus());
  $effect(() => {
    // Keep the selection in view.
    document.querySelector(`.l-item[data-i="${sel}"]`)?.scrollIntoView({ block: "nearest" });
  });
</script>

<div class="launcher {env}">
  {#if env === "serpantinum"}
    <div class="lfield">
      <Icon name="search" size={16} />
      <input bind:this={input} bind:value={q} onkeydown={key} placeholder="Search apps, files or type > for actions" spellcheck="false" />
      <span class="hint">{mode === "actions" ? "actions" : "apps"}</span>
    </div>
  {/if}
  <div class="list">
    {#if mode === "actions"}
      {#each actions as a, i (a.id)}
        <button class="l-item" data-i={i} class:sel={sel === i} onmouseenter={() => (sel = i)} onclick={() => run(i)}>
          <span class="ic"><Icon name={a.icon} size={20} /></span>
          <span class="tx"><b>{a.title}</b><span>{a.sub}</span></span>
        </button>
      {/each}
    {:else}
      {#each items as it, i (i + it.title)}
        <button class="l-item" data-i={i} class:sel={sel === i} onmouseenter={() => (sel = i)} onclick={(e) => run(i, e.altKey)}>
          <span class="ic">
            {#if it.icon?.startsWith("data:") || it.icon?.startsWith("http")}<img src={it.icon} alt="" loading="lazy" />{:else}<Icon name={it.icon || "app"} size={20} />{/if}
          </span>
          <span class="tx"><b>{it.title}</b>{#if it.subtitle}<span>{it.subtitle}</span>{/if}</span>
          {#if it.kind !== "app"}<span class="kind">{it.kind}</span>{/if}
        </button>
      {:else}
        <div class="none">{q ? "No results" : "Type to search"}</div>
      {/each}
    {/if}
  </div>
  {#if env !== "serpantinum"}
    <div class="lfield">
      <Icon name="search" size={18} />
      <input bind:this={input} bind:value={q} onkeydown={key} placeholder={`Type ">" for commands`} spellcheck="false" />
    </div>
  {/if}
</div>

<style>
  .launcher {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .lfield {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 16px;
    height: 46px;
    color: var(--l-dim);
    background: var(--l-field);
    border-radius: var(--l-r-field);
  }
  input {
    flex: 1;
    background: none;
    border: 0;
    outline: 0;
    font: inherit;
    font-size: 14.5px;
    color: var(--l-fg);
  }
  input::placeholder {
    color: var(--l-dim);
  }
  .hint {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 6px;
    background: var(--l-sel);
    color: var(--l-accent);
  }
  .list {
    display: flex;
    flex-direction: column;
    max-height: calc(var(--l-item) * var(--l-shown));
    overflow-y: auto;
    scrollbar-width: none;
  }
  .l-item {
    flex: none;
    height: var(--l-item);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 12px;
    text-align: left;
    border-radius: var(--l-r-item);
    color: var(--l-fg);
    transition: background 0.15s;
  }
  .l-item.sel {
    background: var(--l-sel);
  }
  .ic {
    width: 34px;
    height: 34px;
    flex: none;
    display: grid;
    place-items: center;
    color: var(--l-accent);
  }
  .ic img {
    width: 32px;
    height: 32px;
    object-fit: contain;
  }
  .tx {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .tx b {
    font-weight: 550;
    font-size: 13.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tx span {
    font-size: 11.5px;
    color: var(--l-dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .kind {
    font-size: 10.5px;
    color: var(--l-dim);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .none {
    padding: 18px;
    text-align: center;
    color: var(--l-dim);
    font-size: 13px;
  }
  /* Caelestia: 57 px rows, 7 shown, pill selection. */
  .launcher {
    --l-item: 57px;
    --l-shown: 7;
    --l-r-item: 999px;
    --l-r-field: 999px;
    --l-fg: rgb(var(--p-on-surface));
    --l-dim: rgb(var(--p-on-surface-variant));
    --l-accent: rgb(var(--p-primary));
    --l-sel: rgb(var(--p-on-surface) / 0.08);
    --l-field: rgb(var(--p-surface-container));
  }
  /* Serpantinum: 6 rows, square-ish corners, mono labels. */
  .launcher.serpantinum {
    --l-item: 52px;
    --l-shown: 6;
    --l-r-item: 8px;
    --l-r-field: 10px;
    --l-fg: rgb(var(--p-text));
    --l-dim: rgb(var(--p-subtext0));
    --l-accent: rgb(var(--p-mauve));
    --l-sel: rgb(var(--p-surface0));
    --l-field: rgb(var(--p-mantle));
  }
</style>
