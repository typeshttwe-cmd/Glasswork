<script lang="ts">
  // A miniature desktop drawn from the draft settings, so changes can be
  // judged before they are applied to the real overlays.
  import { iconUrl, inApp, wallpaperUrl, type Settings } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";

  let { d, focus = "all", height = 230 }: { d: Settings; focus?: "all" | "island" | "dock" | "glass"; height?: number } = $props();

  const S = 0.5; // preview scale
  const dock = $derived(d.dock);
  const icon = $derived(Math.round(dock.iconSize * S));
  const items = $derived(dock.items.slice(0, 9));
  const side = $derived(dock.position !== "bottom");
  const blur = $derived(d.performance.lowPower || d.appearance.blur === "off" ? 0 : d.appearance.blur === "light" ? 10 : 22);
  const dockBg = $derived.by(() => {
    const o = dock.opacity;
    const dark = live.dark;
    switch (dock.theme) {
      case "dark": return `rgb(28 28 30 / ${0.3 + o * 0.6})`;
      case "light": return `rgb(245 245 247 / ${0.3 + o * 0.6})`;
      case "clear": return `rgb(${dark ? "0 0 0" : "255 255 255"} / ${0.02 + o * 0.25})`;
      case "graphite": return `rgb(58 58 60 / ${0.35 + o * 0.55})`;
      default: return `rgb(${dark ? "38 38 43" : "242 243 247"} / ${0.1 + o * 0.55})`;
    }
  });
  let hover = $state(-1);
  const scale = (i: number) => {
    if (!dock.magnification || hover < 0) return 1;
    const dist = Math.abs(i - hover);
    return 1 + (dock.magnifyScale - 1) * Math.max(0, Math.cos(Math.min(dist / 2.2, 1) * (Math.PI / 2)));
  };
</script>

