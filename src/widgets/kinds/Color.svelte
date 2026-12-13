<script lang="ts">
  import type { KindProps } from "../props";
  let { cfg, height }: KindProps = $props();
  const a = $derived(cfg.a ?? "#0a84ff");
  const b = $derived(cfg.b ?? "#bf5af2");
  const mode = $derived(cfg.mode ?? "gradient");
  const bg = $derived(
    mode === "solid"
      ? a
      : mode === "mesh"
        ? `radial-gradient(at 20% 20%, ${a}, transparent 60%), radial-gradient(at 80% 80%, ${b}, transparent 60%), linear-gradient(135deg, ${a}, ${b})`
        : `linear-gradient(135deg, ${a}, ${b})`,
  );
</script>

<div class="cl" class:anim={mode === "animated"} style="--a:{a};--b:{b};background:{mode === 'animated' ? '' : bg}">
  {#if cfg.label && height >= 60}<span class="lb">{cfg.label}</span>{/if}
</div>

<style>
  .cl {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    display: flex;
    align-items: flex-end;
    padding: 12px 14px;
  }
  .cl.anim {
    background: linear-gradient(120deg, var(--a), var(--b), var(--a));
    background-size: 300% 300%;
    animation: shift 14s ease-in-out infinite;
  }
  @keyframes shift {
    50% {
      background-position: 100% 50%;
    }
  }
  .lb {
    color: #fff;
    font-weight: 700;
    font-size: 15px;
    text-shadow: 0 1px 6px rgb(0 0 0 / 0.35);
  }
</style>
