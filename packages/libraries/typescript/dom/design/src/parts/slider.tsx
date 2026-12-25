import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: {
    width: "88px",
    height: "20px",
    margin: 0,
    appearance: "none",
    borderRadius: corner.round,
    outlineColor: color.accent,
    cursor: "pointer",
    backgroundColor: "transparent",
    backgroundImage: `linear-gradient(${color.chosen}, ${color.chosen})`,
    backgroundSize: "100% 4px",
    backgroundPosition: "50% 50%",
    backgroundRepeat: "no-repeat",
    "::-webkit-slider-thumb": {
      appearance: "none",
      width: "14px",
      height: "14px",
      borderRadius: "50%",
      backgroundColor: color.ink,
    },
    "::-moz-range-thumb": {
      width: "14px",
      height: "14px",
      borderWidth: 0,
      borderRadius: "50%",
      backgroundColor: color.ink,
    },
  },
});

interface Props {
  label: string;
  from: number;
  to: number;
  value: number;
  onChange: (value: number) => void;
}

/** A number between two others, where only more or less matters. */
export const Slider = ({ label, from, to, value, onChange }: Props): ReactElement => (
  <input
    type="range"
    aria-label={label}
    title={label}
    min={from}
    max={to}
    value={value}
    onChange={(event) => {
      onChange(Number(event.target.value));
    }}
    onPointerUp={(event) => {
      // The arrow keys belong to the film again.
      event.currentTarget.blur();
    }}
    {...stylex.props(styles.root)}
  />
);
