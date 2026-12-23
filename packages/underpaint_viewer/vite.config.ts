import stylex from "@stylexjs/unplugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type UserConfig } from "vite";

// The page is opened from any folder, so every path in it starts from the page.
const config: UserConfig = defineConfig({
  base: "./",
  plugins: [stylex({ useCSSLayers: true, externalPackages: ["@underpaint/design"] }), react()],
  // `bun run dev` shows the scenes of an `underpaint open` that runs beside it.
  server: { proxy: { "/api": "http://127.0.0.1:4400" } },
  build: { chunkSizeWarningLimit: 1200 },
});

export default config;
