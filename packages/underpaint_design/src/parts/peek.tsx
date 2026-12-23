import { Tooltip } from "@base-ui/react/tooltip";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { corner, space } from "../tokens.stylex.ts";
import { surface } from "./surface.ts";

const styles = stylex.create({
  card: { width: "264px", padding: space.s8, borderRadius: corner.float, pointerEvents: "none" },
});

/** A card that shows what a small mark stands for, while the pointer is on it. */
export const Peek = ({ mark, children }: { mark: ReactElement; children: ReactNode }): ReactElement => (
  <Tooltip.Root disableHoverablePopup>
    <Tooltip.Trigger delay={80} render={mark} />
    <Tooltip.Portal>
      <Tooltip.Positioner sideOffset={8} {...stylex.props(surface.above)}>
        <Tooltip.Popup {...stylex.props(surface.popup, styles.card)}>{children}</Tooltip.Popup>
      </Tooltip.Positioner>
    </Tooltip.Portal>
  </Tooltip.Root>
);
