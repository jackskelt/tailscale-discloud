import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [svelte()],
  publicDir: "static",
  build: {
    outDir: "../public",
    emptyOutDir: true,
    // File names stay fixed, so an update replaces the files of the previous version
    rolldownOptions: {
      output: {
        entryFileNames: "app.js",
        assetFileNames: (asset) =>
          asset.names.some((name) => name.endsWith(".css")) ? "style.css" : "fonts/[name][extname]",
      },
    },
  },
  server: { proxy: { "/api": "http://127.0.0.1:3000" } },
});
