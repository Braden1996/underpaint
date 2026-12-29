import { composeSyncpackConfig } from "@sgt-build/syncpack-config";

const config: ReturnType<typeof composeSyncpackConfig> = composeSyncpackConfig({
  packageManager: "bun",
  exactLocalAll: true,
});

export default config;
