import * as stylex from "@stylexjs/stylex";

/**
 * Every raw colour, by hue and step. A low step is light. Only the themes use these.
 *
 * The greys are verdaccio, the green earth that painters laid under skin before any colour. They hold just enough of
 * it that a warm picture stands out of them.
 */
export const earth = stylex.defineConsts({
  e0: "#ffffff",
  e50: "#f7f8f5",
  e100: "#eff1ec",
  e150: "#e6e9e2",
  e200: "#dadfd6",
  e300: "#bcc2b8",
  e400: "#9aa197",
  e500: "#7a8178",
  e600: "#5c635b",
  e700: "#434942",
  e800: "#2d322d",
  e850: "#232723",
  e900: "#1b1e1b",
  e925: "#161916",
  e950: "#111311",
  e975: "#0c0e0c",
  e1000: "#060706",
});

/** The colour of a key frame, as on every editing desk. */
export const ochre = stylex.defineConsts({ o300: "#f3d08a", o400: "#e9b957", o600: "#a8741b", o700: "#8a5d12" });

export const madder = stylex.defineConsts({ m400: "#f08b78", m700: "#b23a27" });
