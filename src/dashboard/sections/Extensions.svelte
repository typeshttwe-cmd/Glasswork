<script lang="ts">
  import { onMount } from "svelte";
  import { call, type Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";

  let { d = $bindable(), notify }: { d: Settings; notify: (t: string, k?: "ok" | "error" | "info") => void } = $props();
  let list = $state<any[]>([]);
  let review = $state<any | null>(null);

  async function approve(e: any) {
    try {
      await call("extension_approve", { file: e.file, fingerprint: e.fingerprint });
      review = null;
      notify(`${e.manifest?.name ?? e.file} is allowed`, "ok");
      load();
    } catch (err) {
      notify(String(err), "error");
      load();
    }
  }

  async function revoke(e: any) {
    await call("extension_revoke", { fingerprint: e.fingerprint });
    load();
  }

  async function install() {
    const p = await call<string | null>("pick_path", { kind: "json" });
    if (!p) return;
    try {
      const name = await call<string>("extension_install", { path: p });
      notify(`Installed ${name}. Review it before it can start programs.`, "info");
      load();
    } catch (err) {
      notify(String(err), "error");
    }
  }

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

<Group title="Installed" note="Extensions are JSON files in the extensions folder. They add Spotlight commands and island modules and never load code into Glasswork. An extension that starts programs stays off until you review exactly what it runs and allow it; if the file changes, it needs your approval again.">
  {#each list as e (e.file)}
    <Row
      label={e.manifest ? `${e.manifest.name} ${e.manifest.version ?? ""}` : e.file}
      desc={e.error ? `Error: ${e.error}` : [e.manifest?.description, e.manifest?.author && `by ${e.manifest.author}`, `${e.manifest?.commands?.length ?? 0} commands, ${e.manifest?.islandModules?.length ?? 0} modules`].filter(Boolean).join(" · ")}
    >
      {#if e.needsApproval && e.switchedOn}
        <button class="btn primary" onclick={() => (review = e)}>Review…</button>
      {:else}
        {#if e.programs?.length && !e.needsApproval}
          <button class="btn ghost" title="Stop allowing it to start programs" onclick={() => revoke(e)}>Revoke</button>
        {/if}
        <Toggle value={e.switchedOn && !e.needsApproval} onchange={(v) => (v && e.needsApproval ? (review = e) : toggle(e.file, v))} />
      {/if}
    </Row>
    {#if review?.file === e.file}
      <div class="review">
        <b>{e.manifest?.name} wants to start these programs:</b>
        <ul>
          {#each e.programs as p}<li><code>{p}</code></li>{/each}
        </ul>
        <p>They run with your user account, without a window. Allow them only if you trust where this file came from.</p>
        <div class="btns">
          <button class="btn" onclick={() => (review = null)}>Not Now</button>
          <button class="btn primary" onclick={() => approve(e)}>Allow</button>
        </div>
      </div>
    {/if}
  {:else}
    <Row label="No extensions" desc="An example (example.json.disabled) is placed in the folder on first start." />
  {/each}
  <Row label="Extensions folder">
    <button class="btn" onclick={install}>Install…</button>
    <button class="btn" onclick={load}>Reload</button>
    <button class="btn" onclick={() => call("extensions_open_folder")}>Open Folder</button>
  </Row>
</Group>

<Group title="Writing an extension" note="Island modules run the program on the interval (minimum 5 seconds) with no window, and show the first line of its output. Rename a file to end in .json to load it.">
  <pre>{example}</pre>
</Group>

<style>
  .review {
    margin: 0 14px 12px;
    padding: 12px 14px;
    border-radius: 10px;
    background: rgb(255 159 10 / 0.12);
    box-shadow: inset 0 0 0 0.5px rgb(255 159 10 / 0.4);
    font-size: 12.5px;
  }
  .review ul {
    margin: 8px 0;
    padding-left: 18px;
  }
  .review code {
    font-family: var(--mono);
    font-size: 11.5px;
    user-select: text;
  }
  .review p {
    margin: 0 0 10px;
    color: var(--text-2);
  }
  .btns {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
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
