<script lang="ts">
  let { value, size = 56, stroke = 6, color = "var(--accent)", label = "", sub = "" }: {
    value: number | null;
    size?: number;
    stroke?: number;
    color?: string;
    label?: string;
    sub?: string;
  } = $props();
  const r = $derived((size - stroke) / 2);
  const c = $derived(2 * Math.PI * r);
  const v = $derived(Math.max(0, Math.min(100, value ?? 0)));
</script>

<div class="ring" style="width:{size}px">
  <svg width={size} height={size}>
    <circle cx={size / 2} cy={size / 2} {r} class="track" stroke-width={stroke} />
    {#if value !== null}
      <circle
        cx={size / 2}
        cy={size / 2}
        {r}
        stroke={color}
        stroke-width={stroke}
        stroke-linecap="round"
        stroke-dasharray={c}
        stroke-dashoffset={c * (1 - v / 100)}
        transform="rotate(-90 {size / 2} {size / 2})"
        class="val"
      />
    {/if}
    <text x="50%" y="50%" dy="0.36em" text-anchor="middle" style="font-size:{size * 0.24}px">
      {value === null ? "—" : Math.round(v)}<tspan style="font-size:{size * 0.14}px" dx="1">{value === null ? "" : "%"}</tspan>
    </text>
  </svg>
  {#if label}<span class="label">{label}</span>{/if}
  {#if sub}<span class="sub">{sub}</span>{/if}
</div>

<style>
  .ring {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .track {
    fill: none;
    stroke: var(--fill-2);
  }
  .val {
    fill: none;
    transition: stroke-dashoffset 0.4s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  text {
    fill: var(--text);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-2);
  }
  .sub {
    font-size: 10px;
    color: var(--text-3);
    margin-top: -3px;
    white-space: nowrap;
  }
</style>
