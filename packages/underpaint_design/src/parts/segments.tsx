import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  group: {
    display: "inline-flex",
    flex: "none",
    gap: space.s2,
    padding: space.s2,
    borderRadius: corner.row,
    backgroundColor: color.hover,
  },
  floating: { backgroundColor: color.float, boxShadow: color.shadow },
  one: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    height: { default: control.small, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.small,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: { default: color.quiet, ":hover": color.ink },
    transitionProperty: "background-color, color",
    transitionDuration: motion.quick,
    outlineColor: color.ink,
  },
  on: { backgroundColor: color.chosen, color: color.ink },
  words: { display: { default: "inline", [media.phone]: "none" } },
});

interface Props<Value extends string> {
  label: string;
  value: Value;
  /** Over a picture, so it brings its own ground. */
  floating?: boolean;
  choices: readonly { value: Value; label: string; icon: IconName }[];
  onChange: (value: Value) => void;
}

/** One of two or three, all in sight. */
export const Segments = <Value extends string>(props: Props<Value>): ReactElement => {
  const { label, value, floating = false, choices, onChange } = props;
  return (
    <div role="group" aria-label={label} {...stylex.props(styles.group, floating && styles.floating)}>
      {choices.map((choice) => (
        <button
          key={choice.value}
          type="button"
          aria-label={choice.label}
          aria-pressed={choice.value === value}
          onClick={() => {
            onChange(choice.value);
          }}
          {...stylex.props(styles.one, choice.value === value && styles.on)}
        >
          <Icon name={choice.icon} />
          <span {...stylex.props(!floating && styles.words)}>{choice.label}</span>
        </button>
      ))}
    </div>
  );
};
