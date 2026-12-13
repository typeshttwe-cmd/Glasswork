<script lang="ts">
  // Focus cycles on top of Glasswork's own timer (so the island shows the
  // countdown and the alert), optionally turning on Focus while working.
  import type { KindProps } from "../props";
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import { tick } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, save, width, height }: KindProps = $props();
  const LABEL = { work: "Focus", short: "Short Break", long: "Long Break" } as const;
  type Phase = keyof typeof LABEL;
  const phase = $derived<Phase>(cfg.phase ?? "work");
  const round = $derived<number>(cfg.round ?? 1);
  const rounds = $derived<number>(cfg.rounds ?? 4);
  const mins = (p: Phase) => (p === "work" ? cfg.work ?? 25 : p === "short" ? cfg.short ?? 5 : cfg.long ?? 15);
  const t = $derived(live.timer);
  const ours = $derived(!!t?.running && t.label.startsWith("Pomodoro"));
  const remaining = $derived(ours && t ? Math.max(0, t.remaining - (t.paused ? 0 : (tick.now.getTime() - live.timerAt) / 1000)) : mins(phase) * 60);
  const total = $derived(ours && t ? t.total : mins(phase) * 60);
  const frac = $derived(total ? 1 - remaining / total : 0);
  const color = $derived(phase === "work" ? "#ff453a" : "#30d158");

  // Notice our timer finishing, then line up the next phase.
  let wasOurs = false;
  $effect(() => {
    const running = ours;
    if (wasOurs && !running && t && !t.running) {
      const next: Phase = phase === "work" ? (round >= rounds ? "long" : "short") : "work";
      save({ phase: next, round: phase === "work" ? round : phase === "short" ? round + 1 : 1 });
      if (cfg.focus ?? true) call("focus_set", { on: false });
    }
    wasOurs = running;
  });

  function start() {
    call("timer_start", { secs: mins(phase) * 60, label: `Pomodoro · ${LABEL[phase]}` });
    if (phase === "work" && (cfg.focus ?? true)) call("focus_set", { on: true });
  }
  const pause = () => call("timer_control", { action: t?.paused ? "resume" : "pause" });
  function skip() {
    if (ours) call("timer_control", { action: "cancel" });
    const next: Phase = phase === "work" ? (round >= rounds ? "long" : "short") : "work";
    save({ phase: next, round: phase === "short" ? round + 1 : phase === "long" ? 1 : round });
    if (cfg.focus ?? true) call("focus_set", { on: false });
  }
  const mmss = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
  const R = 42;
  const C = 2 * Math.PI * R;
  const ring = $derived(Math.min(width - 24, height - (height >= 160 ? 70 : 24), 130));
</script>

<div class="pd" style="--c:{color}">
  <div class="ring" style="width:{ring}px;height:{ring}px">
    <svg viewBox="-50 -50 100 100">
      <circle r={R} class="track" />
      <circle r={R} class="prog" stroke-dasharray={C} stroke-dashoffset={C * (1 - frac)} transform="rotate(-90)" />
    </svg>
    <div class="inner">
      <b style="font-size:{ring / 4.6}px">{mmss(remaining)}</b>
      {#if ring >= 90}<span>{LABEL[phase]}</span>{/if}
    </div>
  </div>
  {#if height >= 160}
    <div class="dots">{#each Array(rounds) as _, i}<i class:on={i < round - (phase === "work" ? 1 : 0) || (i === round - 1 && phase !== "work")}></i>{/each}</div>
    <div class="btns">
      {#if ours}
        <button class="b" data-interactive onclick={pause} aria-label={t?.paused ? "Resume" : "Pause"}><Icon name={t?.paused ? "play" : "pause"} size={12} /></button>
      {:else}
        <button class="b main" data-interactive onclick={start}><Icon name="play" size={11} /> Start</button>
      {/if}
      <button class="b" data-interactive onclick={skip} aria-label="Skip"><Icon name="next" size={12} /></button>
    </div>
  {:else}
    <button class="overlay" data-interactive onclick={ours ? pause : start} aria-label="Start or pause"></button>
  {/if}
</div>

<style>
  .pd {
    position: relative;
    height: 100%;
    padding: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .ring {
    position: relative;
  }
  svg {
    width: 100%;
    height: 100%;
  }
  .track {
    fill: none;
    stroke: var(--fill-2);
    stroke-width: 6;
  }
  .prog {
    fill: none;
    stroke: var(--c);
    stroke-width: 6;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.9s linear;
  }
  .inner {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  .inner b {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .inner span {
    font-size: 11px;
    color: var(--c);
    font-weight: 600;
  }
  .dots {
    display: flex;
    gap: 5px;
  }
  .dots i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--fill-3);
  }
  .dots i.on {
    background: var(--c);
  }
  .btns {
    display: flex;
    gap: 8px;
  }
  .b {
    border: none;
    border-radius: 999px;
    height: 26px;
    min-width: 26px;
    padding: 0 10px;
    font: 600 12px var(--font);
    background: var(--fill-2);
    color: var(--text);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }
  .b.main {
    background: color-mix(in srgb, var(--c) 28%, transparent);
    color: var(--c);
  }
  .overlay {
    position: absolute;
    inset: 0;
    background: none;
    border: none;
    cursor: pointer;
  }
</style>
