import * as stylex from "@stylexjs/stylex";

import { earth, madder, ochre } from "./palette.stylex.ts";

/** What each colour is for. This is the dark theme. `light.ts` answers the same questions for the light one. */
export const color = stylex.defineVars({
  /** The desk itself, the sheets on it, and what floats above both. */
  desk: earth.e950,
  sheet: earth.e900,
  float: earth.e850,
  /** Behind a picture. */
  well: earth.e1000,
  /** Laid over a row: under the pointer, and when it is chosen. */
  hover: "rgb(236 244 232 / 0.055)",
  chosen: "rgb(236 244 232 / 0.1)",
  line: "rgb(236 244 232 / 0.075)",
  edge: "rgb(236 244 232 / 0.13)",
  ink: earth.e100,
  body: earth.e300,
  quiet: earth.e400,
  faint: earth.e600,
  key: ochre.o400,
  fault: madder.m400,
  /** The one filled button. */
  action: earth.e100,
  onAction: earth.e950,
  shadow: "0 0 0 1px rgb(236 244 232 / 0.09), 0 12px 32px rgb(0 0 0 / 0.5), 0 2px 6px rgb(0 0 0 / 0.35)",
  /** Lightness and strength of the colour of a person: words, and the block behind words. */
  personInk: "0.82 0.09",
  personFill: "0.42 0.075",
});

export const type = stylex.defineConsts({
  text: '-apple-system, BlinkMacSystemFont, "Inter Variable", Inter, "Segoe UI", system-ui, sans-serif',
  mono: 'ui-monospace, "SF Mono", SFMono-Regular, Menlo, Consolas, monospace',
});

/** Sizes of text. A desk is dense, so there are four, and each has its line height. */
export const size = stylex.defineConsts({ note: "11px", text: "12.5px", head: "13px", title: "17px" });
export const leading = stylex.defineConsts({ note: "14px", text: "18px", head: "18px", title: "22px" });

/** Every gap. The names are pixels. */
export const space = stylex.defineConsts({
  s2: "2px",
  s4: "4px",
  s6: "6px",
  s8: "8px",
  s12: "12px",
  s16: "16px",
  s24: "24px",
  s32: "32px",
});

/** A box inside a box has the corner of the outer one minus the gap between them. */
export const corner = stylex.defineConsts({ small: "4px", row: "6px", sheet: "10px", float: "12px", round: "999px" });

/** The height of what can be pressed. A finger gets more room than a pointer. */
export const control = stylex.defineConsts({ small: "24px", row: "28px", finger: "44px" });

export const motion = stylex.defineConsts({
  quick: "110ms",
  calm: "220ms",
  out: "cubic-bezier(0.16, 1, 0.3, 1)",
});

export const media = stylex.defineConsts({
  narrow: "@media (max-width: 900px)",
  phone: "@media (max-width: 560px)",
  finger: "@media (pointer: coarse)",
  still: "@media (prefers-reduced-motion: reduce)",
});
