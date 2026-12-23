import { Tooltip } from "@base-ui/react/tooltip";
import * as stylex from "@stylexjs/stylex";
import type { ComponentProps, ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { Hotkey } from "./hotkey.tsx";

const styles = stylex.create({
  base: {
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    gap: space.s6,
    flex: "none",
    height: { default: control.row, [media.finger]: control.finger },
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: { default: color.body, ":hover": color.ink, ":disabled": color.faint },
    transitionProperty: "background-color, color",
    transitionDuration: motion.quick,
    outlineOffset: "-2px",
    outlineColor: color.ink,
  },
  plain: { backgroundColor: { default: "transparent", ":hover": color.hover, ":disabled": "transparent" } },
  on: { backgroundColor: color.chosen, color: color.ink },
  filled: {
    backgroundColor: { default: color.action, ":hover": color.ink },
    color: { default: color.onAction, ":hover": color.onAction },
  },
  words: { paddingInline: space.s8 },
  square: { width: { default: control.row, [media.finger]: control.finger } },
  round: { borderRadius: corner.round },
  tip: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    paddingBlock: space.s4,
    paddingInline: space.s8,
    borderRadius: corner.row,
    backgroundColor: color.float,
    boxShadow: color.shadow,
    color: color.ink,
    fontSize: size.note,
    lineHeight: leading.note,
  },
  above: { zIndex: 40 },
});

type Native = Pick<ComponentProps<"button">, "onClick" | "disabled" | "ref">;

interface ButtonProps extends Native {
  icon?: IconName;
  look?: "plain" | "filled";
  pressed?: boolean;
  children: ReactNode;
}

export const Button = ({ icon, look = "plain", pressed, children, ...native }: ButtonProps): ReactElement => (
  <button
    type="button"
    aria-pressed={pressed}
    {...native}
    {...stylex.props(styles.base, styles[look], styles.words, pressed === true && styles.on)}
  >
    {icon ? <Icon name={icon} /> : undefined}
    {children}
  </button>
);

interface IconButtonProps extends Native {
  icon: IconName;
  /** What it does. It is read aloud, and shown under the pointer. */
  label: string;
  /** The key that does the same. */
  hotkey?: string;
  look?: "plain" | "filled";
  pressed?: boolean;
  round?: boolean;
}

export const IconButton = (props: IconButtonProps): ReactElement => {
  const { icon, label, hotkey, look = "plain", pressed, round = false, ...native } = props;
  return (
    <Tooltip.Root>
      <Tooltip.Trigger
        type="button"
        aria-label={label}
        aria-pressed={pressed}
        {...native}
        {...stylex.props(
          styles.base,
          styles[look],
          styles.square,
          round && styles.round,
          pressed === true && styles.on,
        )}
      >
        <Icon name={icon} />
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Positioner sideOffset={6} {...stylex.props(styles.above)}>
          <Tooltip.Popup {...stylex.props(styles.tip)}>
            {label}
            {hotkey === undefined ? undefined : <Hotkey>{hotkey}</Hotkey>}
          </Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
};
