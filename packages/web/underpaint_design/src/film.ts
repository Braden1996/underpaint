import * as stylex from "@stylexjs/stylex";

import { color } from "./tokens.stylex.ts";

/** Buttons and words that lie on the film itself. They are bright in both themes, because the film brings its own dark. */
export const onFilm = stylex.createTheme(color, {
  ink: "#fff",
  body: "rgb(255 255 255 / 0.92)",
  quiet: "rgb(255 255 255 / 0.78)",
  faint: "rgb(255 255 255 / 0.55)",
  hover: "rgb(255 255 255 / 0.12)",
  chosen: "rgb(255 255 255 / 0.18)",
  fill: "rgb(255 255 255 / 0.12)",
  fillOver: "rgb(255 255 255 / 0.2)",
  lift: "none",
});
