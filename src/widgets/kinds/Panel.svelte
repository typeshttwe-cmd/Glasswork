<script lang="ts">
  // Decorative glass: the card itself is the pane; variants add texture.
  import type { KindProps } from "../props";
  let { variant }: KindProps = $props();
</script>

<div class="pn {variant}"></div>

<style>
  .pn {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
  }
  .frosted {
    background: rgb(255 255 255 / 0.06);
    backdrop-filter: blur(6px);
  }
  .prism {
    background:
      linear-gradient(120deg, rgb(255 80 80 / 0.12), transparent 30%),
      linear-gradient(200deg, rgb(80 160 255 / 0.14), transparent 40%),
      linear-gradient(320deg, rgb(120 255 160 / 0.1), transparent 45%);
  }
  .lined {
    background: repeating-linear-gradient(180deg, transparent 0 13px, rgb(255 255 255 / 0.05) 13px 14px);
  }
</style>
