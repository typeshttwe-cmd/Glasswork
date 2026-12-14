<script lang="ts">
  // Tabs above grouped windows (Hyprland's group bar): one tab per window
  // sharing the tile; clicking a tab brings that window to the front.
  import { shell } from "../store.svelte";
  import { call } from "../../lib/api";
  import { toCss } from "./hits";

  const groups = $derived(
    shell.wm.groups.map((g) => ({ ...g, css: toCss(g.rect) })).filter((g) => g.css.x > -10 && g.css.x < window.innerWidth),
  );
</script>

{#each groups as g (g.members.map((m) => m.hwnd).join(","))}
  <div class="tabs" data-hit style="left:{g.css.x}px; top:{g.css.y}px; width:{g.css.w}px">
    {#each g.members as m, i (m.hwnd)}
      <button class="tab" class:front={i === 0} title={m.title} onclick={() => call("window_focus", { hwnd: m.hwnd })}>
        {m.title || "Window"}
      </button>
    {/each}
  </div>
{/each}

<style>
  .tabs {
    position: fixed;
    display: flex;
    gap: 4px;
    height: 22px;
  }
  .tab {
    flex: 1;
    min-width: 0;
    font-size: 11.5px;
    padding: 0 10px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    border-radius: var(--tab-radius, 8px);
    background: var(--tab-bg, rgb(30 30 34 / 0.85));
    color: var(--tab-fg, #ddd);
  }
  .tab.front {
    background: var(--tab-active-bg, #9bd0cc);
    color: var(--tab-active-fg, #000);
    font-weight: 600;
  }
</style>
