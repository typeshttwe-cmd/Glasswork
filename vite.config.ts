import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { resolve } from "node:path";

const pages = ["island", "dock", "widgets", "spotlight", "control", "dashboard", "wallpaper", "menubar", "launchpad", "notifications", "stage", "shellbar", "shellpanel"];

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5288, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    target: "es2022",
    outDir: "dist",
    emptyOutDir: true,
    cssCodeSplit: true,
    rollupOptions: {
      input: Object.fromEntries(pages.map((p) => [p, resolve(__dirname, `${p}.html`)])),
    },
  },
});
