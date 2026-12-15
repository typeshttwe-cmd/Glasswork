<script lang="ts">
  // The focusable drawer window of the environment shells: launcher,
  // overview, clipboard, wallpapers and the lock transition. It covers the
  // monitor while open; clicking outside the drawer or Esc closes it.
  import { onMount } from "svelte";
  import { call, on } from "../../lib/api";
  import { shell } from "../store.svelte";
  import Launcher from "./Launcher.svelte";
  import Overview from "./Overview.svelte";
  import Clipboard from "./Clipboard.svelte";
  import Wallpapers from "./Wallpapers.svelte";
  import Lock from "./Lock.svelte";

  let drawer = $state("");
  let closing = $state(false);
  let gen = $state(0);
  let closer: ReturnType<typeof setTimeout> | undefined;
  // The page draws a drawer before its window is on screen. Its opening
  // animation holds at the first frame until then, or most of it would
  // have played unseen.
  let waiting = $state(false);
  let starter: ReturnType<typeof setTimeout> | undefined;
  function start() {
    clearTimeout(starter);
    // Two frames: the first one with the window shown has been drawn.
    requestAnimationFrame(() => requestAnimationFrame(() => (waiting = false)));
  }
  const env = $derived(shell.env || "caelestia");

  function open(d: string) {
    // Opened again while it was still fading out: stay.
    clearTimeout(closer);
    closing = false;
    waiting = true;
    clearTimeout(starter);
    starter = setTimeout(start, 250);
    drawer = d;
    gen++;
  }
  function close() {
    if (!drawer) return;
    closing = true;
    clearTimeout(closer);
    closer = setTimeout(() => {
      drawer = "";
      closing = false;
      call("shell_close").catch(() => {});
    }, 160);
  }

  onMount(() => {
    shell.init();
    on<{ drawer: string }>("shell-open", (p) => open(p.drawer));
    on("shell-shown", start);
    on("shell-closing", close);
    on("shell-close", () => {
      clearTimeout(closer);
      drawer = "";
      closing = false;
    });
    call<string>("shell_current").then((d) => d && open(d)).catch(() => {});
    const k = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  });

  const place = $derived(
    drawer === "overview" || drawer === "lock"
      ? "full"
      : env === "serpantinum"
        ? drawer === "wallpapers"
          ? "s-bottom"
          : "s-top"
        : "c-bottom",
  );
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="gw-panel {env}" class:closing class:waiting onclick={(e) => e.target === e.currentTarget && close()} style="--T:{shell.mode?.frame ? shell.mode.frameThickness : 0}px; --B:{shell.mode?.barSize ?? 40}px">
  {#if drawer}
    {#key gen}
      {#if place === "full"}
        {#if drawer === "overview"}<Overview {env} onclose={close} />{:else}<Lock {env} onclose={close} />{/if}
      {:else}
        <div class="drawer {place}">
          {#if drawer === "launcher"}
            <Launcher {env} onclose={close} onswitch={open} />
          {:else if drawer === "clipboard"}
            <Clipboard {env} onclose={close} />
          {:else if drawer === "wallpapers"}
            <Wallpapers {env} onclose={close} />
          {/if}
        </div>
      {/if}
    {/key}
  {/if}
</div>

<style>
  :global(html:not([data-preview])),
  :global(html:not([data-preview]) body) {
    background: transparent !important;
    margin: 0;
    overflow: hidden;
  }
  .gw-panel {
    position: fixed;
    inset: 0;
    transition: opacity 0.16s;
    font-family: "Inter Variable", "Segoe UI Variable", sans-serif;
  }
  .gw-panel.closing {
    opacity: 0;
  }
  .gw-panel.waiting,
  .gw-panel.waiting :global(*) {
    animation-play-state: paused !important;
  }
  .drawer {
    position: fixed;
    left: 50%;
    translate: -50% 0;
  }
  /* Caelestia: grows up out of the bottom edge of the frame, with the
     frame's concave corners. */
  .c-bottom {
    --R: 25px;
    --surf: rgb(var(--p-surface) / var(--shell-alpha, 0.92));
    bottom: var(--T);
    width: 600px;
    padding: 14px 14px 16px;
    background: var(--surf);
    color: rgb(var(--p-on-surface));
    border-radius: var(--R) var(--R) 0 0;
    animation: c-up 0.5s cubic-bezier(0.38, 1.21, 0.22, 1);
    transform-origin: bottom center;
  }
  .c-bottom:has(:global(.wp)) {
    width: auto;
  }
  .c-bottom::before,
  .c-bottom::after {
    content: "";
    position: absolute;
    bottom: 0;
    width: var(--R);
    height: var(--R);
  }
  .c-bottom::before {
    left: calc(var(--R) * -1);
    background: radial-gradient(circle at 0 0, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  .c-bottom::after {
    right: calc(var(--R) * -1);
    background: radial-gradient(circle at 100% 0, transparent calc(var(--R) - 0.5px), var(--surf) var(--R));
  }
  /* Both ends are spelled out: a clip cannot be blended with "none", the
     browser then switches from one to the other in a single frame. The
     sides stay open for the concave corners outside the box. */
  @keyframes c-up {
    from {
      clip-path: inset(100% calc(var(--R) * -1) 0);
    }
    to {
      clip-path: inset(0 calc(var(--R) * -1) 0);
    }
  }
  /* Serpantinum: a floating card under the bar (or above the bottom edge
     for wallpapers), mono accents, Catppuccin roles. */
  .s-top,
  .s-bottom {
    width: 600px;
    padding: 12px;
    border-radius: 12px;
    background: rgb(var(--p-base) / 0.96);
    border: 1px solid rgb(var(--p-surface1));
    color: rgb(var(--p-text));
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.45);
  }
  .s-top {
    top: calc(var(--B) + 18px);
    animation: s-drop 0.45s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .s-bottom {
    bottom: 24px;
    width: auto;
    animation: s-rise 0.45s cubic-bezier(0.22, 1, 0.36, 1);
  }
  @keyframes s-drop {
    from {
      opacity: 0;
      transform: translateY(-16px) scale(0.97);
    }
  }
  @keyframes s-rise {
    from {
      opacity: 0;
      transform: translateY(16px) scale(0.97);
    }
  }
</style>
