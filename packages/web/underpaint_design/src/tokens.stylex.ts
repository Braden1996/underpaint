import * as stylex from "@stylexjs/stylex";

import { ash, madder, ochre, smalt, verdigris } from "./palette.stylex.ts";

/** What each colour is for. This is the dark theme. `light.ts` answers the same questions for the light one. */
export const color = stylex.defineVars({
  /** From the back to the front: the window, the page on it, a card on the page, and what floats over all. */
  frame: ash.a1000,
  sheet: ash.a950,
  card: ash.a900,
  float: ash.a850,
  /** Behind a picture. */
  well: "#060607",
  /** Laid over whatever is there: under the pointer, and when it is chosen. */
  hover: "rgb(244 245 255 / 0.05)",
  chosen: "rgb(244 245 255 / 0.1)",
  /** What a quiet button is filled with. */
  fill: "rgb(244 245 255 / 0.05)",
  fillOver: "rgb(244 245 255 / 0.1)",
  line: "rgb(244 245 255 / 0.07)",
  edge: "rgb(244 245 255 / 0.13)",
  /** The lines of a tree. */
  twig: "rgb(244 245 255 / 0.16)",
  ink: ash.a0,
  body: "#dfe0e4",
  quiet: ash.a400,
  faint: ash.a600,
  accent: smalt.s500,
  accentOver: "#6b7be6",
  accentInk: smalt.s400,
  onAccent: ash.a0,
  key: ochre.o400,
  going: ochre.o400,
  ready: verdigris.v400,
  fault: madder.m400,
  shadow: `0 0 0 0.5px ${ash.a700}, 0 8px 28px rgb(0 0 0 / 0.42), 0 2px 6px rgb(0 0 0 / 0.3)`,
  lift: "0 0 0 0.5px rgb(255 255 255 / 0.09), 0 1px 1.5px rgb(0 0 0 / 0.35)",
  /** What each badge on a face says, and the ground behind a thing. */
  lead: ochre.o400,
  crowd: "#a3a6b4",
  thing: "#5fb3ec",
  place: verdigris.v400,
  ground: "#3d404b",
  /** Behind a window that takes the whole desk. */
  curtain: "rgb(4 4 6 / 0.72)",
  /** Lightness and strength of the colour of a person: words, and the block behind words. */
  personInk: "0.84 0.085",
  personFill: "0.4 0.085",
});

export const type = stylex.defineConsts({
  text: '"Inter Variable", Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif',
  mono: 'ui-monospace, "SF Mono", SFMono-Regular, Menlo, Consolas, monospace',
});

/** Sizes of text, each with its line height. */
export const size = stylex.defineConsts({ note: "11px", small: "12px", text: "13px", read: "15px", title: "24px" });
export const leading = stylex.defineConsts({
  note: "14px",
  small: "16px",
  text: "18px",
  read: "24px",
  title: "32px",
});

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

export const corner = stylex.defineConsts({
  small: "4px",
  row: "8px",
  float: "12px",
  sheet: "12px",
  round: "999px",
});

/** How high things are. A finger gets more room than a pointer. */
export const control = stylex.defineConsts({
  small: "24px",
  row: "28px",
  item: "32px",
  list: "44px",
  bar: "44px",
  finger: "44px",
});

/** A colour comes at once and goes slowly, so that the pointer never has to wait. */
export const motion = stylex.defineConsts({
  leave: "150ms",
  calm: "200ms",
  out: "cubic-bezier(0.25, 0.46, 0.45, 0.94)",
});

export const media = stylex.defineConsts({
  narrow: "@media (max-width: 900px)",
  phone: "@media (max-width: 560px)",
  finger: "@media (pointer: coarse)",
  still: "@media (prefers-reduced-motion: reduce)",
});
