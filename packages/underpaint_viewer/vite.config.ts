import react from "@vitejs/plugin-react";
import { defineConfig, type UserConfig } from "vite";

// The page is opened from any folder, so every path in it starts from the page.
const config: UserConfig = defineConfig({ base: "./", plugins: [react()], build: { chunkSizeWarningLimit: 1000 } });

export default config;
