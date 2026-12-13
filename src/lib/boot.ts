import "./glass.css";
import { mount, type Component } from "svelte";
import { installLighting, live } from "./live.svelte";
import { call, inApp, on } from "./api";

/** Starts a window: loads live state, applies the theme, mounts the root. */
export async function boot(root: Component<any>) {
  // Block the browser's own context menu and zoom shortcuts: these are
  // system surfaces, not web pages.
  window.addEventListener("contextmenu", (e) => {
    const t = e.target as HTMLElement;
    if (!t.closest("input, textarea, [data-allow-menu]")) e.preventDefault();
  });
  window.addEventListener("keydown", (e) => {
    if ((e.ctrlKey && ["+", "-", "=", "0", "r", "p", "f", "g", "u"].includes(e.key.toLowerCase())) || e.key === "F5" || e.key === "F3") {
      e.preventDefault();
    }
  });
  if (!inApp) {
    // Design preview in a browser: paint a stand-in desktop.
    document.documentElement.dataset.preview = "1";
    document.documentElement.style.minHeight = "100%";
    document.documentElement.style.backgroundAttachment = "fixed";
    document.documentElement.style.background =
      "radial-gradient(1200px 700px at 20% 10%, #ff9a6b 0%, transparent 60%), radial-gradient(900px 700px at 85% 30%, #7a5cff 0%, transparent 60%), radial-gradient(1000px 800px at 50% 100%, #1fb6ff 0%, transparent 55%), #1b1440";
  }
  installLighting();
  // Rust reports when an overlay is hidden (fullscreen app, toggled off):
  // animations pause so a hidden window costs no GPU time.
  const setShown = (v: boolean) => {
    if (v) delete document.documentElement.dataset.hidden;
    else document.documentElement.dataset.hidden = "1";
  };
  // Listen first, then ask, so a change in between is never lost.
  await on<boolean>("overlay-visible", setShown);
  if (inApp) setShown(await call<boolean>("overlay_visible"));
  await live.init();
  mount(root, { target: document.getElementById("app")! });
}
