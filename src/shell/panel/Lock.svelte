<script lang="ts">
  // Lock transition. Windows owns the real lock screen (it alone checks the
  // password), so the shells play their own animation, then hand over to
  // LockWorkStation. Esc or a click within the first moment cancels.
  import { onMount } from "svelte";
  import { call } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import { DAYS, MONTHS, pad, shell } from "../store.svelte";

  let { env, onclose }: { env: string; onclose: () => void } = $props();
  let t: ReturnType<typeof setTimeout>;
  onMount(() => {
    t = setTimeout(async () => {
      await call("shell_lock_now").catch(() => {});
      onclose();
    }, 1400);
    return () => clearTimeout(t);
  });
  const cancel = () => {
    clearTimeout(t);
    onclose();
  };
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="lock {env}" onclick={cancel}>
  {#if env === "serpantinum"}
    <div class="s-clock">
      <span class="hh">{pad(shell.now.getHours())}</span>
      <span class="mm">{pad(shell.now.getMinutes())}</span>
    </div>
    <span class="s-date">{DAYS[shell.now.getDay()]}, {shell.now.getDate()} {MONTHS[shell.now.getMonth()]}</span>
    <span class="s-hint"><Icon name="lock" size={14} /> locking…</span>
  {:else}
    <div class="c-ring"><Icon name="lock" size={40} /></div>
    <span class="c-time">{pad(shell.now.getHours())}:{pad(shell.now.getMinutes())}</span>
    <span class="c-date">{DAYS[shell.now.getDay()]} {shell.now.getDate()} {MONTHS[shell.now.getMonth()]}</span>
  {/if}
</div>

<style>
  .lock {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
  }
  /* Caelestia: the surface closes in from the edges like its frame. */
  .lock.caelestia,
  .lock:not(.serpantinum) {
    background: rgb(var(--p-surface));
    color: rgb(var(--p-on-surface));
    animation: c-close 0.9s cubic-bezier(0.38, 1.21, 0.22, 1);
  }
  @keyframes c-close {
    from {
      clip-path: inset(48% 48% round 999px);
    }
    to {
      clip-path: inset(0 round 0);
    }
  }
  .c-ring {
    width: 110px;
    height: 110px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    background: rgb(var(--p-primary-container));
    color: rgb(var(--p-on-primary-container));
    animation: pulse 1.2s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      transform: scale(1.06);
    }
  }
  .c-time {
    font-size: 64px;
    font-weight: 700;
    color: rgb(var(--p-primary));
    font-variant-numeric: tabular-nums;
  }
  .c-date {
    color: rgb(var(--p-on-surface-variant));
    font-size: 16px;
  }
  /* Serpantinum: a blurred veil and a stacked mono clock. */
  .lock.serpantinum {
    background: rgb(var(--p-crust) / 0.72);
    backdrop-filter: blur(30px) saturate(1.2);
    color: rgb(var(--p-text));
    font-family: "Cascadia Mono", "JetBrains Mono", Consolas, monospace;
    animation: s-in 0.6s cubic-bezier(0.22, 1, 0.36, 1);
    gap: 6px;
  }
  @keyframes s-in {
    from {
      opacity: 0;
      backdrop-filter: blur(0);
    }
  }
  .s-clock {
    display: flex;
    flex-direction: column;
    align-items: center;
    line-height: 0.9;
    font-weight: 800;
    font-size: 120px;
  }
  .s-clock .hh {
    color: rgb(var(--p-mauve));
  }
  .s-clock .mm {
    color: rgb(var(--p-text));
  }
  .s-date {
    font-size: 16px;
    color: rgb(var(--p-subtext0));
  }
  .s-hint {
    margin-top: 18px;
    display: flex;
    gap: 6px;
    align-items: center;
    font-size: 13px;
    padding: 6px 14px;
    border-radius: 10px;
    background: rgb(var(--p-surface0));
  }
</style>
