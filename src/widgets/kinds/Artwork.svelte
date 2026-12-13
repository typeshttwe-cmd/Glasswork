<script lang="ts">
  import type { KindProps } from "../props";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  let { cfg, height }: KindProps = $props();
  const m = $derived(live.media);
</script>

<div class="aw">
  {#if live.art}
    {#key live.art}<img src={live.art} alt="" />{/key}
  {:else}
    <div class="ph"><Icon name="disc" size={36} /><span>{m ? "No artwork" : "Nothing playing"}</span></div>
  {/if}
  {#if (cfg.caption ?? true) && m && height >= 130}
    <div class="cap"><b>{m.title}</b><span>{m.artist}</span></div>
  {/if}
</div>

<style>
  .aw {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    animation: in 0.6s ease;
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: scale(1.04);
    }
  }
  .ph {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: var(--text-3);
    font-size: 12px;
  }
  .cap {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 26px 12px 10px;
    background: linear-gradient(transparent, rgb(0 0 0 / 0.65));
    color: #fff;
    display: flex;
    flex-direction: column;
    font-size: 11.5px;
  }
  .cap b {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cap span {
    opacity: 0.8;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
