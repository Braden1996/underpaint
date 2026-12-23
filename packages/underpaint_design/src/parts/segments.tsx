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
}

/** One of a few that are all in sight. */
export const Segments = <Value extends string>(props: Props<Value>): ReactElement => {
  const { label, of, value, onChange, hotkey } = props;
  return (
    <div role="group" aria-label={label} {...stylex.props(styles.root)}>
      {of.map((one) => (
        <Tip key={one.value} label={one.tip} hotkey={hotkey}>
          <button
            type="button"
            aria-label={one.name}
            aria-pressed={one.value === value}
            onClick={() => {
              onChange(one.value);
            }}
            {...stylex.props(styles.one, one.value === value && styles.on)}
          >
            <Icon name={one.icon} />
            <span {...stylex.props(styles.name, one.value === value && styles.named)}>{one.name}</span>
          </button>
        </Tip>
      ))}
    </div>
  );
};
