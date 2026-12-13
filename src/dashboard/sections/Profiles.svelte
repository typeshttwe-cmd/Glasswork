<script lang="ts">
  // Desktop profiles: widgets (with stacks), wallpaper, theme, island, Dock
  // and visualizer together. Switching is instant and saves the profile you
  // leave first.
  import { call, type DesktopProfile } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";

  let { notify }: { notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();
  let templates = $state<DesktopProfile[]>([]);
  let name = $state("");
  let icon = $state("star");
  $effect(() => {
    call<DesktopProfile[]>("profile_templates").then((t) => (templates = t));
  });
  const saved = $derived(live.settings?.profiles ?? []);
  const active = $derived(live.settings?.activeProfile ?? "");
  const ICONS = ["star", "briefcase", "gamepad", "music", "moon", "sun", "leaf", "rocket", "heart", "target"];
  const summary = (p: DesktopProfile) => {
    const n = p.widgets.reduce((a, w) => a + 1 + (w.stack?.length ?? 0), 0);
    return `${n} widget${n === 1 ? "" : "s"} · ${p.appearance.theme} · ${p.visualizer.scene} visualizer · Dock ${p.dock.enabled ? "on" : "off"}`;
  };
  async function apply(p: DesktopProfile, template = false) {
    try {
      await call("profile_apply", { name: p.name, template });
      notify(`Switched to ${p.name}`, "ok");
    } catch (e) {
      notify(String(e), "error");
    }
  }
  async function save() {
    const n = name.trim() || active || "My Desktop";
    await call("profile_save", { name: n, icon });
    notify(`Saved “${n}”`, "ok");
    name = "";
  }
  const del = (p: DesktopProfile) => call("profile_delete", { name: p.name }).then(() => notify(`Deleted “${p.name}”`, "ok"));
  const unsavedTemplates = $derived(templates.filter((t) => !saved.some((s) => s.name === t.name)));
</script>

<Group title="Your profiles" note="A profile remembers widget positions, sizes and stacks, the wallpaper, theme and glass, Dynamic Island and Dock settings, and the visualizer scene. Your taskbar setting is never changed by switching.">
  {#each saved as p (p.name)}
    <div class="prof" class:on={p.name === active}>
      <span class="ic"><Icon name={p.icon || "star"} size={18} /></span>
      <div class="t"><b>{p.name}{p.name === active ? " · Active" : ""}</b><span>{summary(p)}</span></div>
      {#if p.name !== active}<button class="btn primary" onclick={() => apply(p)}>Switch</button>{:else}<button class="btn" onclick={() => call("profile_save", { name: p.name, icon: p.icon })}>Update</button>{/if}
      <button class="icon-btn" title="Delete" onclick={() => del(p)}><Icon name="trash" size={14} /></button>
    </div>
  {:else}
    <Row label="No saved profiles yet" desc="Save the current desktop, or start from one of the ready-made profiles below." />
  {/each}
  <Row label="Save the current desktop" stack>
    <div class="save">
      <input class="field" placeholder={active || "Profile name"} bind:value={name} />
      <div class="icons">
        {#each ICONS as i}<button class:on={icon === i} onclick={() => (icon = i)} aria-label={i}><Icon name={i} size={14} /></button>{/each}
      </div>
      <button class="btn primary" onclick={save}>Save</button>
    </div>
  </Row>
</Group>

{#if unsavedTemplates.length}
  <Group title="Ready-made profiles" note="Trying one keeps your current desktop: it is saved first, so you can switch back.">
    <div class="tpls">
      {#each unsavedTemplates as p (p.name)}
        <button class="tpl" onclick={() => apply(p, true)}>
          <span class="ic big"><Icon name={p.icon} size={22} /></span>
          <b>{p.name}</b>
          <small>{summary(p)}</small>
        </button>
      {/each}
    </div>
  </Group>
{/if}

<style>
  .prof {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border-bottom: 1px solid var(--sep);
  }
  .prof.on .ic {
    background: var(--accent);
    color: #fff;
  }
  .ic {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: var(--fill-2);
    display: grid;
    place-items: center;
    flex: none;
  }
  .ic.big {
    width: 42px;
    height: 42px;
    background: var(--accent);
    color: #fff;
  }
  .t {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .t b {
    font-size: 13px;
  }
  .t span {
    font-size: 11.5px;
    color: var(--text-2);
  }
  .save {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
  }
  .save input {
    width: 180px;
  }
  .icons {
    display: flex;
    gap: 3px;
  }
  .icons button {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: none;
    background: var(--fill);
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .icons button.on {
    background: var(--accent);
    color: #fff;
  }
  .tpls {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 10px;
    padding: 12px;
  }
  .tpl {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    padding: 12px;
    border-radius: 12px;
    border: none;
    background: var(--fill);
    color: var(--text);
    text-align: left;
    font: inherit;
    cursor: pointer;
    transition: transform 0.15s var(--ease);
  }
  .tpl:hover {
    background: var(--fill-2);
    transform: translateY(-1px);
  }
  .tpl b {
    font-size: 13.5px;
  }
  .tpl small {
    font-size: 11px;
    color: var(--text-2);
  }
</style>
