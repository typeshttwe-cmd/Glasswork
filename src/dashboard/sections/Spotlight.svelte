<script lang="ts">
  import { call, type Settings } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Hotkey from "../ui/Hotkey.svelte";

  let { d = $bindable() }: { d: Settings } = $props();
  const sp = $derived(d.spotlight);

  async function addRoot() {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p && !d.spotlight.fileRoots.includes(p)) d.spotlight.fileRoots.push(p);
  }

  const ENGINES = [
    { label: "DuckDuckGo", url: "https://duckduckgo.com/?q={query}" },
    { label: "Google", url: "https://www.google.com/search?q={query}" },
    { label: "Bing", url: "https://www.bing.com/search?q={query}" },
    { label: "Brave", url: "https://search.brave.com/search?q={query}" },
  ];
</script>

<Group>
  <Row label="Spotlight" desc="Search apps, files, settings and actions; calculate; start timers.">
    <Toggle bind:value={d.spotlight.enabled} />
  </Row>
  <Row label="Keyboard shortcut" desc="Alt+Space is also used by window menus in some apps." disabled={!sp.enabled}>
    <Hotkey bind:value={d.spotlight.hotkey} />
  </Row>
  <Row label="Results shown" disabled={!sp.enabled}>
    <Slider bind:value={d.spotlight.maxResults} min={4} max={20} step={1} format={(v) => `${v}`} />
  </Row>
</Group>

<Group title="Search">
  <Row label="Applications" desc="Everything in Start, including Store apps."><Toggle bind:value={d.spotlight.searchApps} /></Row>
  <Row label="Calculator" desc='Math like "12% of 340" or "2^10", with the result copied on Enter.'>
    <Toggle bind:value={d.spotlight.calculator} />
  </Row>
  <Row label="Unit conversion" desc='Lengths, weights, volumes, temperatures, data sizes, speeds and more: "5 km to mi", "100 f in c".'>
    <Toggle bind:value={d.spotlight.unitConversion} />
  </Row>
  <Row label="System commands" desc="Lock, Sleep, Restart, Shut Down, Sign Out, Empty Recycle Bin and Dark Mode. Restart, Shut Down and Sign Out ask for a second Enter.">
    <Toggle bind:value={d.spotlight.systemCommands} />
  </Row>
  <Row label="Recent files" desc="Shows recently opened files before you type, and finds them by name.">
    <Toggle bind:value={d.spotlight.recentFiles} />
  </Row>
  <Row label="Clipboard history" desc='Type "clip" to see text you copied. Kept in memory only, never saved; text password managers mark as private is skipped.'>
    <Toggle bind:value={d.spotlight.clipboardHistory} />
  </Row>
  {#if d.spotlight.clipboardHistory}
    <Row label="Remember up to"><Slider bind:value={d.spotlight.clipboardLimit} min={5} max={200} step={5} format={(v) => `${v} items`} /></Row>
  {/if}
  <Row label="Files and folders" desc="Glasswork keeps a small name index of the folders below, refreshed every 10 minutes.">
    <Toggle bind:value={d.spotlight.searchFiles} />
  </Row>
  {#if sp.searchFiles}
    {#each sp.fileRoots as r, i}
      <Row label={r}>
        <button class="icon-btn" title="Remove" onclick={() => d.spotlight.fileRoots.splice(i, 1)}><Icon name="minus" size={14} /></button>
      </Row>
    {/each}
    <Row label="Add a folder to index">
      <button class="btn" onclick={addRoot}>Choose…</button>
    </Row>
  {/if}
</Group>

<Group title="Web search" note="Use {'{query}'} where the search text goes.">
  <Row label="Search engine" stack>
    <div class="engines">
      {#each ENGINES as e}
        <button class="btn" class:primary={sp.webSearchUrl === e.url} onclick={() => (d.spotlight.webSearchUrl = e.url)}>{e.label}</button>
      {/each}
    </div>
    <input class="field" bind:value={d.spotlight.webSearchUrl} />
  </Row>
</Group>

<Group
  title="Custom commands"
  note={'Type the keyword, then text: "gh glasswork" opens the target with {query} replaced. Targets can be URLs, programs, folders or files. Extensions can add more commands.'}
>
  {#each sp.commands as c, i}
    <div class="cmd">
      <input class="field kw" placeholder="keyword" bind:value={c.keyword} />
      <input class="field" placeholder="Title" bind:value={c.title} />
      <input class="field grow" placeholder="https://github.com/search?q={'{query}'}" bind:value={c.target} />
      <button class="icon-btn" title="Remove" onclick={() => d.spotlight.commands.splice(i, 1)}><Icon name="minus" size={14} /></button>
    </div>
  {/each}
  <Row label="Add a command">
    <button class="btn" onclick={() => d.spotlight.commands.push({ keyword: "", title: "", target: "", args: "" })}>Add</button>
  </Row>
</Group>

<style>
  .engines {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .cmd {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 8px 12px;
    border-bottom: 1px solid var(--sep);
  }
  .kw {
    width: 90px;
  }
  .cmd .field:not(.kw):not(.grow) {
    width: 150px;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
</style>
