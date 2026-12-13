<script lang="ts">
  // Notification Center: today's date, Focus, what Glasswork noticed
  // (grouped by source, newest first), and a few glanceable widgets.
  // Windows does not let an unpackaged app read other apps' toasts, so
  // the history is Glasswork's own activity; the footer says so.
  import { onMount } from "svelte";
  import { call, on, type Notice } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import Icon from "../lib/Icon.svelte";

  const nc = $derived(live.effective?.notifications);
  let notices = $state<Notice[]>([]);
  let focus = $state(false);
  let wx = $state<any>(null);
  let now = $state(new Date());
  let month = $state(new Date());
  let collapsed = $state<Record<string, boolean>>({});
  let shown = $state(false);

  const groups = $derived.by(() => {
    if (!nc?.groupBySource) return [{ source: "", items: notices }];
    const m = new Map<string, Notice[]>();
    for (const n of notices) {
      if (!m.has(n.source)) m.set(n.source, []);
      m.get(n.source)!.push(n);
    }
    return [...m.entries()].map(([source, items]) => ({ source, items }));
  });

  function ago(at: number): string {
    const s = Math.max(0, (now.getTime() - at) / 1000);
    if (s < 60) return "now";
    if (s < 3600) return `${Math.floor(s / 60)}m ago`;
    if (s < 86400) return `${Math.floor(s / 3600)}h ago`;
    return new Date(at).toLocaleDateString(undefined, { day: "numeric", month: "short" });
  }

  // Month grid starting on the locale's first weekday (Monday for most).
  const firstDay = (() => {
    try {
      // @ts-ignore: getWeekInfo is not in every lib.d.ts yet.
      const wi = new Intl.Locale(navigator.language).getWeekInfo?.() ?? new Intl.Locale(navigator.language).weekInfo;
      return wi?.firstDay === 7 ? 0 : (wi?.firstDay ?? 1);
    } catch {
      return 1;
    }
  })();
  const weekdays = $derived(
    Array.from({ length: 7 }, (_, i) => new Date(2024, 0, 7 + ((i + firstDay) % 7)).toLocaleDateString(undefined, { weekday: "narrow" })),
  );
  const days = $derived.by(() => {
    const y = month.getFullYear();
    const m = month.getMonth();
    const start = (new Date(y, m, 1).getDay() - firstDay + 7) % 7;
    const n = new Date(y, m + 1, 0).getDate();
    const out: (number | null)[] = Array(start).fill(null);
    for (let d = 1; d <= n; d++) out.push(d);
    while (out.length % 7) out.push(null);
    return out;
  });
  const isToday = (d: number | null) =>
    d !== null && d === now.getDate() && month.getMonth() === now.getMonth() && month.getFullYear() === now.getFullYear();

  const media = $derived(live.media);

  async function refresh() {
    notices = await call<Notice[]>("notices_list");
    focus = await call<boolean>("focus_get");
    now = new Date();
    month = new Date();
    if (nc?.showWeather) call<any>("weather_get", {}).then((w) => (wx = w)).catch(() => (wx = null));
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") call("hide_panel");
  }

  onMount(() => {
    refresh().then(() => requestAnimationFrame(() => (shown = true)));
    on("notifications-open", () => {
      shown = false;
      refresh().then(() => requestAnimationFrame(() => (shown = true)));
    });
    on<Notice>("notice-added", (n) => (notices = [n, ...notices]));
    on<Notice[]>("notices", (l) => (notices = l));
    on<boolean>("focus", (v) => (focus = v));
    const t = setInterval(() => (now = new Date()), 30000);
    return () => clearInterval(t);
  });
</script>

<svelte:window onkeydown={key} />