<div class="scene" style="height:{height}px; --b:{blur}px">
  {#if inApp}
    <img class="wall" src={wallpaperUrl(1)} alt="" />
  {:else}
    <div class="wall fake"></div>
  {/if}

  {#if d.island.enabled && focus !== "dock"}
    <div
      class="island"
      class:glass-style={d.island.style === "glass"}
      style="width:{d.island.width * S}px; top:{6 + d.island.offsetY * S}px"
    >
      <span class="dot"></span>
      {#if d.island.showMedia}<span class="eq"><i></i><i></i><i></i></span>{/if}
    </div>
  {/if}

  {#if focus === "all" || focus === "glass"}
    <div class="card glass" style="--radius:{d.appearance.cornerRadius * S + 4}px">
      <div class="ct">
        <span class="t1">{new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })}</span>
        <span class="t2">Liquid Glass</span>
        <span class="acc" style="background:var(--accent)"></span>
      </div>
    </div>
  {/if}

  {#if dock.enabled && focus !== "island"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="dock {dock.position}"
      style="background:{dockBg}; border-radius:{Math.min(icon * 0.5, d.appearance.cornerRadius * S + 6)}px; --icon:{icon}px; --m:{dock.margin * S}px"
      onmouseleave={() => (hover = -1)}
    >
      {#each items as it, i}
        {#if it.type === "separator"}
          <span class="sep"></span>
        {:else}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span class="ic" style="--s:{scale(i)}" onmouseenter={() => (hover = i)}>
            {#if it.type === "launcher"}
              <span class="launch"><Icon name="launcher" size={icon * 0.5} /></span>
            {:else}
              <img
                src={it.customIcon ? iconUrl(it.customIcon, 64) : iconUrl(it.type === "trash" ? "::{645FF040-5081-101B-9F08-00AA002F954E}" : (it.target ?? it.path ?? ""), 64)}
                alt=""
              />
            {/if}
            {#if dock.showIndicators && i % 3 === 1}<span class="run"></span>{/if}
          </span>
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .scene {
    position: relative;
    overflow: hidden;
    border-radius: 12px;
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
    margin-bottom: 20px;
    isolation: isolate;
  }
  .wall {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    z-index: -1;
  }
  .fake {
    background:
      radial-gradient(400px 200px at 20% 10%, #ff9a6b 0%, transparent 60%),
      radial-gradient(400px 260px at 85% 30%, #7a5cff 0%, transparent 60%),
      radial-gradient(500px 300px at 50% 100%, #1fb6ff 0%, transparent 55%),
      #1b1440;
  }
  .island {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
    height: 17px;
    border-radius: 10px;
    background: #000;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 7px;
    transition: width 0.4s var(--spring);
    box-shadow: 0 4px 12px rgb(0 0 0 / 0.3);
  }
  .island.glass-style {
    background: rgb(20 20 24 / 0.55);
    backdrop-filter: blur(var(--b)) saturate(1.6);
    box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.25);
  }
  .dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: #1c1c1e;
    box-shadow: inset 0 0 0 1px #2c2c30;
  }
  .eq {
    display: flex;
    gap: 1.5px;
    align-items: flex-end;
    height: 8px;
  }
  .eq i {
    width: 2px;
    background: #30d158;
    border-radius: 1px;
    animation: eq calc(0.9s * var(--speed)) ease-in-out infinite alternate;
  }
  .eq i:nth-child(2) {
    animation-delay: -0.3s;
  }
  .eq i:nth-child(3) {
    animation-delay: -0.6s;
  }
  @keyframes eq {
    from {
      height: 2px;
    }
    to {
      height: 8px;
    }
  }
  .card {
    position: absolute;
    left: 18px;
    top: 40px;
    width: 130px;
    height: 84px;
    backdrop-filter: blur(var(--b)) saturate(1.7);
  }
  .ct {
    position: relative;
    z-index: 3;
    display: flex;
    flex-direction: column;
    padding: 10px 12px;
    gap: 2px;
  }
  .t1 {
    font-size: 22px;
    font-weight: 300;
  }
  .t2 {
    font-size: 10px;
    color: var(--text-2);
  }
  .acc {
    margin-top: 6px;
    width: 40px;
    height: 4px;
    border-radius: 2px;
  }
  .dock {
    position: absolute;
    display: flex;
    align-items: flex-end;
    gap: 3px;
    padding: 4px;
    backdrop-filter: blur(var(--b)) saturate(1.7);
    box-shadow:
      inset 0 0 0 0.5px rgb(255 255 255 / 0.28),
      0 8px 24px -6px rgb(0 0 0 / 0.4);
  }
  .dock.bottom {
    left: 50%;
    bottom: calc(var(--m) + 4px);
    transform: translateX(-50%);
  }
  .dock.left,
  .dock.right {
    top: 50%;
    transform: translateY(-50%);
    flex-direction: column;
    align-items: flex-start;
  }
  .dock.left {
    left: calc(var(--m) + 4px);
  }
  .dock.right {
    right: calc(var(--m) + 4px);
    align-items: flex-end;
  }
  .ic {
    position: relative;
    width: calc(var(--icon) * var(--s));
    height: calc(var(--icon) * var(--s));
    transition:
      width 0.18s var(--ease),
      height 0.18s var(--ease);
  }
  .ic img,
  .launch {
    width: 100%;
    height: 100%;
  }
  .launch {
    display: grid;
    place-items: center;
    border-radius: 24%;
    background: linear-gradient(#5e5ce6, #0a84ff);
    color: #fff;
  }
  .run {
    position: absolute;
    left: 50%;
    bottom: -3px;
    width: 3px;
    height: 3px;
    margin-left: -1.5px;
    border-radius: 50%;
    background: var(--text);
  }
  .sep {
    align-self: stretch;
    width: 1px;
    margin: 2px 2px;
    background: rgb(255 255 255 / 0.25);
  }
  .left .sep,
  .right .sep {
    width: auto;
    height: 1px;
    align-self: stretch;
  }
</style>
