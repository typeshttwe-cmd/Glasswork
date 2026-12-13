<script lang="ts">
  import { onMount } from "svelte";
  import { call, type Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";

  let { d = $bindable(), notify }: { d: Settings; notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();
  let list = $state<any[]>([]);

  const load = async () => (list = await call<any[]>("extensions_list"));
  onMount(load);

  async function toggle(file: string, enabled: boolean) {
    try {
      await call("extension_toggle", { file, enabled });
      load();
    } catch (e) {
      notify(String(e), "error");
    }
  }

  const example = `{
  "name": "My commands",
  "version": "1.0",
  "commands": [
    { "keyword": "gh", "title": "Search GitHub",
      "target": "https://github.com/search?q={query}" }
  ],
  "islandModules": [
    { "id": "ip", "title": "Public IP", "glyph": "globe",
      "program": "curl.exe", "args": "-s https://ifconfig.me",
      "intervalSecs": 600 }
  ]
}`;
</script>

<Group title="Installed" note="Extensions are JSON files in the extensions folder. They add Spotlight commands and island modules; they cannot run code inside Glasswork.">
  {#each list as e (e.file)}
    <Row
      label={e.manifest ? `${e.manifest.name} ${e.manifest.version ?? ""}` : e.file}
      desc={e.error ? `Error: ${e.error}` : [e.manifest?.description, e.manifest?.author && `by ${e.manifest.author}`, `${e.manifest?.commands?.length ?? 0} commands, ${e.manifest?.islandModules?.length ?? 0} modules`].filter(Boolean).join(" · ")}
    >
      <Toggle value={e.enabled} onchange={(v) => toggle(e.file, v)} />
    </Row>
  {:else}
    <Row label="No extensions" desc="An example (example.json.disabled) is placed in the folder on first start." />
  {/each}
  <Row label="Extensions folder">
    <button class="btn" onclick={load}>Reload</button>
    <button class="btn" onclick={() => call("extensions_open_folder")}>Open Folder</button>
  </Row>
</Group>

<Group title="Writing an extension" note="Island modules run the program on the interval (minimum 5 seconds) with no window, and show the first line of its output. Rename a file to end in .json to load it.">
  <pre>{example}</pre>
</Group>

<style>
  pre {
    margin: 0;
    padding: 12px 14px;
    font-family: var(--mono);
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--text-2);
    user-select: text;
    overflow-x: auto;
  }
</style>
