<script lang="ts">
  // Caelestia's sidebar: quick toggles over the notification list, grouped
  // by app, with clear-all and do-not-disturb.
  import { call } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import { shell } from "../store.svelte";

  let dnd = $state(false);
  call<boolean>("focus_get").then((v) => (dnd = v)).catch(() => {});

  const groups = $derived.by(() => {
    const m = new Map<string, typeof shell.notices>();
    for (const n of shell.notices) m.set(n.source, [...(m.get(n.source) ?? []), n]);
    return [...m.entries()];
  });
  const ago = (at: number) => {
    const s = Math.max(0, (Date.now() - at) / 1000);
    return s < 60 ? "now" : s < 3600 ? `${Math.floor(s / 60)}m` : s < 86400 ? `${Math.floor(s / 3600)}h` : `${Math.floor(s / 86400)}d`;
  };
  const toggles = $derived([
    { id: "wifi", icon: shell.radio("wifi") ? "wifi" : "wifi-off", label: "Wi-Fi", on: shell.radio("wifi"), run: () => shell.toggleRadio("wifi") },
    { id: "bt", icon: "bluetooth", label: "Bluetooth", on: shell.radio("bluetooth"), run: () => shell.toggleRadio("bluetooth") },
    { id: "dnd", icon: dnd ? "bell-off" : "bell", label: "Do not disturb", on: dnd, run: () => call("focus_set", { on: !dnd }).then(() => (dnd = !dnd)) },
    { id: "float", icon: "layers", label: "Tiling", on: shell.wm.on, run: () => shell.action("toggletiling") },
  ]);
</script>

<div class="side">
  <div class="toggles">
    {#each toggles as t (t.id)}
      <button class="tg" class:on={t.on} title={t.label} onclick={t.run}><Icon name={t.icon} size={18} /></button>
    {/each}
  </div>
  <div class="head">
    <b>Notifications</b>
    {#if shell.notices.length}
      <button class="clear" onclick={() => call("notices_dismiss", {})}><Icon name="trash" size={14} /> Clear</button>
    {/if}
  </div>
  <div class="list">
    {#each groups as [src, list] (src)}
      <div class="grp">
        <div class="gh"><span class="gi"><Icon name={list[0].icon || "bell"} size={14} /></span>{src}<span class="cnt">{list.length}</span>
          <button class="x" aria-label="Dismiss {src}" onclick={() => call("notices_dismiss", { source: src })}><Icon name="close" size={12} /></button>
        </div>
        {#each list.slice(0, 4) as n (n.id)}
          <div class="n">
            <div class="row"><b>{n.title}</b><span class="t">{ago(n.at)}</span></div>
            {#if n.body}<span class="body">{n.body}</span>{/if}
          </div>
        {/each}
      </div>
    {:else}
      <div class="empty"><Icon name="bell-off" size={40} /><span>No notifications</span></div>
    {/each}
  </div>
</div>

<style>
  .side {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
  }
  .toggles {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }
  .tg {
    height: 52px;
    border-radius: 18px;
    display: grid;
    place-items: center;
    background: rgb(var(--p-surface-container-high));
    color: rgb(var(--p-on-surface));
    transition: border-radius 0.35s cubic-bezier(0.38, 1.21, 0.22, 1), background 0.25s;
  }
  .tg.on {
    background: rgb(var(--p-primary));
    color: rgb(var(--p-on-primary));
    border-radius: 999px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  b {
    font-weight: 600;
  }
  .clear {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 6px 12px;
    border-radius: 999px;
    background: rgb(var(--p-surface-container-high));
    color: rgb(var(--p-on-surface));
    font-size: 12px;
  }
  .list {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    scrollbar-width: none;
  }
  .grp {
    background: rgb(var(--p-surface-container));
    border-radius: 18px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    animation: in 0.4s cubic-bezier(0.38, 1.21, 0.22, 1);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateX(20px);
    }
  }
  .gh {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: rgb(var(--p-on-surface-variant));
  }
  .gi {
    width: 24px;
    height: 24px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    background: rgb(var(--p-secondary-container));
    color: rgb(var(--p-on-secondary-container));
  }
  .cnt {
    padding: 0 7px;
    border-radius: 999px;
    background: rgb(var(--p-surface-container-highest));
    font-size: 11px;
  }
  .x {
    margin-left: auto;
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    border-radius: 999px;
    color: rgb(var(--p-on-surface-variant));
  }
  .x:hover {
    background: rgb(var(--p-on-surface) / 0.1);
  }
  .n {
    font-size: 12.5px;
  }
  .row {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .t {
    font-size: 11px;
    color: rgb(var(--p-on-surface-variant));
  }
  .body {
    color: rgb(var(--p-on-surface-variant));
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: center;
    justify-content: center;
    color: rgb(var(--p-outline));
    font-size: 13px;
  }
</style>
