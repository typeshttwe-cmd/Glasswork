<script lang="ts">
  // Right-click menu of a workspace indicator.
  import { call } from "../../lib/api";
  import { shell } from "../store.svelte";

  let { at, index, onclose }: { at: { x: number; y: number } | null; index: number; onclose: () => void } = $props();

  const items = $derived([
    { label: `Go to workspace ${index + 1}`, run: () => shell.go(index) },
    { label: "Move this window here", run: () => shell.action(`movetoworkspace ${index + 1}`) },
    { label: "New workspace", run: () => call("workspace_create").catch(() => {}), off: !shell.ws.native },
    { label: "Rename, wallpaper…", run: () => call("shell_open", { drawer: "overview" }) },
    { label: "Remove workspace", run: () => call("workspace_remove", { index }).catch(() => {}), off: !shell.ws.native || shell.ws.count < 2 || index >= shell.ws.count, danger: true },
  ]);
</script>

{#if at}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="menu" data-hit style="left:{at.x}px; top:{at.y}px" onmouseleave={onclose}>
    {#each items as it (it.label)}
      <button class:danger={it.danger} disabled={it.off} onclick={() => { it.run(); onclose(); }}>{it.label}</button>
    {/each}
  </div>
{/if}

<style>
  .menu {
    position: fixed;
    z-index: 60;
    min-width: 200px;
    padding: 6px;
    display: flex;
    flex-direction: column;
    border-radius: var(--menu-radius, 14px);
    background: var(--menu-bg, rgb(24 24 28 / 0.96));
    color: var(--menu-fg, #eee);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.4);
    animation: pop 0.25s cubic-bezier(0.38, 1.21, 0.22, 1);
    transform-origin: top left;
  }
  button {
    text-align: left;
    padding: 8px 12px;
    font-size: 13px;
    border-radius: calc(var(--menu-radius, 14px) - 6px);
  }
  button:hover:not(:disabled) {
    background: var(--menu-hover, rgb(255 255 255 / 0.08));
  }
  button:disabled {
    opacity: 0.4;
  }
  .danger {
    color: var(--menu-danger, #ff8a80);
  }
  @keyframes pop {
    from {
      transform: scale(0.9);
      opacity: 0;
    }
  }
</style>
