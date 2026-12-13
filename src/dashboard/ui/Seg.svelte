<script lang="ts" generics="T extends string | number">
  let { value = $bindable(), options }: { value: T; options: { value: T; label: string }[] } = $props();
</script>

<div class="segmented">
  {#each options as o}
    <button class:on={o.value === value} onclick={() => (value = o.value)}>{o.label}</button>
  {/each}
</div>
