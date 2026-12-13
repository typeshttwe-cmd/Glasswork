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

  type ThemeFile = { file: string; theme: { name: string; description: string; author: string; swatch: string[] } };
  let files = $state<ThemeFile[]>([]);
  let exportName = $state("");

  const loadPresets = async () => (presets = await call("presets_list"));
  const loadFiles = async () => (files = (await call<ThemeFile[]>("theme_files")) ?? []);
  onMount(async () => {
    themes = await call<Theme[]>("themes_list");
    loadPresets();
    loadFiles();
  });

  async function pickFile(file: string) {
    try {
      replaceDraft(await call<Settings>("theme_file_preview", { settings: $state.snapshot(d), file }));
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function installFile() {
    try {
      const n = await call<string | null>("theme_file_install");
      if (n) {
        notify(`Installed ${n}`, "ok");
        loadFiles();
      }
    } catch (e) {
      notify(String(e), "error");
    }
  }

  async function exportTheme() {
    try {
      const p = await call<string | null>("theme_export", { settings: $state.snapshot(d), name: exportName });
      if (p) notify(`Theme saved to ${p}`, "ok");
    } catch (e) {
      notify(String(e), "error");
    }
  }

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

<Group title="Community themes" note="Theme files only change how things look: colors, glass, the Dock's style and the island's style. They can never change your Dock items, widgets, shortcuts or commands.">
  {#if files.length}
    <div class="themes">
      {#each files as f (f.file)}
        <div class="tf">
          <button class="theme" onclick={() => pickFile(f.file)}>
            <span class="sw" style="background: linear-gradient(135deg, {f.theme.swatch?.[0] ?? '#333'} 50%, {f.theme.swatch?.[1] ?? '#0a84ff'} 50%)"></span>
            <b>{f.theme.name}</b>
            <small>{f.theme.description || (f.theme.author ? `by ${f.theme.author}` : f.file)}</small>
          </button>
          <button class="icon-btn del" title="Delete theme file" onclick={async () => { await call("theme_file_delete", { file: f.file }); loadFiles(); }}><Icon name="trash" size={12} /></button>
        </div>
      {/each}
    </div>
  {/if}
  <Row label="Install a theme file" desc="A .json theme someone shared, or one you exported.">
    <button class="btn" onclick={installFile}>Install…</button>
  </Row>
  <Row label="Share the current look" desc="Saves the colors, glass and styles shown in the preview as a theme file.">
    <input class="field" placeholder="Theme name" bind:value={exportName} style="width:150px" />
    <button class="btn" onclick={exportTheme}>Export…</button>
  </Row>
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
  .tf {
    position: relative;
    display: grid;
  }
  .tf .del {
    position: absolute;
    top: 6px;
    right: 6px;
    width: 24px;
    height: 24px;
    opacity: 0;
  }
  .tf:hover .del {
    opacity: 1;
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
