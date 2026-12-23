import * as stylex from "@stylexjs/stylex";
import type { ComponentProps, ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { Tip } from "./tip.tsx";

const styles = stylex.create({
  base: {
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    gap: space.s6,
    flex: "none",
    borderRadius: corner.round,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    whiteSpace: "nowrap",
    transitionProperty: "background-color, color, box-shadow",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
    outlineOffset: "1px",
    outlineColor: color.accent,
  },
  row: { height: { default: control.row, [media.finger]: control.finger } },
  small: { height: { default: control.small, [media.finger]: control.finger } },
  /** Nothing but its words until the pointer comes. */
  plain: {
    color: {
      default: color.quiet,
      ":hover": color.ink,
      ":is([data-popup-open])": color.ink,
      ":disabled": color.faint,
    },
    backgroundColor: {
      default: "transparent",
      ":hover": color.hover,
      ":is([data-popup-open])": color.chosen,
      ":disabled": "transparent",
    },
  },
  /** A quiet pill. */
  pill: {
    color: { default: color.quiet, ":hover": color.ink, ":is([data-popup-open])": color.ink },
    backgroundColor: { default: color.fill, ":hover": color.fillOver, ":is([data-popup-open])": color.fillOver },
    boxShadow: `inset 0 0 0 0.5px ${color.line}`,
  },
  /** The one thing to press. */
  filled: {
    color: color.onAccent,
    backgroundColor: { default: color.accent, ":hover": color.accentOver },
    boxShadow: "0 1px 1.5px rgb(0 0 0 / 0.25)",
  },
  /** Over a picture, so it brings its own ground. */
  floating: {
    color: { default: color.body, ":hover": color.ink },
    backgroundColor: { default: color.float, ":hover": color.card },
    boxShadow: color.shadow,
  },
  on: { color: color.ink, backgroundColor: { default: color.fillOver, ":hover": color.fillOver } },
  words: { paddingInline: space.s12 },
  led: { paddingLeft: space.s8 },
  trailed: { paddingRight: space.s8 },
  square: { width: { default: control.row, [media.finger]: control.finger } },
  squareSmall: { width: { default: control.small, [media.finger]: control.finger } },
  detail: { color: color.quiet },
});

type Look = "plain" | "pill" | "filled" | "floating";
type Native = Omit<ComponentProps<"button">, "className" | "style" | "children" | "color">;

interface ButtonProps extends Native {
  /** An icon by its name, or anything that stands in the place of one: a status, a face. */
  icon?: IconName | ReactElement;
  look?: Look;
  small?: boolean;
  /** For a button that is on or off, or one of a few. */
  pressed?: boolean;
  /** What the words are set to: "Tracks", "All". */
  detail?: ReactNode;
  /** Opens a menu, and shows it with a small arrow. */
  opens?: boolean;
  children: ReactNode;
}

export const Button = (props: ButtonProps): ReactElement => {
  const { icon, look = "pill", small = false, pressed, detail, opens = false, children, ...native } = props;
  return (
    <button
      type="button"
      aria-pressed={pressed}
      {...native}
      {...stylex.props(
        styles.base,
        small ? styles.small : styles.row,
        styles[look],
        styles.words,
        icon !== undefined && styles.led,
        opens && styles.trailed,
        pressed === true && styles.on,
      )}
    >
      {typeof icon === "string" ? <Icon name={icon} /> : icon}
      {children}
      {detail === undefined ? undefined : <span {...stylex.props(styles.detail)}>{detail}</span>}
      {opens ? <Icon name="chevron-down" size={14} /> : undefined}
    </button>
  );
};

interface IconButtonProps extends Native {
  icon: IconName;
  /** What it does. It is read aloud, and shown under the pointer. */
  label: string;
  /** The key that does the same. */
  hotkey?: string;
  look?: Look;
  small?: boolean;
  pressed?: boolean;
}

export const IconButton = (props: IconButtonProps): ReactElement => {
  const { icon, label, hotkey, look = "plain", small = false, pressed, ...native } = props;
  return (
    <Tip label={label} hotkey={hotkey}>
      <button
        type="button"
        aria-label={label}
        aria-pressed={pressed}
        {...native}
        {...stylex.props(
          styles.base,
          small ? [styles.small, styles.squareSmall] : [styles.row, styles.square],
          styles[look],
          pressed === true && styles.on,
        )}
      >
        <Icon name={icon} size={small ? 14 : 16} />
      </button>
    </Tip>
  );
};
