<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { call, imageUrl, inApp, wallpaperUrl, type Settings } from "../../lib/api";
  import Group from "../ui/Group.svelte";
  import Row from "../ui/Row.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Seg from "../ui/Seg.svelte";

  let { d = $bindable(), rt }: { d: Settings; rt: any } = $props();
  const w = $derived(d.wallpaper);
  const isVideo = (p: string) => /\.(mp4|webm|mov|m4v)$/i.test(p);

  async function pick(kind: "image" | "video") {
    const p = await call<string | null>("pick_path", { kind });
    if (!p) return;
    if (kind === "image") {
      d.wallpaper.staticPath = p;
      d.wallpaper.mode = "static";
    } else {
      d.wallpaper.animatedPath = p;
      d.wallpaper.mode = "animated";
    }
  }
</script>

<div class="stage">
  {#if !inApp}
    <div class="fake"></div>
  {:else if w.mode === "static" && w.staticPath}
    <img src={imageUrl(w.staticPath)} alt="" />
  {:else if w.mode === "animated" && w.animatedPath}
    {#if isVideo(w.animatedPath)}
      <!-- svelte-ignore a11y_media_has_caption -->
      <video src={convertFileSrc(w.animatedPath)} autoplay loop muted playsinline></video>
    {:else}
      <img src={convertFileSrc(w.animatedPath)} alt="" />
    {/if}
  {:else}
    <img src={wallpaperUrl(2)} alt="" />
  {/if}
  <span class="badge">{w.mode === "unmanaged" ? "Current Windows wallpaper" : w.mode === "static" ? "Picture" : "Animated"}</span>
</div>

<Group>
  <Row label="Wallpaper" desc="Leave Windows in charge, set a picture, or play a video or animated image behind the desktop icons.">
    <Seg bind:value={d.wallpaper.mode} options={[{ value: "unmanaged", label: "Windows" }, { value: "static", label: "Picture" }, { value: "animated", label: "Animated" }]} />
  </Row>
</Group>

{#if w.mode === "static"}
  <Group title="Picture" note="Applied to every display with Fill. Your previous wallpaper is remembered and restored when you switch back to Windows.">
    <Row label="Image" desc={w.staticPath || "None chosen"}>
      <button class="btn" onclick={() => pick("image")}>Choose…</button>
    </Row>
  </Group>
{:else if w.mode === "animated"}
  <Group
    title="Animated"
    note="Plays inside the desktop's own layer (behind icons), using hardware video decoding. Glasswork pauses it while a fullscreen app or game is in front. Quitting Glasswork removes it."
  >
    <Row label="Video or animated image" desc={w.animatedPath || "MP4, WebM, MOV, GIF or animated WebP"}>
      <button class="btn" onclick={() => pick("video")}>Choose…</button>
    </Row>
    <Row label="Pause when covered" desc="Also pause while a window is maximized over it.">
      <Toggle bind:value={d.wallpaper.pauseWhenCovered} />
    </Row>
    <Row label="Mute sound"><Toggle bind:value={d.wallpaper.animatedMuted} /></Row>
  </Group>
{/if}

{#if w.original && w.mode !== "unmanaged"}
  <p class="tertiary orig">Original wallpaper saved: {w.original}</p>
{/if}

<style>
  .stage {
    position: relative;
    height: 240px;
    border-radius: 12px;
    overflow: hidden;
    margin-bottom: 20px;
    box-shadow: inset 0 0 0 0.5px var(--stroke-2);
    background: #000;
  }
  .stage img,
  .stage video,
  .fake {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .fake {
    background:
      radial-gradient(400px 200px at 20% 10%, #ff9a6b 0%, transparent 60%),
      radial-gradient(400px 260px at 85% 30%, #7a5cff 0%, transparent 60%),
      #1b1440;
  }
  .badge {
    position: absolute;
    left: 12px;
    bottom: 12px;
    padding: 4px 10px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.5);
    backdrop-filter: blur(12px);
    color: #fff;
    font-size: 11.5px;
    font-weight: 600;
  }
  .orig {
    font-size: 11.5px;
    margin: -10px 12px 0;
    word-break: break-all;
  }
</style>
