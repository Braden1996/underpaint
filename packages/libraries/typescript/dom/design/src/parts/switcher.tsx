import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { type Adorned, Adornment } from "./adornment.tsx";

const styles = stylex.create({
  root: { display: "flex", alignItems: "center", gap: space.s4, overflowX: "auto", scrollbarWidth: "none" },
  one: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    flex: "none",
    height: { default: control.row, [media.finger]: control.finger },
    paddingInline: "10px",
    borderRadius: corner.round,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    boxShadow: `inset 0 0 0 0.5px ${color.edge}`,
    outlineColor: color.accent,
    transitionProperty: "background-color, color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  led: { paddingLeft: space.s6 },
  on: { color: color.ink, backgroundColor: { default: color.chosen, ":hover": color.chosen } },
  count: { color: color.quiet, fontWeight: 450, fontVariantNumeric: "tabular-nums" },
});

export interface View<Value extends string> {
  value: Value;
  name: string;
  icon?: Adorned;
  /** How much is in it. */
  count?: number;
}

interface Props<Value extends string> {
  label: string;
  of: readonly View<Value>[];
  value: Value;
  onChange: (value: Value) => void;
}

/** The views of one page, as pills in a row. */
export const Switcher = <Value extends string>({ label, of, value, onChange }: Props<Value>): ReactElement => (
  <div role="tablist" aria-label={label} {...stylex.props(styles.root)}>
    {of.map((one) => (
      <button
        key={one.value}
        type="button"
        role="tab"
        aria-selected={one.value === value}
        onClick={() => {
          onChange(one.value);
        }}
        {...stylex.props(styles.one, one.icon !== undefined && styles.led, one.value === value && styles.on)}
      >
        {one.icon === undefined ? undefined : <Adornment room={18} of={one.icon} />}
        {one.name}
        {one.count === undefined ? undefined : <span {...stylex.props(styles.count)}>{one.count}</span>}
      </button>
    ))}
  </div>
);
