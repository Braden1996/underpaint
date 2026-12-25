import * as stylex from "@stylexjs/stylex";

/**
 * Every raw colour, by hue and step. A low step is light. Only the themes use these.
 *
 * Ash is a grey with almost nothing in it, so that the pictures are the colour on the desk.
 */
export const ash = stylex.defineConsts({
  a0: "#ffffff",
  a50: "#fafafb",
  a100: "#f2f2f4",
  a150: "#e9e9ec",
  a200: "#dedee2",
  a300: "#c3c4ca",
  a400: "#95969d",
  a500: "#787981",
  a600: "#5c5d64",
  a700: "#3f4046",
  a800: "#2a2b2e",
  a850: "#212123",
  a900: "#1a1a1c",
  a950: "#121213",
  a1000: "#09090a",
});

/** Smalt, a blue glass: what can be pressed and what is done. */
export const smalt = stylex.defineConsts({ s300: "#a9b3f7", s400: "#7f8df0", s500: "#5d6ddb", s600: "#4857c4" });

/** Ochre: a key frame, and what is under way. */
export const ochre = stylex.defineConsts({ o400: "#f0bd3a", o600: "#a87108" });

/** Verdigris: what is ready. */
export const verdigris = stylex.defineConsts({ v400: "#4cb878", v600: "#23854c" });

/** Madder: a fault. */
export const madder = stylex.defineConsts({ m400: "#f1705f", m600: "#c23a2b" });
