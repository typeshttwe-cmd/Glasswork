<script lang="ts">
  // Draws a custom (studio) widget from its declarative definition. Only the
  // fixed data bindings below are available; nothing in a widget file runs.
  import type { StudioElement, StudioWidget } from "../lib/api";
  import { live } from "../lib/live.svelte";
  import { bytes, rate, uptime } from "../lib/format";
  import { imageUrl, inApp } from "../lib/api";
  import Icon from "../lib/Icon.svelte";
  import { history, sparkPath } from "./history.svelte";
  import { tick, weather, mediaPosition } from "./shared.svelte";

  let {
    def,
    width,
    height,
    selected = -1,
    onselect,
    ondragel,
  }: {
    def: StudioWidget;
    width: number;
    height: number;
    selected?: number;
    onselect?: (i: number) => void;
    ondragel?: (e: PointerEvent, i: number, mode: "move" | "resize") => void;
  } = $props();

  const needsWeather = $derived(def.elements.some((e) => /temperature|condition/.test(e.bind + e.text)));
  $effect(() => {
    if (needsWeather) return weather.use();
  });

  const m = $derived(live.metrics);
  const pct = (v: number | null | undefined) => (v == null ? null : Math.max(0, Math.min(100, v)));
  function num(bind: string): number | null {
    const now = tick.now;
    void now;
    switch (bind) {
      case "cpu":
        return pct(m?.cpu);
      case "gpu":
        return pct(m?.gpu);
      case "memory":
        return m?.memTotal ? (m.memUsed / m.memTotal) * 100 : null;
      case "disk":
        return m?.diskTotal ? (m.diskUsed / m.diskTotal) * 100 : null;
      case "battery":
        return live.battery?.present ? live.battery.percent : null;
      case "progress": {
        const md = live.media;
        return md?.duration ? (mediaPosition(performance.now()) / md.duration) * 100 : null;
      }
      case "temperature":
        return weather.data?.temp ?? null;
      default:
        return null;
    }
  }
  function str(bind: string): string {
    const now = tick.now;
    switch (bind) {
      case "time":
        return now.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
      case "date":
        return now.toLocaleDateString(undefined, { month: "long", day: "numeric" });
      case "day":
        return now.toLocaleDateString(undefined, { weekday: "long" });
      case "cpu":
      case "gpu":
      case "memory":
      case "disk":
      case "battery":
      case "progress": {
        const v = num(bind);
        return v == null ? "–" : `${Math.round(v)}%`;
      }
      case "mem":
        return str("memory");
      case "netDown":
        return m ? rate(m.netDown) : "–";
      case "netUp":
        return m ? rate(m.netUp) : "–";
      case "uptime":
        return m ? uptime(m.uptimeSecs) : "–";
      case "track":
        return live.media?.title ?? "";
      case "artist":
        return live.media?.artist ?? "";
      case "temperature":
      case "temp":
        return weather.data?.temp != null ? `${weather.data.temp}°` : "–";
      case "condition":
        return weather.data?.desc ?? "";
      case "daypart": {
        const h = now.getHours();
        return h < 5 ? "night" : h < 12 ? "morning" : h < 17 ? "afternoon" : h < 22 ? "evening" : "night";
      }
      case "ram":
        return m ? bytes(m.memUsed) : "–";
      default:
        return "";
    }
  }
  const fill = (t: string) => t.replace(/\{(\w+)\}/g, (all, k) => str(k) || (["track", "artist", "condition"].includes(k) ? "" : all));
  const series = (b: string) => (b === "gpu" ? history.gpu : b === "memory" ? history.mem : b === "netDown" ? history.down : b === "netUp" ? history.up : history.cpu);
  const net = (b: string) => b === "netDown" || b === "netUp";
  const FONTS: Record<string, string> = { rounded: '"Segoe UI Variable Display", "Segoe UI", sans-serif', serif: "Georgia, serif", mono: "var(--mono)", condensed: '"Bahnschrift Condensed", sans-serif' };
  const bg = $derived.by(() => {
    const parts = def.background.split(",").map((s) => s.trim()).filter(Boolean);
    if (!parts.length) return "";
    return parts.length === 1 ? parts[0] : `linear-gradient(135deg, ${parts.join(", ")})`;
  });
  const col = (e: StudioElement) => e.color || "var(--text)";
  const R = 40;
  const C = 2 * Math.PI * R;
</script>

