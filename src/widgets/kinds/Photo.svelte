<script lang="ts">
  // A picture or a slideshow from a folder the user picked. Files are read
  // by Rust and only image types are served.
  import type { KindProps } from "../props";
  import { call, imageUrl, inApp } from "../../lib/api";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, save, variant }: KindProps = $props();
  let files = $state<string[]>([]);
  let idx = $state(0);
  $effect(() => {
    const folder = cfg.folder;
    if (!folder) {
      files = cfg.image ? [cfg.image] : [];
      return;
    }
    call<string[]>("photos_list", { folder, limit: 500 }).then((f) => {
      files = f;
      idx = cfg.shuffle ?? true ? Math.floor(Math.random() * Math.max(1, f.length)) : 0;
    });
  });
  $effect(() => {
    const every = cfg.interval ?? 30;
    if (files.length < 2 || every <= 0) return;
    const t = setInterval(() => {
      if (document.documentElement.dataset.hidden) return;
      idx = cfg.shuffle ?? true ? (idx + 1 + Math.floor(Math.random() * (files.length - 1))) % files.length : (idx + 1) % files.length;
    }, every * 1000);
    return () => clearInterval(t);
  });
  const src = $derived(files[idx] ? (inApp ? imageUrl(files[idx]) : files[idx]) : "");
  async function pick() {
    const folder = await call<string | null>("pick_path", { kind: "folder" });
    if (folder) save({ folder });
  }
  async function pickOne() {
    const image = await call<string | null>("pick_path", { kind: "image" });
    if (image) save({ image, folder: "" });
  }
  const name = $derived(files[idx]?.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") ?? "");
</script>

<div class="ph {variant}" style="--fit:{cfg.fit ?? 'cover'}">
  {#if src}
    <div class="frame">
      {#key src}<img {src} alt="" />{/key}
    </div>
    {#if variant === "polaroid"}<div class="caption">{name}</div>{/if}
    {#if files.length > 1}
      <button class="nav l" data-interactive onclick={() => (idx = (idx - 1 + files.length) % files.length)} aria-label="Previous photo"><Icon name="prev" size={10} /></button>
      <button class="nav r" data-interactive onclick={() => (idx = (idx + 1) % files.length)} aria-label="Next photo"><Icon name="next" size={10} /></button>
    {/if}
  {:else}
    <div class="empty">
      <Icon name="frame" size={30} />
      <span>Show your photos</span>
      <div class="btns">
        <button class="btn" data-interactive onclick={pick}>Choose Folder…</button>
        <button class="btn" data-interactive onclick={pickOne}>One Photo…</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .ph {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
  }
  .frame {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: var(--fit);
    display: block;
    animation: fade 1.2s ease;
  }
  @keyframes fade {
    from {
      opacity: 0;
      transform: scale(1.03);
    }
  }
  .matted .frame {
    inset: 12px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.1), 0 2px 10px rgb(0 0 0 / 0.25);
  }
  .matted {
    background: linear-gradient(160deg, #f4f1ea, #e3ddd1);
  }
  .polaroid {
    background: #fbfaf7;
  }
  .polaroid .frame {
    inset: 10px 10px 36px;
    border-radius: 2px;
  }
  .caption {
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: 8px;
    font-family: "Segoe Print", "Ink Free", var(--font);
    font-size: 13px;
    color: #3a3a3a;
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .nav {
    position: absolute;
    top: 50%;
    margin-top: -13px;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: none;
    background: rgb(0 0 0 / 0.35);
    color: #fff;
    display: grid;
    place-items: center;
    cursor: pointer;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .ph:hover .nav {
    opacity: 1;
  }
  .nav.l {
    left: 8px;
  }
  .nav.r {
    right: 8px;
  }
  .empty {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--text-2);
    font-size: 12.5px;
    padding: 10px;
  }
  .btns {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
