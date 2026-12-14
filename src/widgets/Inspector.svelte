<script lang="ts">
  // Edit one widget: size, visual style and its own options. Everything is
  // generated from the registry entry, and saved through Rust immediately.
  import { call, type WidgetInstance, type WidgetStyle } from "../lib/api";
  import Icon from "../lib/Icon.svelte";
  import { defOf, SIZES, SIZE_LABEL, sizeFor, sizeKeyOf, ACCESS_LABEL, type Option } from "./registry";

  let { w, box, onclose }: { w: WidgetInstance; box?: { id: string; x: number; y: number; w: number; h: number }; onclose?: () => void } = $props();
  const def = $derived(defOf(w.kind));
  const EMPTY: WidgetStyle = { material: "", tint: "", accent: "", opacity: null, blur: null, radius: null, font: "", appearance: "", variant: "", animate: true };
  const st = $derived<WidgetStyle>({ ...EMPTY, ...(w.style ?? {}) });
  const cfg = $derived(w.config ?? {});
  let tab = $state<"options" | "style">("options");
  $effect(() => {
    if (!def?.options?.length) tab = "style";
  });

  const setStyle = (patch: Partial<WidgetStyle>) => call("widget_style", { id: w.id, style: { ...st, ...patch } });
  const setCfg = (patch: Record<string, any>) => call("widget_config", { id: w.id, config: { ...cfg, ...patch } });
  const cur = (o: Option) => cfg[o.key] ?? o.default;
  const curSize = $derived(box ? sizeKeyOf(box.w, box.h) : null);
  function resize(k: keyof typeof SIZES) {
    if (!box || !def) return;
    const [nw, nh] = sizeFor(def, k);
    call("widget_update", { id: box.id, x: box.x, y: box.y, w: nw, h: nh });
  }
  const MATERIALS: [WidgetStyle["material"], string][] = [["", "Default"], ["liquid", "Liquid"], ["acrylic", "Frosted"], ["mica", "Tinted"], ["solid", "Solid"], ["clear", "Clear"]];
  const FONTS: [WidgetStyle["font"], string][] = [["", "System"], ["rounded", "Rounded"], ["serif", "Serif"], ["mono", "Mono"], ["condensed", "Condensed"]];
  const ACCENTS = ["", "#0a84ff", "#bf5af2", "#ff375f", "#ff9f0a", "#ffd60a", "#30d158", "#64d2ff", "#8e8e93"];
  const zones = (() => {
    try {
      return (Intl as any).supportedValuesOf("timeZone") as string[];
    } catch {
      return [];
    }
  })();
  let zoneInput = $state("");
  async function pickFolder(key: string) {
    const p = await call<string | null>("pick_path", { kind: "folder" });
    if (p) setCfg({ [key]: p });
  }
  const toLocal = (v: string) => (v ? v.slice(0, 16) : "");
</script>