<div class="sv" style:background={bg || undefined} style:font-family={FONTS[def.font] ?? undefined} class:editing={!!onselect}>
  {#each def.elements as e, i}
    {@const v = num(e.bind)}
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div
      class="el {e.animation ? 'a-' + e.animation : ''}"
      class:sel={selected === i}
      style="left:{e.x}%;top:{e.y}%;width:{e.w}%;height:{e.h}%;opacity:{e.opacity};--c:{col(e)}"
      onpointerdown={(ev) => {
        if (!ondragel) return;
        ev.stopPropagation();
        onselect?.(i);
        ondragel(ev, i, "move");
      }}
    >
      {#if e.type === "text" || e.type === "value"}
        <div class="txt" style="font-size:{e.size * Math.min(1.6, Math.max(0.5, height / Math.max(60, def.height)))}px;font-weight:{e.weight};text-align:{e.align};color:{col(e)};justify-content:{e.align === 'center' ? 'center' : e.align === 'right' ? 'flex-end' : 'flex-start'}">
          {e.type === "value" ? str(e.bind) : fill(e.text)}
        </div>
      {:else if e.type === "bar"}
        <div class="bar" style="background:{e.background || 'var(--fill-2)'};border-radius:{e.radius}px"><i style="width:{v ?? 0}%;background:{col(e)};border-radius:{e.radius}px"></i></div>
      {:else if e.type === "ring"}
        <svg viewBox="-50 -50 100 100" class="ring">
          <circle r={R} fill="none" stroke={e.background || "var(--fill-2)"} stroke-width="9" />
          <circle r={R} fill="none" stroke={col(e)} stroke-width="9" stroke-linecap="round" stroke-dasharray={C} stroke-dashoffset={C * (1 - (v ?? 0) / 100)} transform="rotate(-90)" />
          <text y="7" text-anchor="middle" fill={col(e)} font-size="22" font-weight="600">{v == null ? "–" : Math.round(v)}</text>
        </svg>
      {:else if e.type === "graph"}
        {@const gw = Math.max(10, (e.w / 100) * width)}
        {@const gh = Math.max(10, (e.h / 100) * height)}
        <svg width="100%" height="100%" viewBox="0 0 {gw} {gh}" preserveAspectRatio="none">
          <path d={sparkPath(series(e.bind), gw, gh, net(e.bind) ? Math.max(1, ...series(e.bind)) : 100, true)} fill={col(e)} fill-opacity="0.18" />
          <path d={sparkPath(series(e.bind), gw, gh, net(e.bind) ? Math.max(1, ...series(e.bind)) : 100)} fill="none" stroke={col(e)} stroke-width="1.6" />
        </svg>
      {:else if e.type === "image"}
        {#if e.shape}<img src={inApp ? imageUrl(e.shape) : e.shape} alt="" style="border-radius:{e.radius}px" />{:else}<div class="ph" style="border-radius:{e.radius}px"><Icon name="image" size={18} /></div>{/if}
      {:else if e.type === "art"}
        {#if live.art}<img src={live.art} alt="" style="border-radius:{e.radius}px" />{:else}<div class="ph" style="border-radius:{e.radius}px"><Icon name="music" size={18} /></div>{/if}
      {:else if e.type === "shape"}
        <div class="shape {e.shape || 'rect'}" style="background:{e.color || 'var(--fill-2)'};border-radius:{e.shape === 'circle' ? '50%' : e.radius + 'px'}"></div>
      {:else if e.type === "icon"}
        <div class="ic" style="color:{col(e)}"><Icon name={e.shape || "star"} size={Math.max(10, Math.min((e.w / 100) * width, (e.h / 100) * height))} /></div>
      {/if}
      {#if selected === i && ondragel}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span class="handle" onpointerdown={(ev) => { ev.stopPropagation(); ondragel(ev, i, "resize"); }}></span>
      {/if}
    </div>
  {/each}
</div>

<style>
  .sv {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    overflow: hidden;
    container-type: size;
  }
  .el {
    position: absolute;
  }
  .editing .el {
    cursor: move;
    outline: 1px dashed transparent;
  }
  .editing .el:hover {
    outline-color: var(--text-3);
  }
  .editing .el.sel {
    outline: 1.5px solid var(--accent);
  }
  .handle {
    position: absolute;
    right: -5px;
    bottom: -5px;
    width: 10px;
    height: 10px;
    border-radius: 3px;
    background: var(--accent);
    cursor: nwse-resize;
  }
  .txt {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    white-space: nowrap;
    overflow: hidden;
    line-height: 1.1;
  }
  .bar {
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    transition: width 0.5s;
  }
  .ring {
    width: 100%;
    height: 100%;
  }
  .ring circle:last-of-type {
    transition: stroke-dashoffset 0.6s;
  }
  img,
  .ph,
  .shape {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .ph {
    display: grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--text-3);
  }
  .shape.line {
    height: 2px;
    margin-top: auto;
  }
  .ic {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
  }
  .a-pulse {
    animation: pulse 2s ease-in-out infinite;
  }
  .a-spin > :global(*) {
    animation: spin 8s linear infinite;
  }
  .a-float {
    animation: float 4s ease-in-out infinite;
  }
  .a-glow {
    filter: drop-shadow(0 0 6px var(--c));
  }
  @keyframes pulse {
    50% {
      opacity: 0.45;
    }
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes float {
    50% {
      transform: translateY(-5%);
    }
  }
</style>
