import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  chip: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    flex: "none",
    maxWidth: "100%",
    height: control.small,
    paddingInline: space.s8,
    borderRadius: corner.round,
    color: color.body,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    whiteSpace: "nowrap",
    outlineColor: color.accent,
    transitionProperty: "background-color, color, box-shadow",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  outline: { boxShadow: `inset 0 0 0 0.5px ${color.edge}`, color: color.quiet },
  fill: { backgroundColor: color.fill, boxShadow: `inset 0 0 0 0.5px ${color.line}` },
  /** In line with other words, until the pointer comes. */
  bare: { marginInline: "-8px", fontSize: size.text, height: control.row },
  press: {
    color: { default: color.body, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
  },
  pressFill: { backgroundColor: { default: color.fill, ":hover": color.fillOver } },
  none: { color: color.quiet },
  icon: { display: "grid", placeItems: "center", color: color.quiet },
  words: { overflow: "hidden", textOverflow: "ellipsis" },
});

interface Props {
  icon?: IconName | ReactElement;
  look?: "fill" | "outline" | "bare";
  /** For a value that nobody gave. */
  none?: boolean;
  onClick?: (() => void) | undefined;
  children?: ReactNode;
}

/** One value of one attribute, in a pill: a state, a lens, a person. */
export const Chip = ({ icon, look = "fill", none = false, onClick, children }: Props): ReactElement => {
  const inside = (
    <>
      {icon === undefined ? undefined : (
        <span {...stylex.props(styles.icon)}>{typeof icon === "string" ? <Icon name={icon} size={15} /> : icon}</span>
      )}
      {children === undefined ? undefined : <span {...stylex.props(styles.words)}>{children}</span>}
    </>
  );
  if (!onClick) return <span {...stylex.props(styles.chip, styles[look], none && styles.none)}>{inside}</span>;
  return (
    <button
      type="button"
      onClick={onClick}
      {...stylex.props(styles.chip, styles[look], styles.press, look === "fill" && styles.pressFill)}
    >
      {inside}
    </button>
  );
};

const dots = stylex.create({
  stack: { display: "inline-flex", alignItems: "center" },
  dot: { width: "9px", height: "9px", borderRadius: corner.round, flex: "none" },
  over: { marginLeft: "-3px", boxShadow: `0 0 0 1.5px ${color.sheet}` },
  tint: (paint: string) => ({ backgroundColor: paint }),
});

/** One dot of colour for each label, laid over each other. */
export const Dots = ({ colours }: { colours: readonly string[] }): ReactElement => (
  <span aria-hidden="true" {...stylex.props(dots.stack)}>
    {colours.map((paint, at) => (
      <i key={paint} {...stylex.props(dots.dot, at > 0 && dots.over, dots.tint(paint))} />
    ))}
  </span>
);
