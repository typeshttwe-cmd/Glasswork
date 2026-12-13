<script lang="ts">
  let { value = $bindable(false), label = "Toggle", onchange }: { value: boolean; label?: string; onchange?: (v: boolean) => void } = $props();
</script>

<button
  class="switch"
  class:on={value}
  role="switch"
  aria-checked={value}
  aria-label={label}
  onclick={() => {
    value = !value;
    onchange?.(value);
  }}
></button>
