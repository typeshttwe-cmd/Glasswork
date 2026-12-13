<script lang="ts">
  import { onMount } from "svelte";
  import { call, type Settings } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Preview from "../ui/Preview.svelte";

  let {
    d = $bindable(),
    replaceDraft,
    notify,
    dirty,
  }: { d: Settings; replaceDraft: (s: Settings) => void; notify: (t: string, k?: "ok" | "error" | "info") => void; dirty: boolean } = $props();

  type Theme = { id: string; name: string; description: string; swatch: [string, string] };
  let themes = $state<Theme[]>([]);
  let presets = $state<{ name: string; modified: number }[]>([]);
  let name = $state("");

  const loadPresets = async () => (presets = await call("presets_list"));
  onMount(async () => {
    themes = await call<Theme[]>("themes_list");
    loadPresets();
  });

  async function pickTheme(id: string) {
    replaceDraft(await call<Settings>("theme_preview", { settings: $state.snapshot(d), id }));
  }

  async function savePreset() {
    const n = name.trim();
    if (!n) return;
    try {
      await call("preset_save", { name: n });
      name = "";
      notify(`Saved preset “${n}”`, "ok");
      loadPresets();
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function loadPreset(n: string) {
    try {
      replaceDraft(await call<Settings>("preset_load", { name: n }));
      notify(`Previewing “${n}”. Apply to keep it.`, "info");
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function del(n: string) {
    await call("preset_delete", { name: n });
    loadPresets();
  }

  async function exp() {
    try {
      const p = await call<string | null>("export_settings");
      if (p) notify(`Exported to ${p}`, "ok");
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function imp() {
    try {
      const s = await call<Settings | null>("import_settings");
      if (s) {
        replaceDraft(s);
        notify("Imported configuration. Review it, then Apply.", "info");
      }
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function defaults() {
    replaceDraft(await call<Settings>("default_settings"));
    notify("Default settings loaded as a preview. Apply to keep them.", "info");
  }
</script>

<Preview {d} />

<Group title="Themes" note="A theme sets colors, glass and motion together. It previews here first; Apply to use it.">
  <div class="themes">
    {#each themes as t}
      <button class="theme" class:on={d.appearance.themePreset === t.id} onclick={() => pickTheme(t.id)}>
        <span class="sw" style="background:linear-gradient(135deg, {t.swatch[0]} 0 55%, {t.swatch[1]} 55% 100%)"></span>
        <b>{t.name}</b>
        <small>{t.description}</small>
      </button>
    {/each}
  </div>
</Group>

<Group title="Presets" note={dirty ? "Presets save the applied settings. Apply your changes first to include them." : "A preset is a snapshot of every Glasswork setting, including your dock and widgets."}>
  {#each presets as p}
    <Row label={p.name} desc={`Saved ${new Date(p.modified * 1000).toLocaleString()}`}>
      <button class="btn" onclick={() => loadPreset(p.name)}>Load</button>
      <button class="icon-btn" title="Delete preset" onclick={() => del(p.name)}><Icon name="trash" size={14} /></button>
    </Row>
  {:else}
    <Row label="No presets yet" />
  {/each}
  <Row label="Save current setup as">
    <input class="field" placeholder="Preset name" bind:value={name} onkeydown={(e) => e.key === "Enter" && savePreset()} />
    <button class="btn primary" disabled={!name.trim()} onclick={savePreset}>Save</button>
  </Row>
</Group>

<Group title="Backup">
  <Row label="Export configuration" desc="Save all settings to a JSON file."><button class="btn" onclick={exp}>Export…</button></Row>
  <Row label="Import configuration" desc="Load a file as a preview."><button class="btn" onclick={imp}>Import…</button></Row>
  <Row label="Restore defaults" desc="Loads the default settings as a preview."><button class="btn" onclick={defaults}>Restore…</button></Row>
</Group>

<style>
  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
    padding: 10px;
  }
  .theme {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 10px;
    border: 0;
    border-radius: 12px;
    background: var(--fill);
    color: var(--text);
    text-align: left;
    box-shadow: inset 0 0 0 1px transparent;
    transition: box-shadow 0.15s, background 0.15s;
  }
  .theme:hover {
    background: var(--fill-2);
  }
  .theme.on {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .sw {
    width: 100%;
    height: 54px;
    border-radius: 8px;
    margin-bottom: 4px;
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
  }
  .theme b {
    font-size: 13px;
  }
  .theme small {
    font-size: 11px;
    color: var(--text-2);
    line-height: 1.35;
  }
</style>
