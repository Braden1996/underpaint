import { base, compose } from "@sgt-build/oxlint-config";
import { react } from "@sgt-build/oxlint-config-react";

// Type-aware rules, rules against careless code, hooks and accessibility. Every one of them is an error.
const config: ReturnType<typeof compose> = compose(base, react, {
  overrides: [
    {
      // Vite supplies a default string export for ?raw, including modules with only named exports.
      files: ["packages/runtimes/marketing/src/editor/files.ts"],
      rules: { "import/default": "off" },
    },
    {
      // `local.rs` starts these scripts in a folder of the user's cache, where their packages are installed. There are no types for them here.
      files: ["packages/runtimes/underpaint-cli/src/{find-people,read-lines}.effect.mjs"],
      rules: {
        "typescript/no-unsafe-argument": "off",
        "typescript/no-unsafe-assignment": "off",
        "typescript/no-unsafe-call": "off",
        "typescript/no-unsafe-member-access": "off",
        "typescript/no-unsafe-return": "off",
        "typescript/restrict-plus-operands": "off",
      },
    },
    {
      // StyleX types its plugin for Vite as `any`.
      files: ["packages/runtimes/underpaint-renderer/vite.config.ts"],
      rules: { "typescript/no-unsafe-assignment": "off" },
    },
  ],
});

export default config;
