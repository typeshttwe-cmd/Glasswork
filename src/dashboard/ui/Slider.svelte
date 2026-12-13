<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 1,
    step = 0.01,
    format = (v: number) => `${Math.round(v * 100)}%`,
    width = 220,
  }: { value: number; min?: number; max?: number; step?: number; format?: (v: number) => string; width?: number } = $props();
  const p = $derived(((value - min) / (max - min)) * 100);
</script>

<div class="sl" style="width:{width}px">
  <input type="range" class="slider" {min} {max} {step} bind:value style="--p:{p}%" />
  <span class="v tabular">{format(value)}</span>
</div>

<style>
  .sl {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  input {
    flex: 1;
  }
  .v {
    min-width: 44px;
    text-align: right;
    font-size: 12px;
    color: var(--text-2);
  }
</style>
