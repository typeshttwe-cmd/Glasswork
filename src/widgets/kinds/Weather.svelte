<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";

  let { width, height }: { width: number; height: number } = $props();
  let wx = $state<any>(null);
  let error = $state("");

  async function load(force = false) {
    try {
      wx = await call<any>("weather_get", { force });
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  // Reload when the location or unit changes.
  const key = $derived(live.settings ? `${live.settings.weather.latitude},${live.settings.weather.longitude},${live.settings.weather.fahrenheit}` : "");
  $effect(() => {
    void key;
    load();
  });

  onMount(() => {
    const t = setInterval(() => load(), 15 * 60 * 1000);
    const r = () => load(true);
    window.addEventListener("weather-refresh", r);
    return () => {
      clearInterval(t);
      window.removeEventListener("weather-refresh", r);
    };
  });

  const wide = $derived(width >= 300);
  const tall = $derived(height >= 300);
  const dayName = (d: string) => new Date(d + "T12:00").toLocaleDateString(undefined, { weekday: "short" });
  // Sky gradient behind the card follows the conditions.
  const sky = $derived.by(() => {
    const i = wx?.icon ?? "";
    if (i.includes("moon")) return "linear-gradient(160deg, rgb(30 40 90 / .55), rgb(10 14 40 / .35))";
    if (i === "sun") return "linear-gradient(160deg, rgb(60 140 240 / .5), rgb(40 110 220 / .25))";
    if (i.includes("rain") || i.includes("storm") || i.includes("drizzle")) return "linear-gradient(160deg, rgb(70 90 120 / .5), rgb(40 50 70 / .3))";
    if (i.includes("snow") || i.includes("sleet")) return "linear-gradient(160deg, rgb(150 170 200 / .45), rgb(110 130 160 / .25))";
    return "linear-gradient(160deg, rgb(90 130 190 / .45), rgb(60 90 140 / .25))";
  });
</script>

<div class="wx" style="background:{sky}">
  {#if error}
    <div class="empty"><Icon name="cloud" size={28} /><span>Weather unavailable</span><small>{error}</small></div>
  {:else if !wx}
    <div class="empty"><span class="tertiary">Loading…</span></div>
  {:else if !wx.configured}
    <div class="empty">
      <Icon name="cloud-sun" size={30} />
      <span>Choose a city</span>
      <button class="btn" data-interactive onclick={() => call("open_panel", { name: "dashboard", section: "widgets" })}>Set Location</button>
    </div>
  {:else}
    <div class="top">
      <div>
        <div class="city">{wx.city}</div>
        <div class="temp">{wx.temp}°</div>
      </div>
      <div class="cond">
        <Icon name={wx.icon} size={wide ? 30 : 24} />
        <div class="desc">{wx.desc}</div>
        <div class="hl">H:{wx.high}° L:{wx.low}°</div>
      </div>
    </div>
    {#if wide && height >= 150}
      <div class="hours">
        {#each wx.hourly.slice(0, Math.floor((width - 24) / 50)) as h, i}
          <div class="h">
            <span class="t">{i === 0 ? "Now" : h.time.replace(/:00$/, "")}</span>
            <Icon name={h.icon} size={18} />
            <span class="v">{h.temp}°</span>
          </div>
        {/each}
      </div>
    {/if}
    {#if tall}
      <div class="days">
        {#each wx.daily as d, i}
          <div class="d">
            <span class="n">{i === 0 ? "Today" : dayName(d.date)}</span>
            <Icon name={d.icon} size={17} />
            <span class="lo">{d.min}°</span>
            <span class="bar"></span>
            <span class="hi">{d.max}°</span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .wx {
    display: flex;
    flex-direction: column;
    gap: 10px;
    height: 100%;
    padding: 14px 16px;
    color: #fff;
    text-shadow: 0 1px 2px rgb(0 0 0 / 0.18);
  }
  .top {
    display: flex;
    justify-content: space-between;
  }
  .city {
    font-weight: 600;
    font-size: 14px;
  }
  .temp {
    font-size: 44px;
    font-weight: 300;
    line-height: 1.05;
    letter-spacing: -0.02em;
  }
  .cond {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 3px;
    font-size: 12px;
    font-weight: 500;
    text-align: right;
  }
  .desc {
    margin-top: 4px;
  }
  .hours {
    display: flex;
    justify-content: space-between;
    margin-top: auto;
  }
  .h {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    font-weight: 500;
    width: 42px;
  }
  .t {
    opacity: 0.8;
  }
  .days {
    display: flex;
    flex-direction: column;
    gap: 6px;
    border-top: 1px solid rgb(255 255 255 / 0.2);
    padding-top: 8px;
  }
  .d {
    display: grid;
    grid-template-columns: 52px 24px 30px 1fr 30px;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 500;
  }
  .lo {
    opacity: 0.7;
    text-align: right;
  }
  .bar {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(90deg, #5ac8fa, #ffd60a, #ff9f0a);
    opacity: 0.85;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 100%;
    font-weight: 600;
    text-align: center;
  }
  .empty small {
    font-weight: 400;
    opacity: 0.7;
    font-size: 11px;
  }
</style>
