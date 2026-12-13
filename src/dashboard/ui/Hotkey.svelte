<script lang="ts">
  // Records a key combination in the format the global-shortcut plugin reads
  // ("Alt+Space", "Ctrl+Shift+K").
  let { value = $bindable("") }: { value: string } = $props();
  let recording = $state(false);

  const MODS = ["Control", "Shift", "Alt", "Meta"];

  function keyName(e: KeyboardEvent): string | null {
    const c = e.code;
    if (c.startsWith("Key")) return c.slice(3);
    if (c.startsWith("Digit")) return c.slice(5);
    if (/^F\d+$/.test(c)) return c;
    const map: Record<string, string> = {
      Space: "Space", Enter: "Enter", Tab: "Tab", Backquote: "`", Minus: "-", Equal: "=", BracketLeft: "[",
      BracketRight: "]", Backslash: "\\", Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/",
      ArrowUp: "Up", ArrowDown: "Down", ArrowLeft: "Left", ArrowRight: "Right", Home: "Home", End: "End",
      PageUp: "PageUp", PageDown: "PageDown", Insert: "Insert", Delete: "Delete",
    };
    return map[c] ?? null;
  }

  function key(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      recording = false;
      return;
    }
    if (MODS.includes(e.key)) return;
    const k = keyName(e);
    if (!k) return;
    const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
    // A bare letter would steal typing everywhere; require a modifier (F-keys excepted).
    if (!mods.length && !/^F\d+$/.test(k)) return;
    value = [...mods, k].join("+");
    recording = false;
  }
</script>

<button class="hk" class:rec={recording} onclick={() => (recording = !recording)} onkeydown={key} onblur={() => (recording = false)}>
  {#if recording}
    Press keys…
  {:else if value}
    {#each value.split("+") as p, i}{#if i}<span class="plus">+</span>{/if}<span class="kbd">{p}</span>{/each}
  {:else}
    <span class="tertiary">Not set</span>
  {/if}
</button>

<style>
  .hk {
    display: flex;
    align-items: center;
    gap: 3px;
    min-width: 120px;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: 7px;
    background: var(--fill-2);
    color: var(--text);
    justify-content: center;
    font-size: 12px;
  }
  .rec {
    box-shadow: 0 0 0 2px var(--accent);
    color: var(--accent);
  }
  .plus {
    color: var(--text-3);
  }
</style>
