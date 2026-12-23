import * as stylex from "@stylexjs/stylex";

import { earth, madder, ochre } from "./palette.stylex.ts";
import { color } from "./tokens.stylex.ts";

export const light = stylex.createTheme(color, {
  desk: earth.e100,
  sheet: earth.e0,
  float: earth.e0,
  well: earth.e975,
  hover: "rgb(20 30 18 / 0.045)",
  chosen: "rgb(20 30 18 / 0.085)",
  line: "rgb(20 30 18 / 0.085)",
  edge: "rgb(20 30 18 / 0.15)",
  ink: earth.e950,
  body: earth.e700,
  quiet: earth.e600,
  faint: earth.e400,
  key: ochre.o600,
  fault: madder.m700,
  action: earth.e950,
  onAction: earth.e0,
  shadow: "0 0 0 1px rgb(20 30 18 / 0.09), 0 12px 32px rgb(20 30 18 / 0.16), 0 2px 6px rgb(20 30 18 / 0.08)",
  personInk: "0.45 0.12",
  personFill: "0.88 0.055",
});
