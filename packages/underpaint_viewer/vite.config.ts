import stylex from "@stylexjs/unplugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type UserConfig } from "vite";

// The page is opened from any folder, so every path in it starts from the page.
const config: UserConfig = defineConfig({
  base: "./",
  plugins: [stylex({ useCSSLayers: true, externalPackages: ["@underpaint/design"] }), react()],
  build: { chunkSizeWarningLimit: 1200 },
});

export default config;
