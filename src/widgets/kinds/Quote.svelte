<script lang="ts">
  import type { KindProps } from "../props";
  import { tick } from "../shared.svelte";
  import { QUOTES } from "./quotes";
  let { cfg, width, height }: KindProps = $props();
  const list = $derived.by<[string, string][]>(() => {
    const own = String(cfg.own ?? "")
      .split("\n")
      .map((l) => l.trim())
      .filter(Boolean)
      .map((l) => {
        const [t, a] = l.split(/\s+[—–-]\s+(?=[^—–-]+$)/);
        return [t, a ?? ""] as [string, string];
      });
    return own.length ? own : QUOTES;
  });
  let clicks = $state(0);
  const every = $derived(cfg.every ?? "day");
  const n = $derived.by(() => {
    const d = tick.now;
    const base = every === "hour" ? Math.floor(d.getTime() / 3600000) : Math.floor((d.getTime() - d.getTimezoneOffset() * 60000) / 86400000);
    return every === "click" ? clicks : base + clicks;
  });
  const q = $derived(list[((n * 7919) % list.length + list.length) % list.length]);
  const size = $derived(Math.max(13, Math.min(26, Math.sqrt((width * height) / Math.max(20, q[0].length)) * 0.7)));
</script>

<button class="qt" data-interactive onclick={() => clicks++} title="Show another">
  <span class="mark">“</span>
  <span class="t" style="font-size:{size}px">{q[0]}</span>
  {#if q[1] && height >= 110}<span class="a">— {q[1]}</span>{/if}
</button>

<style>
  .qt {
    all: unset;
    box-sizing: border-box;
    position: absolute;
    inset: 0;
    padding: 14px 18px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 6px;
    cursor: pointer;
    color: var(--text);
  }
  .mark {
    position: absolute;
    top: -6px;
    left: 8px;
    font: 700 64px Georgia, serif;
    color: var(--accent);
    opacity: 0.35;
  }
  .t {
    font-family: var(--w-font, Georgia, "Times New Roman", serif);
    line-height: 1.3;
    font-weight: 500;
  }
  .a {
    font-size: 12px;
    color: var(--text-2);
  }
</style>
