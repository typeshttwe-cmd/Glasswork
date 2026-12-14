<script lang="ts">
  // Caelestia's dashboard drawer: tabs Dashboard / Media / Performance /
  // Weather, sliding down from the top of the frame.
  import { call } from "../../lib/api";
  import { live } from "../../lib/live.svelte";
  import Icon from "../../lib/Icon.svelte";
  import Calendar from "../common/Calendar.svelte";
  import { DAYS, pad, shell } from "../store.svelte";

  const TABS = [
    { id: "dash", label: "Dashboard", icon: "grid" },
    { id: "media", label: "Media", icon: "music" },
    { id: "perf", label: "Performance", icon: "gauge" },
    { id: "weather", label: "Weather", icon: "cloud-sun" },
  ] as const;
  let tab = $state<(typeof TABS)[number]["id"]>("dash");
  const ti = $derived(TABS.findIndex((t) => t.id === tab));

  const media = $derived(live.media);
  const met = $derived(live.metrics);
  const wx = $derived(shell.weather);
  const gb = (b: number) => (b / 1024 ** 3).toFixed(1);
  const rate = (b: number) => (b > 1024 ** 2 ? `${(b / 1024 ** 2).toFixed(1)} MB/s` : `${Math.round(b / 1024)} KB/s`);
  const uptime = $derived.by(() => {
    const s = met?.uptimeSecs ?? 0;
    const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.floor((s % 3600) / 60);
    return d ? `${d}d ${h}h` : `${h}h ${m}m`;
  });
  const fmt = (s: number) => `${Math.floor(s / 60)}:${pad(Math.floor(s % 60))}`;
  // Ring gauge: circumference of r=34.
  const C = 2 * Math.PI * 34;
</script>

