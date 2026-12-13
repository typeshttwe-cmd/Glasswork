<script lang="ts">
  import type { KindProps } from "../props";
  import { weather } from "../shared.svelte";
  import Icon from "../../lib/Icon.svelte";
  import WeatherGate from "./WeatherGate.svelte";
  import { skyFor } from "./sky";
  let { height }: KindProps = $props();
  const wx = $derived(weather.data);
</script>

<div class="tp" style="background:{skyFor(wx?.icon)}">
  <WeatherGate small>
    <div class="top"><span class="city">{wx.city}</span><Icon name={wx.icon} size={18} /></div>
    <div class="t">{wx.temp}°</div>
    {#if height >= 140}<div class="hl">H:{wx.high}° L:{wx.low}°</div>{/if}
  </WeatherGate>
</div>

<style>
  .tp {
    height: 100%;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    color: #fff;
    border-radius: inherit;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12.5px;
    font-weight: 600;
  }
  .city {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .t {
    font-size: 54px;
    font-weight: 300;
    line-height: 1;
    letter-spacing: -0.03em;
  }
  .hl {
    font-size: 12px;
    opacity: 0.85;
  }
</style>
