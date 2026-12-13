<script lang="ts">
  import { onMount, tick } from "svelte";
  import { call, on, iconUrl, type SpotlightItem } from "../lib/api";
  import Icon from "../lib/Icon.svelte";

  let query = $state("");
  let items = $state<SpotlightItem[]>([]);
  let sel = $state(0);
  let armed = $state<number | null>(null);
  let flash = $state("");
  let error = $state("");
  let input: HTMLInputElement | undefined = $state();
  let content: HTMLDivElement | undefined = $state();
  let list: HTMLDivElement | undefined = $state();
  let seq = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const GROUP: Record<string, string> = {
    command: "Commands",
    calc: "Calculator",
    timer: "Timer",
    app: "Applications",
    action: "Actions",
    setting: "Settings",
    file: "Files",
    folder: "Folders",
    web: "Web",
    recent: "Recent Files",
    clipboard: "Clipboard",
  };

  function search() {
    clearTimeout(timer);
    armed = null;
    error = "";
    const q = query;
    if (!q.trim()) {
      // Nothing typed: Rust answers with recent files (if turned on).
      const my = ++seq;
      call<SpotlightItem[]>("spotlight_search", { query: "" }).then((res) => {
        if (my === seq) {
          items = res;
          sel = 0;
        }
      });
      return;
    }
    timer = setTimeout(async () => {
      const my = ++seq;
      const res = await call<SpotlightItem[]>("spotlight_search", { query: q });
      if (my !== seq) return;
      items = res;
      sel = 0;
    }, 40);
  }

  async function run(i: number, alt = false) {
    const it = items[i];
    if (!it) return;
    if (it.confirm && armed !== i && !alt) {
      armed = i;
      return;
    }
    try {
      const r = await call<string>("spotlight_run", { index: i, alt });
      if (r === "copied") {
        flash = "Copied to clipboard";
        setTimeout(hide, 650);
      } else {
        hide();
      }
    } catch (e) {
      error = String(e);
    }
  }

  const hide = () => call("hide_panel");

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || (e.key === "Tab" && !e.shiftKey)) {
      e.preventDefault();
      if (items.length) sel = (sel + 1) % items.length;
      armed = null;
    } else if (e.key === "ArrowUp" || (e.key === "Tab" && e.shiftKey)) {
      e.preventDefault();
      if (items.length) sel = (sel - 1 + items.length) % items.length;
      armed = null;
    } else if (e.key === "Enter") {
      e.preventDefault();
      run(sel, e.ctrlKey);
    } else if (e.key === "Escape") {
      e.preventDefault();
      if (armed !== null) armed = null;
      else if (query) {
        query = "";
        search();
      } else hide();
    }
  }

  // Keep the selection visible.
  $effect(() => {
    void sel;
    tick().then(() => list?.querySelector(".row.sel")?.scrollIntoView({ block: "nearest" }));
  });

  // The window's height follows the content.
  $effect(() => {
    void items.length;
    void error;
    void flash;
    tick().then(() => {
      if (content) call("resize_panel", { height: Math.ceil(content.getBoundingClientRect().height) });
    });
  });

  function reset() {
    query = "";
    items = [];
    flash = "";
    error = "";
    armed = null;
    search();
    tick().then(() => {
      input?.focus();
      input?.select();
    });
  }

  onMount(() => {
    const u = on("spotlight-open", reset);
    window.addEventListener("focus", () => input?.focus());
    input?.focus();
    return () => {
      u.then((f) => f());
    };
  });

  function iconFor(it: SpotlightItem): { glyph?: string; src?: string } {
    if (!it.icon) return { glyph: "search" };
    if (it.icon.startsWith("glyph:")) return { glyph: it.icon.slice(6) };
    return { src: iconUrl(it.icon, 64) };
  }

  const GLYPH_BG: Record<string, string> = {
    calc: "#ff9f0a",
    timer: "#ff9f0a",
    globe: "#0a84ff",
    gear: "#8e8e93",
    command: "#5e5ce6",
    lock: "#30b0c7",
    power: "#ff453a",
    restart: "#ff9f0a",
    logout: "#ff9f0a",
    moon: "#5e5ce6",
    contrast: "#3a3a3c",
    trash: "#8e8e93",
    camera: "#34c759",
    sliders: "#0a84ff",
    widgets: "#0a84ff",
    dock: "#0a84ff",
    island: "#3a3a3c",
    refresh: "#34c759",
    close: "#ff453a",
  };
  const current = $derived(items[sel]);
</script>