<div class="insp">
  <div class="head">
    <span class="ic"><Icon name={def?.icon ?? "widgets"} size={15} /></span>
    <div class="tt"><b>{def?.name ?? w.kind}</b><span>{def?.desc ?? ""}</span></div>
    {#if onclose}<button class="x" onclick={onclose} aria-label="Close"><Icon name="close" size={11} /></button>{/if}
  </div>
  {#if def && box && def.sizes.length > 1}
    <div class="sizes">
      {#each def.sizes as k}
        <button class:on={curSize === k} onclick={() => resize(k)} title={SIZE_LABEL[k]}>
          <span class="glyph" style="width:{SIZES[k][0] / 26}px;height:{SIZES[k][1] / 26}px"></span>{SIZE_LABEL[k]}
        </button>
      {/each}
    </div>
  {/if}
  {#if def?.options?.length}
    <div class="tabs">
      <button class:on={tab === "options"} onclick={() => (tab = "options")}>Options</button>
      <button class:on={tab === "style"} onclick={() => (tab = "style")}>Style</button>
    </div>
  {/if}
  <div class="scroll">
    {#if tab === "options" && def?.options}
      {#each def.options as o (o.key)}
        <div class="row" class:col={o.type === "textarea" || o.type === "zones"}>
          <label for="o-{o.key}">{o.label}</label>
          {#if o.type === "toggle"}
            <button id="o-{o.key}" class="switch" class:on={cur(o)} onclick={() => setCfg({ [o.key]: !cur(o) })} aria-label={o.label}></button>
          {:else if o.type === "select"}
            <select id="o-{o.key}" value={cur(o)} onchange={(e) => setCfg({ [o.key]: e.currentTarget.value })}>
              {#each o.choices as [v, l]}<option value={v}>{l}</option>{/each}
            </select>
          {:else if o.type === "text"}
            <input id="o-{o.key}" value={cur(o)} placeholder={o.placeholder} onchange={(e) => setCfg({ [o.key]: e.currentTarget.value })} />
          {:else if o.type === "textarea"}
            <textarea id="o-{o.key}" rows="3" value={cur(o)} placeholder={o.placeholder} onchange={(e) => setCfg({ [o.key]: e.currentTarget.value })}></textarea>
          {:else if o.type === "number"}
            <span class="num"><input id="o-{o.key}" type="number" min={o.min} max={o.max} step={o.step ?? 1} value={cur(o)} onchange={(e) => setCfg({ [o.key]: Math.max(o.min, Math.min(o.max, +e.currentTarget.value)) })} />{o.unit ?? ""}</span>
          {:else if o.type === "color"}
            <input id="o-{o.key}" type="color" value={cur(o)} onchange={(e) => setCfg({ [o.key]: e.currentTarget.value })} />
          {:else if o.type === "datetime"}
            <input id="o-{o.key}" type="datetime-local" value={toLocal(cur(o))} onchange={(e) => setCfg({ [o.key]: e.currentTarget.value })} />
          {:else if o.type === "folder"}
            <button id="o-{o.key}" class="btn small" onclick={() => pickFolder(o.key)} title={cur(o)}>{cur(o) ? String(cur(o)).split(/[\\/]/).pop() : "Choose…"}</button>
          {:else if o.type === "zones"}
            {@const list = cur(o) as string[]}
            <div class="zones">
              {#each list as z, i}
                <span class="chip">{z.split("/").pop()?.replace(/_/g, " ")}<button onclick={() => setCfg({ [o.key]: list.filter((_, k) => k !== i) })} aria-label="Remove {z}"><Icon name="close" size={8} /></button></span>
              {/each}
              <form onsubmit={(e) => { e.preventDefault(); const m = zones.find((z) => z.toLowerCase() === zoneInput.toLowerCase()) ?? zones.find((z) => z.toLowerCase().includes(zoneInput.toLowerCase().replace(/ /g, "_"))); if (m && !list.includes(m)) setCfg({ [o.key]: [...list, m] }); zoneInput = ""; }}>
                <input list="gw-zones" placeholder="Add a city (e.g. Paris)" bind:value={zoneInput} />
                <datalist id="gw-zones">{#each zones as z}<option value={z}></option>{/each}</datalist>
              </form>
            </div>
          {/if}
        </div>
        {#if o.help}<div class="help">{o.help}</div>{/if}
      {/each}
    {:else}
      {#if def?.variants}
        <div class="row col">
          <span class="lab">Style</span>
          <div class="seg">
            {#each def.variants as [v, l]}<button class:on={st.variant === v} onclick={() => setStyle({ variant: v })}>{l}</button>{/each}
          </div>
        </div>
      {/if}
      <div class="row col">
        <span class="lab">Material</span>
        <div class="seg">
          {#each MATERIALS as [v, l]}<button class:on={st.material === v} onclick={() => setStyle({ material: v })}>{l}</button>{/each}
        </div>
      </div>
      <div class="row">
        <label for="s-op">Opacity</label>
        <input id="s-op" type="range" min="0" max="1" step="0.05" value={st.opacity ?? 0.5} oninput={(e) => setStyle({ opacity: +e.currentTarget.value })} />
      </div>
      <div class="row">
        <label for="s-bl">Blur</label>
        <input id="s-bl" type="range" min="0" max="40" step="1" value={st.blur ?? 0} oninput={(e) => setStyle({ blur: +e.currentTarget.value })} />
      </div>
      <div class="row">
        <label for="s-rd">Corners</label>
        <input id="s-rd" type="range" min="0" max="48" step="1" value={st.radius ?? 22} oninput={(e) => setStyle({ radius: +e.currentTarget.value })} />
      </div>
      <div class="row col">
        <span class="lab">Accent</span>
        <div class="swatches">
          {#each ACCENTS as c}
            <button class="sw" class:on={st.accent === c} style="background:{c || 'conic-gradient(#ff453a,#ffd60a,#30d158,#0a84ff,#bf5af2,#ff453a)'}" onclick={() => setStyle({ accent: c })} aria-label={c || "System accent"}></button>
          {/each}
          <input type="color" value={st.accent || "#0a84ff"} onchange={(e) => setStyle({ accent: e.currentTarget.value })} aria-label="Custom accent" />
        </div>
      </div>
      <div class="row">
        <label for="s-tint">Tint</label>
        <span class="tint">
          <input id="s-tint" type="color" value={st.tint || "#000000"} onchange={(e) => setStyle({ tint: e.currentTarget.value })} />
          {#if st.tint}<button class="btn small" onclick={() => setStyle({ tint: "" })}>None</button>{/if}
        </span>
      </div>
      <div class="row col">
        <span class="lab">Font</span>
        <div class="seg">{#each FONTS as [v, l]}<button class:on={st.font === v} onclick={() => setStyle({ font: v })}>{l}</button>{/each}</div>
      </div>
      <div class="row col">
        <span class="lab">Appearance</span>
        <div class="seg">
          {#each [["", "Automatic"], ["light", "Light"], ["dark", "Dark"]] as [v, l]}<button class:on={st.appearance === v} onclick={() => setStyle({ appearance: v as WidgetStyle["appearance"] })}>{l}</button>{/each}
        </div>
      </div>
      <div class="row">
        <label for="s-an">Animations</label>
        <button id="s-an" class="switch" class:on={st.animate} onclick={() => setStyle({ animate: !st.animate })} aria-label="Animations"></button>
      </div>
      <div class="row col">
        <span class="lab">Show on workspace</span>
        <div class="seg ws-seg">
          {#each Array.from({ length: 7 }, (_, i) => i) as n (n)}<button class:on={(w.workspace ?? 0) === n} onclick={() => call("widget_workspace", { id: w.id, workspace: n })}>{n === 0 ? "All" : n}</button>{/each}
        </div>
      </div>
      <button class="btn small reset" onclick={() => setStyle({ ...EMPTY, variant: st.variant })}>Reset Style</button>
    {/if}
    {#if def?.access?.length || def?.limits}
      <div class="about">
        {#if def.access?.length}<div><b>Uses:</b> {def.access.map((a) => ACCESS_LABEL[a]).join(", ")}</div>{/if}
        {#if def.limits}<div>{def.limits}</div>{/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .insp {
    position: relative;
    z-index: 3;
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 300px;
    max-height: min(560px, 80vh);
    font-size: 12.5px;
    color: var(--text);
  }
  .head {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .ic {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: var(--accent);
    color: #fff;
    display: grid;
    place-items: center;
    flex: none;
  }
  .tt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .tt b {
    font-size: 13.5px;
  }
  .tt span {
    font-size: 11px;
    color: var(--text-2);
  }
  .x {
    border: none;
    background: var(--fill);
    color: var(--text-2);
    width: 22px;
    height: 22px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .sizes {
    display: flex;
    gap: 6px;
  }
  .sizes button {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: 7px 2px;
    border-radius: 9px;
    border: 1px solid var(--stroke);
    background: var(--fill);
    color: var(--text-2);
    font: 11px var(--font);
    cursor: pointer;
  }
  .sizes button.on {
    border-color: var(--accent);
    color: var(--text);
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .glyph {
    border-radius: 3px;
    border: 1.5px solid currentColor;
  }
  .tabs,
  .seg {
    display: flex;
    background: var(--fill);
    border-radius: 8px;
    padding: 2px;
    gap: 2px;
    flex-wrap: wrap;
  }
  .tabs button,
  .seg button {
    flex: 1;
    border: none;
    background: none;
    color: var(--text-2);
    font: 500 11.5px var(--font);
    padding: 4px 6px;
    border-radius: 6px;
    cursor: pointer;
    white-space: nowrap;
  }
  .tabs button.on,
  .seg button.on {
    background: var(--fill-3);
    color: var(--text);
  }
  .scroll {
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding-right: 2px;
    scrollbar-width: thin;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .row.col {
    flex-direction: column;
    align-items: stretch;
    gap: 5px;
  }
  .row label,
  .lab {
    color: var(--text-2);
  }
  .row input:not([type="range"]):not([type="color"]),
  .row select,
  .row textarea {
    background: var(--fill);
    border: 1px solid var(--stroke);
    border-radius: 7px;
    color: var(--text);
    font: 12px var(--font);
    padding: 4px 7px;
    min-width: 0;
    max-width: 170px;
    color-scheme: inherit;
  }
  .row.col textarea,
  .row.col input {
    max-width: none !important;
  }
  textarea {
    resize: vertical;
  }
  .num {
    display: inline-flex;
    gap: 4px;
    align-items: center;
    color: var(--text-2);
  }
  .num input {
    width: 64px;
  }
  input[type="range"] {
    flex: 1;
    max-width: 170px;
    accent-color: var(--accent);
  }
  input[type="color"] {
    width: 30px;
    height: 22px;
    border: none;
    background: none;
    padding: 0;
    cursor: pointer;
  }
  .help {
    margin-top: -5px;
    font-size: 10.5px;
    color: var(--text-3);
  }
  .switch {
    position: relative;
    width: 34px;
    height: 20px;
    border-radius: 10px;
    border: none;
    background: var(--control-off);
    cursor: pointer;
    flex: none;
    transition: background 0.2s;
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.3);
    transition: transform 0.2s;
  }
  .switch.on {
    background: #30d158;
  }
  .switch.on::after {
    transform: translateX(14px);
  }
  .swatches {
    display: flex;
    gap: 6px;
    align-items: center;
    flex-wrap: wrap;
  }
  .sw {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
  }
  .sw.on {
    border-color: var(--text);
  }
  .tint {
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .zones {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .zones form {
    width: 100%;
  }
  .zones input {
    width: 100%;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    background: var(--fill-2);
    border-radius: 999px;
    padding: 2px 4px 2px 9px;
    font-size: 11.5px;
  }
  .chip button {
    border: none;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  .about {
    border-top: 1px solid var(--sep);
    padding-top: 8px;
    font-size: 11px;
    color: var(--text-2);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .reset {
    align-self: flex-start;
  }
  :global(.btn.small) {
    font-size: 11.5px;
    padding: 3px 9px;
  }
</style>
