import stylex from "@stylexjs/unplugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type UserConfig } from "vite";

// The app serves the page from a folder of its own, so every path in it starts from the page.
const config: UserConfig = defineConfig({
  base: "./",
  plugins: [stylex({ useCSSLayers: true, externalPackages: ["@underpaint/design"] }), react()],
});

export default config;
