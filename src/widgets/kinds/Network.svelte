<script lang="ts">
  import { live } from "../../lib/live.svelte";
  import { rate } from "../../lib/format";
  import { history, sparkPath } from "../history.svelte";
  import Icon from "../../lib/Icon.svelte";

  let { cfg, width, height }: { cfg: any; width: number; height: number } = $props();
  const m = $derived(live.metrics);
  const peak = $derived(Math.max(64 * 1024, ...history.down, ...history.up) * 1.15);
  const graph = $derived((cfg.graph ?? true) && height >= 140);
  const gw = $derived(width - 28);
  const gh = $derived(Math.max(30, height - 112));
</script>

<div class="net">
  <div class="head">
    <span class="wlabel">Network</span>
    <span class="kind tertiary">
      <Icon name={m?.netKind === "wifi" ? "wifi" : m?.netKind === "" ? "wifi-off" : "globe"} size={12} />
      {m?.netKind === "wifi" ? "Wi-Fi" : m?.netKind === "ethernet" ? "Ethernet" : m ? "Offline" : ""}
    </span>
  </div>
  <div class="rates">
    <div>
      <span class="arrow down"><Icon name="arrow-down" size={12} stroke={2.4} /></span>
      <span class="v tabular">{m ? rate(m.netDown) : "—"}</span>
    </div>
    <div>
      <span class="arrow up"><Icon name="arrow-up" size={12} stroke={2.4} /></span>
      <span class="v tabular">{m ? rate(m.netUp) : "—"}</span>
    </div>
  </div>
  {#if graph}
    <svg width={gw} height={gh} viewBox="0 0 {gw} {gh}" preserveAspectRatio="none">
      <path d={sparkPath(history.down, gw, gh, peak, true)} fill="#0a84ff" fill-opacity="0.18" />
      <path d={sparkPath(history.down, gw, gh, peak)} stroke="#0a84ff" stroke-width="1.6" fill="none" />
      <path d={sparkPath(history.up, gw, gh, peak)} stroke="#ff375f" stroke-width="1.6" fill="none" />
    </svg>
  {/if}
</div>

<style>
  .net {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px 14px;
    gap: 8px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .kind {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
  }
  .rates {
    display: flex;
    gap: 18px;
    flex-wrap: wrap;
  }
  .rates div {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .arrow {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    color: #fff;
  }
  .down {
    background: #0a84ff;
  }
  .up {
    background: #ff375f;
  }
  .v {
    font-size: 17px;
    font-weight: 600;
  }
  svg {
    margin-top: auto;
  }
</style>