<div class="panel" style="--panel-w:720px">
  <div class="content" bind:this={content}>
    <div class="bar">
      <Icon name="search" size={22} stroke={2} class="lens" />
      <input
        bind:this={input}
        bind:value={query}
        oninput={search}
        onkeydown={key}
        placeholder="Spotlight Search"
        spellcheck="false"
        autocomplete="off"
      />
      {#if current?.kind === "calc"}<span class="hint tertiary">= {current.title}</span>{/if}
    </div>

    {#if flash}
      <div class="flash"><Icon name="check" size={16} stroke={2.4} /> {flash}</div>
    {:else if items.length}
      <div class="results scroll" bind:this={list}>
        {#each items as it, i}
          {#if i === 0 && (it.kind === "recent" || it.kind === "clipboard")}
            <div class="group">{GROUP[it.kind]}</div>
          {:else if i === 0}
            <div class="group">Top Hit</div>
          {:else if (i === 1 && items[0].kind !== "recent" && items[0].kind !== "clipboard") || it.kind !== items[i - 1].kind}
            <div class="group">{GROUP[it.kind] ?? "Results"}</div>
          {/if}
          {@const ic = iconFor(it)}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            class="row"
            class:sel={i === sel}
            class:top={i === 0}
            class:armed={armed === i}
            onmousemove={() => {
              if (sel !== i) {
                sel = i;
                armed = null;
              }
            }}
            onclick={(e) => run(i, e.ctrlKey)}
          >
            {#if ic.glyph}
              <span class="glyph" style="background:{GLYPH_BG[ic.glyph] ?? 'var(--accent)'}"><Icon name={ic.glyph} size={i === 0 ? 20 : 15} stroke={2} /></span>
            {:else}
              <img src={ic.src} alt="" draggable="false" />
            {/if}
            <span class="text">
              <span class="title" class:calc={it.kind === "calc"}>{it.title}</span>
              {#if armed === i}
                <span class="sub warn">Press Enter again to confirm</span>
              {:else if it.subtitle}
                <span class="sub">{it.subtitle}</span>
              {/if}
            </span>
            {#if i === sel}
              <span class="keys">
                {#if it.reveal}<span class="kbd">Ctrl</span><span class="kbd">Enter</span><span class="k">Show in folder</span>{/if}
                <span class="kbd">Enter</span>
              </span>
            {/if}
          </div>
        {/each}
      </div>
      {#if error}<div class="error">{error}</div>{/if}
    {:else if error}
      <div class="error">{error}</div>
    {/if}
  </div>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 64px;
    padding: 0 20px;
    flex: none;
  }
  .bar :global(.lens) {
    color: var(--text-2);
    flex: none;
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: transparent;
    font-size: 24px;
    font-weight: 400;
    letter-spacing: -0.01em;
    color: var(--text);
  }
  input::placeholder {
    color: var(--text-3);
  }
  .hint {
    font-size: 20px;
    white-space: nowrap;
    max-width: 40%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .results {
    max-height: 432px;
    overflow-y: auto;
    padding: 0 8px 8px;
    border-top: 1px solid var(--sep);
  }
  .group {
    padding: 10px 12px 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-3);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 11px;
    height: 40px;
    padding: 0 12px;
    border-radius: 8px;
  }
  .row.top {
    height: 54px;
  }
  .row.sel {
    background: var(--accent);
    color: #fff;
  }
  .row.sel .sub,
  .row.sel .k {
    color: rgb(255 255 255 / 0.78);
  }
  .row.armed {
    background: #ff453a;
  }
  .row img {
    width: 28px;
    height: 28px;
    flex: none;
  }
  .row.top img {
    width: 38px;
    height: 38px;
  }
  .glyph {
    flex: none;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 7px;
    color: #fff;
  }
  .row.top .glyph {
    width: 36px;
    height: 36px;
    border-radius: 9px;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .title,
  .sub {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 14px;
    font-weight: 500;
  }
  .row.top .title {
    font-size: 16px;
    font-weight: 600;
  }
  .title.calc {
    font-variant-numeric: tabular-nums;
  }
  .sub {
    font-size: 11.5px;
    color: var(--text-2);
  }
  .sub.warn {
    color: #fff;
    font-weight: 600;
  }
  .keys {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: none;
  }
  .keys .kbd {
    background: rgb(255 255 255 / 0.22);
    color: #fff;
    border-color: transparent;
  }
  .k {
    font-size: 11px;
    margin: 0 8px 0 2px;
  }
  .flash {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 48px;
    border-top: 1px solid var(--sep);
    color: #30d158;
    font-weight: 600;
  }
  .error {
    padding: 10px 20px 12px;
    border-top: 1px solid var(--sep);
    color: #ff453a;
    font-size: 12px;
  }
</style>
