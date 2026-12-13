<script lang="ts">
  // Renders one widget face: looks the kind up in the registry and loads its
  // component on demand, so only the widgets in use are ever loaded.
  import type { Component } from "svelte";
  import type { WidgetInstance } from "../lib/api";
  import { loadComponent } from "./registry";

  let { w, width, height, setConfig }: { w: WidgetInstance; width: number; height: number; setConfig: (id: string, patch: Record<string, any>) => void } = $props();
  const cfg = $derived(w.config ?? {});
  const save = (patch: Record<string, any>) => setConfig(w.id, patch);
  let Comp = $state<Component<any> | null>(null);
  let missing = $state(false);
  $effect(() => {
    const kind = w.kind;
    missing = false;
    loadComponent(kind).then((c) => {
      if (kind !== w.kind) return;
      Comp = c;
      missing = !c;
    });
  });
  const FONTS: Record<string, string> = {
    rounded: '"Segoe UI Variable Display", "Nunito", "Segoe UI", sans-serif',
    serif: 'Georgia, "Times New Roman", serif',
    mono: "var(--mono)",
    condensed: '"Bahnschrift Condensed", "Arial Narrow", sans-serif',
  };
  const st = $derived(w.style);
  const font = $derived(st?.font ? FONTS[st.font] : "");
</script>

<div class="body" style:font-family={font || undefined} style:--w-font={font || undefined} style:--accent={st?.accent || undefined}>
  {#if Comp}
    <Comp {w} kind={w.kind} {cfg} {save} {width} {height} variant={st?.variant ?? ""} animate={st?.animate ?? true} />
  {:else if missing}
    <div class="missing">Unknown widget “{w.kind}”</div>
  {/if}
</div>

<style>
  .body {
    position: relative;
    z-index: 3;
    width: 100%;
    height: 100%;
    font-size: calc(13px * var(--font-scale));
    border-radius: inherit;
  }
  .body :global(.wlabel) {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: var(--text-2);
  }
  .missing {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 14px;
    text-align: center;
    font-size: 12px;
    color: var(--text-3);
  }
</style>
