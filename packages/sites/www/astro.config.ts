import { fileURLToPath } from "node:url";

import type { AstroUserConfig } from "astro";
import { defineConfig } from "astro/config";

import { ORIGIN } from "./src/data/site.ts";
import { checkPages } from "./src/lib/check-pages.ts";

const site: AstroUserConfig = defineConfig({
  site: ORIGIN,
  output: "static",
  trailingSlash: "always",
  devToolbar: { enabled: false },
  // The security policy allows no script and no style inside a page, so every one of them is a file.
  build: { inlineStylesheets: "never" },
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [
    {
      // Sergeant gives Vite an alias for every unit by the name of its folder. This site imports packages by their own names.
      name: "no-unit-aliases",
      hooks: {
        "astro:config:setup": ({ config }) => {
          if (config.vite.resolve !== undefined) {
            config.vite.resolve.alias = [];
          }
        },
      },
    },
    {
      name: "check-pages",
      hooks: {
        "astro:build:done": ({ dir, logger }) => {
          logger.info(checkPages(fileURLToPath(dir)));
        },
      },
    },
  ],
});

export default site;
