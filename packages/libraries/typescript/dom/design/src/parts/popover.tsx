import { Popover } from "@base-ui/react/popover";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { space } from "../tokens.stylex.ts";
import { surface } from "./surface.ts";

const styles = stylex.create({ sheet: { width: "280px", padding: space.s8 } });

interface RootProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: ReactNode;
}

/** A small card that opens on a press and stays until a press elsewhere. Whoever holds it says when it is open. */
export const Root = ({ open, onOpenChange, children }: RootProps): ReactElement => (
  <Popover.Root
    open={open}
    onOpenChange={(next, { reason }) => {
      // The trigger decides for itself what a press on it does.
      if (reason !== "trigger-press") onOpenChange(next);
    }}
  >
    {children}
  </Popover.Root>
);

export const Trigger = ({ children }: { children: ReactElement }): ReactElement => (
  <Popover.Trigger render={children} />
);

interface ContentProps {
  side?: "top" | "bottom" | "left" | "right";
  children: ReactNode;
}

export const Content = ({ side = "top", children }: ContentProps): ReactElement => (
  <Popover.Portal>
    <Popover.Positioner side={side} sideOffset={8} collisionPadding={8} {...stylex.props(surface.above)}>
      <Popover.Popup {...stylex.props(surface.popup, styles.sheet)}>{children}</Popover.Popup>
    </Popover.Positioner>
  </Popover.Portal>
);
