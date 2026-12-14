<script lang="ts">
  // Caelestia's session menu: a column of large rounded buttons.
  import { call } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";

  const items = [
    { id: "lock", icon: "lock", label: "Lock", run: () => call("shell_open", { drawer: "lock" }) },
    { id: "logout", icon: "logout", label: "Sign out", run: () => call("builtin", { name: "signout" }) },
    { id: "sleep", icon: "moon", label: "Sleep", run: () => call("builtin", { name: "sleep" }) },
    { id: "restart", icon: "restart", label: "Restart", run: () => call("builtin", { name: "restart" }) },
    { id: "shutdown", icon: "power", label: "Shut down", run: () => call("builtin", { name: "shutdown" }) },
  ];
  let armed = $state("");
  // Destructive entries need a second click.
  function press(it: (typeof items)[number]) {
    if (it.id === "lock" || armed === it.id) {
      armed = "";
      it.run();
    } else armed = it.id;
  }
</script>

<div class="session">
  {#each items as it (it.id)}
    <button class:armed={armed === it.id} title={it.label} onclick={() => press(it)} onmouseleave={() => armed === it.id && (armed = "")}>
      <Icon name={it.icon} size={26} />
      {#if armed === it.id}<span>Again to {it.label.toLowerCase()}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .session {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  button {
    width: 80px;
    height: 80px;
    border-radius: 24px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    align-items: center;
    justify-content: center;
    background: rgb(var(--p-surface-container-high));
    color: rgb(var(--p-on-surface));
    transition: border-radius 0.35s cubic-bezier(0.38, 1.21, 0.22, 1), background 0.2s;
  }
  button:hover {
    border-radius: 999px;
    background: rgb(var(--p-secondary-container));
  }
  button:first-child {
    background: rgb(var(--p-primary));
    color: rgb(var(--p-on-primary));
  }
  .armed {
    background: rgb(var(--p-error)) !important;
    color: rgb(var(--p-surface)) !important;
  }
  span {
    font-size: 9.5px;
    font-weight: 600;
    text-align: center;
    line-height: 1.1;
  }
</style>