<div class="panel nc" class:shown>
  <header>
    <div>
      <div class="day">{now.toLocaleDateString(undefined, { weekday: "long" })}</div>
      <div class="date">{now.toLocaleDateString(undefined, { day: "numeric", month: "long" })}</div>
    </div>
    <button class="focus" class:on={focus} onclick={() => call("focus_set", { on: !focus })} title="Focus keeps the island quiet">
      <Icon name="moon" size={15} />
      <span>Focus</span>
    </button>
  </header>

  <div class="body scroll">
    {#if nc?.showMedia && media}
      <section class="card media">
        <div class="art">
          {#if live.art}<img src={live.art} alt="" />{:else}<Icon name="music" size={22} />{/if}
        </div>
        <div class="meta">
          <div class="t">{media.title}</div>
          <div class="a">{media.artist}</div>
        </div>
        <div class="ctl">
          <button class="icon-btn" disabled={!media.canPrevious} onclick={() => call("media_command", { action: "previous" })}><Icon name="prev" size={15} /></button>
          <button class="icon-btn" onclick={() => call("media_command", { action: "toggle" })}><Icon name={media.playing ? "pause" : "play"} size={17} /></button>
          <button class="icon-btn" disabled={!media.canNext} onclick={() => call("media_command", { action: "next" })}><Icon name="next" size={15} /></button>
        </div>
      </section>
    {/if}

    <div class="list-head">
      <span>Notifications</span>
      {#if notices.length}
        <button class="clear" onclick={() => call("notices_dismiss", {})}>Clear All</button>
      {/if}
    </div>

    {#if !notices.length}
      <div class="none">
        <Icon name="bell" size={22} />
        <span>No notifications</span>
      </div>
    {/if}

    {#each groups as g (g.source)}
      <section class="group">
        {#if g.source}
          <div class="g-head">
            <button class="g-name" onclick={() => (collapsed[g.source] = !collapsed[g.source])}>
              {g.source}
              {#if g.items.length > 1}<span class="count">{g.items.length}</span>{/if}
            </button>
            <button class="x" title="Clear {g.source}" onclick={() => call("notices_dismiss", { source: g.source })}><Icon name="close" size={11} /></button>
          </div>
        {/if}
        {#each collapsed[g.source] ? g.items.slice(0, 1) : g.items as n (n.id)}
          <div class="card note">
            <div class="ic"><Icon name={n.icon} size={16} /></div>
            <div class="txt">
              <div class="row1"><span class="tt">{n.title}</span><span class="when">{ago(n.at)}</span></div>
              {#if n.body}<div class="bd">{n.body}</div>{/if}
            </div>
            <button class="x" title="Dismiss" onclick={() => call("notices_dismiss", { id: n.id })}><Icon name="close" size={10} /></button>
          </div>
        {/each}
      </section>
    {/each}

    {#if nc?.showCalendar}
      <section class="card cal">
        <div class="cal-head">
          <span>{month.toLocaleDateString(undefined, { month: "long", year: "numeric" })}</span>
          <div>
            <button class="icon-btn" aria-label="Previous month" onclick={() => (month = new Date(month.getFullYear(), month.getMonth() - 1, 1))}>‹</button>
            <button class="icon-btn" aria-label="Next month" onclick={() => (month = new Date(month.getFullYear(), month.getMonth() + 1, 1))}>›</button>
          </div>
        </div>
        <div class="cal-grid">
          {#each weekdays as w, i (i)}<span class="wd">{w}</span>{/each}
          {#each days as d, i (i)}<span class:today={isToday(d)}>{d ?? ""}</span>{/each}
        </div>
      </section>
    {/if}

    {#if nc?.showWeather && wx?.configured}
      <section class="card weather">
        <Icon name={wx.icon} size={26} />
        <div>
          <div class="t">{wx.city}</div>
          <div class="a">{wx.desc} · H:{wx.high}° L:{wx.low}°</div>
        </div>
        <div class="temp">{wx.temp}°</div>
      </section>
    {/if}
  </div>

  <footer>Shows what Glasswork sees: music, timers, downloads, power and extensions.</footer>
</div>

<style>
  .nc {
    display: flex;
    flex-direction: column;
    border-radius: 18px;
    opacity: 0;
    transform: translateX(16px);
    transition:
      opacity calc(0.2s * var(--speed)) var(--ease),
      transform calc(0.3s * var(--speed)) var(--ease-out);
  }
  .nc.shown {
    opacity: 1;
    transform: none;
  }
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    padding: 18px 18px 10px;
  }
  .day {
    font-size: 13px;
    color: var(--text-2);
    font-weight: 550;
  }
  .date {
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .focus {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 12px;
    border: 0;
    border-radius: 15px;
    background: var(--fill-2);
    font-weight: 550;
  }
  .focus.on {
    background: #5e5ce6;
    color: #fff;
  }
  .body {
    flex: 1;
    padding: 4px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .card {
    border-radius: 14px;
    background: var(--fill);
    box-shadow: inset 0 0 0 0.5px var(--stroke);
    padding: 10px 12px;
  }
  .media {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .art {
    width: 42px;
    height: 42px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 8px;
    overflow: hidden;
    background: var(--fill-2);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .meta {
    flex: 1;
    min-width: 0;
  }
  .t {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .a {
    font-size: 12px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ctl {
    display: flex;
  }
  .list-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 4px 0;
    font-weight: 650;
    font-size: 13px;
  }
  .clear {
    border: 0;
    background: var(--fill-2);
    border-radius: 10px;
    padding: 3px 10px;
    font-size: 11.5px;
    font-weight: 550;
  }
  .none {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 20px 0;
    color: var(--text-3);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .g-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 4px;
  }
  .g-name {
    border: 0;
    background: transparent;
    padding: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .count {
    margin-left: 5px;
    padding: 0 6px;
    border-radius: 8px;
    background: var(--fill-2);
    font-size: 11px;
  }
  .note {
    position: relative;
    display: flex;
    gap: 10px;
    animation: fade-up calc(0.25s * var(--speed)) var(--ease-out);
  }
  .ic {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: rgb(var(--accent-rgb) / 0.2);
    color: var(--accent);
  }
  .txt {
    flex: 1;
    min-width: 0;
  }
  .row1 {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .tt {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .when {
    flex: none;
    font-size: 11.5px;
    color: var(--text-3);
  }
  .bd {
    font-size: 12.5px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .x {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border: 0;
    border-radius: 50%;
    background: var(--fill-2);
    padding: 0;
    opacity: 0;
    transition: opacity calc(0.12s * var(--speed));
  }
  .note .x {
    position: absolute;
    top: -6px;
    left: -6px;
  }
  .note:hover .x,
  .g-head:hover .x {
    opacity: 1;
  }
  .cal-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-weight: 650;
    margin-bottom: 6px;
  }
  .cal-head div {
    display: flex;
  }
  .cal-head .icon-btn {
    width: 24px;
    height: 24px;
    font-size: 16px;
  }
  .cal-grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    text-align: center;
    font-size: 12px;
    row-gap: 3px;
  }
  .cal-grid span {
    display: grid;
    place-items: center;
    height: 24px;
    font-variant-numeric: tabular-nums;
  }
  .wd {
    color: var(--text-3);
    font-weight: 600;
    font-size: 11px;
  }
  .today {
    margin: 0 auto;
    width: 24px;
    border-radius: 50%;
    background: #ff453a;
    color: #fff;
    font-weight: 650;
  }
  .weather {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .weather > div {
    flex: 1;
    min-width: 0;
  }
  .weather .temp {
    font-size: 26px;
    font-weight: 300;
  }
  footer {
    padding: 8px 16px 12px;
    font-size: 11px;
    color: var(--text-3);
    text-align: center;
  }
</style>
