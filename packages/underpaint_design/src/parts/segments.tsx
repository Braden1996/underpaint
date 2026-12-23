import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { Tip } from "./tip.tsx";

const styles = stylex.create({
  root: {
    display: "inline-flex",
    alignItems: "center",
    gap: "1px",
    flex: "none",
    padding: "2px",
    borderRadius: corner.round,
    backgroundColor: color.fill,
    boxShadow: `inset 0 0 0 0.5px ${color.line}`,
  },
  one: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    height: { default: control.small, [media.finger]: "40px" },
    paddingLeft: space.s8,
    paddingRight: "10px",
    borderRadius: corner.round,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: { default: color.quiet, ":hover": color.ink },
    outlineColor: color.accent,
    transitionProperty: "background-color, color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  /** On a phone only the chosen one says its name. */
  name: { display: { default: "inline", [media.phone]: "none" } },
  named: { display: "inline" },
  /** In the head of a card there is room for icons only. */
  tight: { backgroundColor: "transparent", boxShadow: "none", padding: 0 },
  bare: { height: { default: "22px", [media.finger]: "40px" }, paddingInline: "4px", borderRadius: "6px" },
  hush: { display: "none" },
  on: { color: color.ink, backgroundColor: color.fillOver, boxShadow: color.lift },
});

export interface Segment<Value extends string> {
  value: Value;
  name: string;
  icon: IconName;
  /** What it is good for, under the pointer. */
  tip: string;
}

interface Props<Value extends string> {
  label: string;
  of: readonly Segment<Value>[];
  value: Value;
  onChange: (value: Value) => void;
  /** The key that goes on to the next one. */
  hotkey?: string;
  /** Shows the icons without their names. */
  small?: boolean;
}

/** One of a few that are all in sight. */
export const Segments = <Value extends string>(props: Props<Value>): ReactElement => {
  const { label, of, value, onChange, hotkey, small = false } = props;
  return (
    <div role="group" aria-label={label} {...stylex.props(styles.root, small && styles.tight)}>
      {of.map((one) => (
        <Tip key={one.value} label={one.tip} hotkey={hotkey}>
          <button
            type="button"
            aria-label={one.name}
            aria-pressed={one.value === value}
            onClick={() => {
              onChange(one.value);
            }}
            {...stylex.props(styles.one, small && styles.bare, one.value === value && styles.on)}
          >
            <Icon name={one.icon} size={small ? 14 : 16} />
            <span {...stylex.props(styles.name, one.value === value && styles.named, small && styles.hush)}>
              {one.name}
            </span>
          </button>
        </Tip>
      ))}
    </div>
  );
};
