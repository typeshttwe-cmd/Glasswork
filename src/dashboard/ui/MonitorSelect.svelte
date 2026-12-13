<script lang="ts">
  let { value = $bindable(-1), rt }: { value: number; rt: any } = $props();
  const monitors = $derived<any[]>(rt?.monitors ?? []);
</script>

<select bind:value>
  <option value={-1}>Primary display</option>
  {#each monitors as m}
    <option value={m.index}>Display {m.index + 1} — {m.width}×{m.height}</option>
  {/each}
</select>
