<script lang="ts">
  // A user-defined widget: a title, optional text, and shortcut tiles that
  // open apps, folders, files or URLs. Edited in the dashboard.
  import { call, iconUrl } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";

  type Link = { label: string; target: string };
  let { cfg }: { cfg: any } = $props();
  const links = $derived<Link[]>(cfg.links ?? []);
  const isUrl = (t: string) => /^https?:\/\//i.test(t);
</script>

<div class="custom">
  <span class="wlabel">{cfg.title || "Shortcuts"}</span>
  {#if cfg.text}<p class="text">{cfg.text}</p>{/if}
  {#if links.length}
    <div class="tiles">
      {#each links as l}
        <button class="tile" title={l.target} onclick={() => call("open_target", { target: l.target })}>
          {#if isUrl(l.target)}
            <span class="glyph"><Icon name="globe" size={20} /></span>
          {:else}
            <img src={iconUrl(l.target, 64)} alt="" />
          {/if}
          <span class="l">{l.label}</span>
        </button>
      {/each}
    </div>
  {:else if !cfg.text}
    <button class="btn setup" onclick={() => call("open_panel", { name: "dashboard", section: "widgets" })}>
      Add shortcuts…
    </button>
  {/if}
</div>

<style>
  .custom {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: 100%;
    padding: 12px 14px;
  }
  .text {
    margin: 0;
    font-size: 13px;
    line-height: 1.4;
    white-space: pre-wrap;
    overflow: hidden;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(62px, 1fr));
    gap: 6px;
    overflow: hidden;
  }
  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px 2px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font: inherit;
  }
  .tile:hover {
    background: var(--fill);
  }
  .tile img,
  .glyph {
    width: 36px;
    height: 36px;
  }
  .glyph {
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: var(--accent);
    color: #fff;
  }
  .l {
    font-size: 11px;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .setup {
    margin: auto;
  }
</style>
