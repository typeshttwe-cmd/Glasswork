<script lang="ts">
  import { onMount } from "svelte";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { on } from "../lib/api";
  import { live } from "../lib/live.svelte";

  // Animated wallpaper: rendered inside the desktop's WorkerW layer behind
  // the icons. Videos loop muted by default; GIF/WebP play as images.
  let src = $state<string | null>(null);
  let isVideo = $state(true);
  let muted = $state(true);
  let video: HTMLVideoElement | undefined = $state();

  function load(path: string, m: boolean) {
    isVideo = /\.(mp4|webm|mov|m4v)$/i.test(path);
    src = convertFileSrc(path);
    muted = m;
  }

  onMount(() => {
    const s = live.settings;
    if (s?.wallpaper.mode === "animated" && s.wallpaper.animatedPath) load(s.wallpaper.animatedPath, s.wallpaper.animatedMuted);
    const subs = [
      on<{ path: string; muted: boolean }>("wallpaper-src", (p) => load(p.path, p.muted)),
      on<boolean>("wallpaper-muted", (m) => (muted = m)),
    ];
    // Rust pauses decoding while a fullscreen app (or, if asked, a
    // maximized window) hides the desktop.
    let paused = false;
    const sync = () => {
      if (!video) return;
      if (paused) video.pause();
      else video.play().catch(() => {});
    };
    subs.push(on<boolean>("wallpaper-pause", (p) => {
      paused = p;
      sync();
    }));
    const vis = () => sync();
    document.addEventListener("visibilitychange", vis);
    return () => {
      subs.forEach((p) => p.then((u) => u()));
      document.removeEventListener("visibilitychange", vis);
    };
  });
</script>

<div class="wall">
  {#if src}
    {#if isVideo}
      <video bind:this={video} {src} autoplay loop {muted} playsinline></video>
    {:else}
      <img {src} alt="" />
    {/if}
  {/if}
</div>

<style>
  .wall {
    position: fixed;
    inset: 0;
    background: #000;
  }
  video,
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
</style>