<div class="dash">
  <div class="tabs">
    <span class="tab-ind" style="left:{ti * 25}%"></span>
    {#each TABS as t (t.id)}
      <button class:on={tab === t.id} onclick={() => (tab = t.id)}><Icon name={t.icon} size={15} /> {t.label}</button>
    {/each}
  </div>

  {#key tab}
    <div class="page">
      {#if tab === "dash"}
        <div class="g-dash">
          <div class="card user">
            <div class="avatar"><Icon name="user" size={28} /></div>
            <div>
              <b>{DAYS[shell.now.getDay()]}</b>
              <span class="sub">Up {uptime}</span>
            </div>
          </div>
          <div class="card wx-mini">
            {#if wx?.configured}
              <Icon name={wx.icon || "cloud"} size={30} />
              <div><b class="t">{wx.temp}{wx.unit}</b><span class="sub">{wx.desc}</span></div>
            {:else}
              <span class="sub">Set a city in Glasswork → Weather</span>
            {/if}
          </div>
          <div class="card clock">
            <span class="hh">{pad(shell.now.getHours())}</span>
            <span class="dot">•••</span>
            <span class="hh">{pad(shell.now.getMinutes())}</span>
          </div>
          <div class="card cal"><Calendar compact /></div>
          <div class="card mini-media">
            {#if live.art}<img src={live.art} alt="" />{:else}<div class="art-ph"><Icon name="music" size={22} /></div>{/if}
            <div class="mm">
              <b>{media?.title || "Nothing playing"}</b>
              <span class="sub">{media?.artist || ""}</span>
              <div class="ctl">
                <button aria-label="Previous" onclick={() => call("media_command", { action: "previous" })}><Icon name="prev" size={14} /></button>
                <button class="play" aria-label="Play or pause" onclick={() => call("media_command", { action: "toggle" })}><Icon name={media?.playing ? "pause" : "play"} size={16} /></button>
                <button aria-label="Next" onclick={() => call("media_command", { action: "next" })}><Icon name="next" size={14} /></button>
              </div>
            </div>
          </div>
          <div class="card res">
            {#each [["cpu", met?.cpu ?? 0], ["memory", met ? (met.memUsed / met.memTotal) * 100 : 0], ["hdd", met ? (met.diskUsed / Math.max(1, met.diskTotal)) * 100 : 0]] as [ic, v] (ic)}
              <div class="vbar"><div class="fill"><i style="height:{v}%"></i></div><Icon name={String(ic)} size={14} /></div>
            {/each}
          </div>
        </div>
      {:else if tab === "media"}
        <div class="g-media">
          <div class="disc" class:spin={media?.playing}>
            {#if live.art}<img src={live.art} alt="" />{:else}<Icon name="disc" size={64} />{/if}
          </div>
          <div class="minfo">
            <b class="big">{media?.title || "Nothing playing"}</b>
            <span class="sub">{media?.artist || "—"}{media?.album ? ` · ${media.album}` : ""}</span>
            {#if media?.duration}
              <div class="prog"><i style="width:{(media.position / media.duration) * 100}%"></i></div>
              <div class="times"><span>{fmt(media.position)}</span><span>{fmt(media.duration)}</span></div>
            {/if}
            <div class="ctl big">
              <button aria-label="Previous" onclick={() => call("media_command", { action: "previous" })}><Icon name="prev" size={18} /></button>
              <button class="play" aria-label="Play or pause" onclick={() => call("media_command", { action: "toggle" })}><Icon name={media?.playing ? "pause" : "play"} size={22} /></button>
              <button aria-label="Next" onclick={() => call("media_command", { action: "next" })}><Icon name="next" size={18} /></button>
            </div>
            <span class="sub src">{media?.source || ""}</span>
          </div>
        </div>
      {:else if tab === "perf"}
        <div class="g-perf">
          {#each [
            { k: "CPU", v: met?.cpu ?? 0, s: `${Math.round(met?.cpu ?? 0)}%` },
            { k: "GPU", v: met?.gpu ?? 0, s: met?.gpu == null ? "n/a" : `${Math.round(met.gpu)}%` },
            { k: "Memory", v: met ? (met.memUsed / met.memTotal) * 100 : 0, s: met ? `${gb(met.memUsed)} / ${gb(met.memTotal)} GB` : "" },
            { k: "Storage", v: met ? (met.diskUsed / Math.max(1, met.diskTotal)) * 100 : 0, s: met ? `${gb(met.diskUsed)} / ${gb(met.diskTotal)} GB` : "" },
          ] as g (g.k)}
            <div class="gauge">
              <svg viewBox="0 0 80 80" width="96" height="96">
                <circle cx="40" cy="40" r="34" class="track" />
                <circle cx="40" cy="40" r="34" class="val" stroke-dasharray="{(C * Math.min(100, g.v)) / 100} {C}" />
              </svg>
              <b>{g.k}</b>
              <span class="sub">{g.s}</span>
            </div>
          {/each}
          <div class="net">
            <span><Icon name="arrow-down" size={14} /> {rate(met?.netDown ?? 0)}</span>
            <span><Icon name="arrow-up" size={14} /> {rate(met?.netUp ?? 0)}</span>
          </div>
        </div>
      {:else}
        <div class="g-wx">
          {#if wx?.configured}
            <div class="now">
              <Icon name={wx.icon || "cloud"} size={56} />
              <div>
                <b class="t big">{wx.temp}{wx.unit}</b>
                <span class="sub">{wx.desc} · {wx.city}</span>
                <span class="sub">Feels {wx.feels}° · Humidity {wx.humidity}% · Wind {wx.wind} km/h</span>
              </div>
            </div>
            <div class="days">
              {#each (wx.daily ?? []).slice(0, 7) as d (d.date)}
                <div class="day">
                  <span class="sub">{DAYS[new Date(d.date).getDay()].slice(0, 3)}</span>
                  <Icon name={d.icon || "cloud"} size={22} />
                  <b>{d.max}°</b><span class="sub">{d.min}°</span>
                </div>
              {/each}
            </div>
          {:else}
            <span class="sub">Weather needs a city: Glasswork → Weather.</span>
          {/if}
        </div>
      {/if}
    </div>
  {/key}
</div>

<style>
  .dash {
    width: 860px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .tabs {
    position: relative;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border-bottom: 1px solid rgb(var(--p-outline-variant));
  }
  .tabs button {
    padding: 10px 0 12px;
    display: flex;
    gap: 8px;
    align-items: center;
    justify-content: center;
    font-size: 13px;
    color: rgb(var(--p-on-surface-variant));
    transition: color 0.2s;
  }
  .tabs button.on {
    color: rgb(var(--p-primary));
    font-weight: 600;
  }
  .tab-ind {
    position: absolute;
    bottom: -1px;
    width: 25%;
    height: 3px;
    display: flex;
    justify-content: center;
    transition: left 0.5s cubic-bezier(0.38, 1.21, 0.22, 1);
  }
  .tab-ind::after {
    content: "";
    width: 56px;
    border-radius: 3px 3px 0 0;
    background: rgb(var(--p-primary));
  }
  .page {
    animation: fade 0.35s cubic-bezier(0.2, 0, 0, 1);
  }
  @keyframes fade {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  .card {
    background: rgb(var(--p-surface-container));
    border-radius: 18px;
    padding: 14px;
  }
  b {
    font-weight: 600;
    font-size: 14px;
  }
  .big {
    font-size: 22px;
  }
  .sub {
    display: block;
    font-size: 12px;
    color: rgb(var(--p-on-surface-variant));
  }
  .g-dash {
    display: grid;
    grid-template-columns: 200px 120px 1fr 190px;
    grid-template-rows: 82px 150px;
    gap: 10px;
  }
  .user {
    display: flex;
    gap: 12px;
    align-items: center;
  }
  .avatar {
    width: 52px;
    height: 52px;
    border-radius: 999px;
    display: grid;
    place-items: center;
    background: rgb(var(--p-primary-container));
    color: rgb(var(--p-on-primary-container));
  }
  .wx-mini {
    display: flex;
    gap: 10px;
    align-items: center;
    color: rgb(var(--p-tertiary));
  }
  .wx-mini .t {
    font-size: 18px;
    color: rgb(var(--p-on-surface));
  }
  .clock {
    grid-row: span 2;
    grid-column: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: rgb(var(--p-primary));
  }
  .wx-mini {
    grid-column: 2;
    grid-row: 1;
  }
  .clock {
    grid-row: 2;
  }
  .hh {
    font-size: 40px;
    font-weight: 700;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .dot {
    font-size: 10px;
    letter-spacing: 4px;
    color: rgb(var(--p-on-surface-variant));
  }
  .cal {
    grid-column: 3;
    grid-row: span 2;
    --cal-accent: rgb(var(--p-primary));
    --cal-on-accent: rgb(var(--p-on-primary));
    --cal-dim: rgb(var(--p-on-surface-variant));
    --cal-weekend: rgb(var(--p-secondary));
  }
  .mini-media {
    grid-column: 4;
    grid-row: span 2;
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: center;
    text-align: center;
    overflow: hidden;
  }
  .mini-media img,
  .art-ph {
    width: 96px;
    height: 96px;
    border-radius: 999px;
    object-fit: cover;
    background: rgb(var(--p-surface-container-high));
    display: grid;
    place-items: center;
  }
  .mm {
    min-width: 0;
    width: 100%;
  }
  .mm b,
  .mm .sub {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ctl {
    display: flex;
    justify-content: center;
    gap: 6px;
    margin-top: 6px;
  }
  .ctl button {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 999px;
    color: rgb(var(--p-on-surface));
  }
  .ctl button:hover {
    background: rgb(var(--p-on-surface) / 0.08);
  }
  .ctl .play {
    background: rgb(var(--p-primary));
    color: rgb(var(--p-on-primary));
    border-radius: 12px;
    width: 40px;
  }
  .ctl.big button {
    width: 42px;
    height: 42px;
  }
  .ctl.big .play {
    width: 60px;
    border-radius: 16px;
  }
  .res {
    grid-column: 1;
    grid-row: 2;
    display: flex;
    justify-content: space-around;
  }
  .vbar {
    width: 32px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    color: rgb(var(--p-on-surface-variant));
  }
  .vbar .fill {
    flex: 1;
    width: 10px;
    border-radius: 999px;
    background: rgb(var(--p-surface-container-highest));
    position: relative;
    overflow: hidden;
    display: flex;
    align-items: flex-end;
  }
  .vbar .fill i {
    display: block;
    width: 100%;
    border-radius: 999px;
    background: rgb(var(--p-primary));
    transition: height 0.6s cubic-bezier(0.2, 0, 0, 1);
  }
  .g-media {
    display: flex;
    gap: 28px;
    align-items: center;
    padding: 6px 12px 10px;
  }
  .disc {
    width: 190px;
    height: 190px;
    border-radius: 999px;
    overflow: hidden;
    flex: none;
    display: grid;
    place-items: center;
    background: rgb(var(--p-surface-container-high));
    color: rgb(var(--p-primary));
    box-shadow: 0 0 0 8px rgb(var(--p-surface-container));
  }
  .disc img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .disc.spin {
    animation: spin 14s linear infinite;
  }
  @keyframes spin {
    to {
      rotate: 360deg;
    }
  }
  .minfo {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .minfo .ctl {
    justify-content: flex-start;
  }
  .prog {
    height: 6px;
    border-radius: 999px;
    background: rgb(var(--p-surface-container-highest));
    overflow: hidden;
    margin-top: 10px;
  }
  .prog i {
    display: block;
    height: 100%;
    background: rgb(var(--p-primary));
  }
  .times {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: rgb(var(--p-on-surface-variant));
    font-variant-numeric: tabular-nums;
  }
  .g-perf {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
    text-align: center;
  }
  .gauge {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 12px 6px;
    background: rgb(var(--p-surface-container));
    border-radius: 18px;
  }
  .gauge svg {
    rotate: -90deg;
  }
  .track {
    fill: none;
    stroke: rgb(var(--p-surface-container-highest));
    stroke-width: 8;
  }
  .val {
    fill: none;
    stroke: rgb(var(--p-primary));
    stroke-width: 8;
    stroke-linecap: round;
    transition: stroke-dasharray 0.6s cubic-bezier(0.2, 0, 0, 1);
  }
  .net {
    grid-column: span 4;
    display: flex;
    justify-content: center;
    gap: 30px;
    font-size: 13px;
    color: rgb(var(--p-on-surface-variant));
  }
  .net span {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .g-wx {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 4px 8px 8px;
  }
  .now {
    display: flex;
    gap: 18px;
    align-items: center;
    color: rgb(var(--p-tertiary));
  }
  .now .t {
    color: rgb(var(--p-on-surface));
    font-size: 34px;
  }
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 8px;
  }
  .day {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    background: rgb(var(--p-surface-container));
    border-radius: 16px;
    padding: 10px 0;
    color: rgb(var(--p-primary));
  }
  .day b {
    color: rgb(var(--p-on-surface));
  }
</style>
