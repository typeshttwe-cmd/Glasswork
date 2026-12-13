<script lang="ts">
  import type { KindProps } from "../props";
  let { cfg, save, width }: KindProps = $props();
  const PAPER: Record<string, [string, string]> = {
    yellow: ["#fff3a8", "#ffe36e"],
    pink: ["#ffd1e0", "#ffb0c8"],
    blue: ["#cde8ff", "#a9d4ff"],
    green: ["#d4f5c9", "#b3eaa3"],
    purple: ["#e6d9ff", "#d0bcff"],
    white: ["#ffffff", "#ececec"],
  };
  const paper = $derived(PAPER[cfg.color ?? "yellow"] ?? PAPER.yellow);
  let text = $state("");
  let editing = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const saved = cfg.text ?? "";
    if (!editing) text = saved;
  });
  function input() {
    editing = true;
    clearTimeout(timer);
    timer = setTimeout(flush, 600);
  }
  function flush() {
    clearTimeout(timer);
    editing = false;
    if ((cfg.text ?? "") !== text) save({ text });
  }
  const tilt = $derived(((cfg.seed ?? 0) % 5) - 2);
</script>

<div class="st" style="--a:{paper[0]};--b:{paper[1]};--tilt:{tilt * 0.4}deg">
  <div class="tape"></div>
  <textarea bind:value={text} oninput={input} onblur={flush} placeholder="Write something…" spellcheck="false" style="font-size:{Math.max(13, Math.min(20, width / 14))}px"></textarea>
</div>

<style>
  .st {
    position: absolute;
    inset: 0;
    border-radius: 4px 4px 14px 4px;
    background: linear-gradient(170deg, var(--a), var(--b));
    box-shadow:
      0 14px 24px -14px rgb(0 0 0 / 0.55),
      inset 0 -18px 30px -24px rgb(0 0 0 / 0.25);
    transform: rotate(var(--tilt));
    color: #3a3220;
    padding: 18px 14px 12px;
  }
  .tape {
    position: absolute;
    top: -7px;
    left: 50%;
    width: 64px;
    height: 18px;
    margin-left: -32px;
    background: rgb(255 255 255 / 0.55);
    border: 1px solid rgb(0 0 0 / 0.05);
    transform: rotate(-3deg);
  }
  textarea {
    width: 100%;
    height: 100%;
    border: none;
    outline: none;
    resize: none;
    background: transparent;
    color: inherit;
    font-family: "Segoe Print", "Ink Free", "Comic Sans MS", var(--font);
    line-height: 1.45;
    scrollbar-width: none;
  }
  textarea::placeholder {
    color: rgb(58 50 32 / 0.45);
  }
</style>
