import * as stylex from "@stylexjs/stylex";

import { ash, madder, ochre, smalt, verdigris } from "./palette.stylex.ts";
import { color } from "./tokens.stylex.ts";

export const light = stylex.createTheme(color, {
  frame: ash.a100,
  sheet: ash.a0,
  card: ash.a50,
  float: ash.a0,
  well: ash.a1000,
  hover: "rgb(20 21 32 / 0.045)",
  chosen: "rgb(20 21 32 / 0.085)",
  fill: "rgb(20 21 32 / 0.045)",
  fillOver: "rgb(20 21 32 / 0.085)",
  line: "rgb(20 21 32 / 0.085)",
  edge: "rgb(20 21 32 / 0.15)",
  twig: "rgb(20 21 32 / 0.2)",
  ink: ash.a950,
  body: ash.a800,
  quiet: ash.a600,
  faint: ash.a400,
  accent: smalt.s500,
  accentOver: smalt.s600,
  accentInk: smalt.s600,
  onAccent: ash.a0,
  key: ochre.o600,
  going: ochre.o600,
  ready: verdigris.v600,
  fault: madder.m600,
  shadow: "0 0 0 0.5px rgb(20 21 32 / 0.16), 0 8px 28px rgb(20 21 32 / 0.14), 0 2px 6px rgb(20 21 32 / 0.06)",
  lift: "0 0 0 0.5px rgb(20 21 32 / 0.14), 0 1px 1.5px rgb(20 21 32 / 0.06)",
  personInk: "0.45 0.12",
  personFill: "0.88 0.055",
});
