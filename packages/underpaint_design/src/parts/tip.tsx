import { Tooltip } from "@base-ui/react/tooltip";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, corner, leading, size, space } from "../tokens.stylex.ts";
import { Hotkey } from "./hotkey.tsx";
import { surface } from "./surface.ts";

const styles = stylex.create({
  tip: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    minHeight: "28px",
    paddingBlock: space.s4,
    paddingInline: space.s8,
    borderRadius: corner.row,
    color: color.ink,
    fontSize: size.small,
    lineHeight: leading.small,
  },
  card: { width: "264px", padding: space.s8, pointerEvents: "none" },
});

type Side = "top" | "bottom" | "left" | "right";

interface TipProps {
  /** What it does, in two or three words. */
  label: ReactNode;
  hotkey?: string | undefined;
  side?: Side;
  /** The one thing that the tip is about. */
  children: ReactElement;
}

/** Says what a button does, while the pointer rests on it. */
export const Tip = ({ label, hotkey, side = "bottom", children }: TipProps): ReactElement => (
  <Tooltip.Root>
    <Tooltip.Trigger render={children} />
    <Tooltip.Portal>
      <Tooltip.Positioner side={side} sideOffset={6} {...stylex.props(surface.above)}>
        <Tooltip.Popup {...stylex.props(surface.popup, styles.tip)}>
          {label}
          {hotkey === undefined ? undefined : <Hotkey boxed>{hotkey}</Hotkey>}
        </Tooltip.Popup>
      </Tooltip.Positioner>
    </Tooltip.Portal>
  </Tooltip.Root>
);

interface PeekProps {
  /** What the card shows. */
  card: ReactNode;
  side?: Side;
  /** Milliseconds before it comes. */
  delay?: number;
  /** No card, for as long as something else stands beside it. */
  off?: boolean;
  children: ReactElement;
}

/** Shows what a small thing stands for, as a card beside it. */
export const Peek = ({ card, side = "top", delay = 80, off = false, children }: PeekProps): ReactElement => (
  <Tooltip.Root disableHoverablePopup disabled={off}>
    <Tooltip.Trigger delay={delay} render={children} />
    <Tooltip.Portal>
      <Tooltip.Positioner side={side} sideOffset={8} collisionPadding={8} {...stylex.props(surface.above)}>
        <Tooltip.Popup {...stylex.props(surface.popup, styles.card)}>{card}</Tooltip.Popup>
      </Tooltip.Positioner>
    </Tooltip.Portal>
  </Tooltip.Root>
);
