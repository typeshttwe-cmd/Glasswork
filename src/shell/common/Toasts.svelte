<script lang="ts">
  import { shell } from "../store.svelte";
  import Icon from "../../lib/Icon.svelte";
  import { call } from "../../lib/api";

  let { top = 12, right = 12 }: { top?: number; right?: number } = $props();
</script>

<div class="toasts" style="top:{top}px; right:{right}px">
  {#each shell.toasts as n (n.id)}
    <button class="toast" data-hit onclick={() => {
      shell.toasts = shell.toasts.filter((t) => t.id !== n.id);
      call("notices_dismiss", { id: n.id }).catch(() => {});
    }}>
      <span class="ico"><Icon name={n.icon || "bell"} size={17} /></span>
      <span class="txt">
        <span class="src">{n.source}</span>
        <b>{n.title}</b>
        {#if n.body}<span class="body">{n.body}</span>{/if}
      </span>
    </button>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: var(--toast-w, 380px);
    z-index: 40;
  }
  .toast {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    text-align: left;
    padding: 12px 14px;
    border-radius: var(--toast-radius, 16px);
    background: var(--toast-bg, rgb(20 20 24 / 0.92));
    color: var(--toast-fg, #eee);
    border: 1px solid var(--toast-border, transparent);
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.35);
    animation: toast-in 0.45s cubic-bezier(0.38, 1.21, 0.22, 1);
  }
  .ico {
    width: 34px;
    height: 34px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--toast-icon-radius, 999px);
    background: var(--toast-icon-bg, rgb(255 255 255 / 0.1));
    color: var(--toast-icon-fg, inherit);
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    font-size: 12.5px;
  }
  .src {
    font-size: 11px;
    opacity: 0.65;
  }
  b {
    font-size: 13.5px;
    font-weight: 600;
  }
  .body {
    opacity: 0.8;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  @keyframes toast-in {
    from {
      transform: translateX(110%);
      opacity: 0;
    }
  }
</style>
