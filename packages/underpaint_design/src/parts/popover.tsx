import { Popover as Base } from "@base-ui/react/popover";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, size, space } from "../tokens.stylex.ts";
import { surface } from "./surface.ts";

const styles = stylex.create({
  trigger: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s4,
    flex: "none",
    height: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: color.fault,
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.ink,
  },
  popup: { width: "min(340px, calc(100vw - 16px))", maxHeight: "50vh", overflowY: "auto" },
});

/** A short list behind a button in the colour of a fault. */
export const Alert = (props: { icon: IconName; label: string; children: ReactNode }): ReactElement => (
  <Base.Root>
    <Base.Trigger {...stylex.props(styles.trigger)}>
      <Icon name={props.icon} />
      {props.label}
    </Base.Trigger>
    <Base.Portal>
      <Base.Positioner sideOffset={6} align="end" {...stylex.props(surface.above)}>
        <Base.Popup {...stylex.props(surface.popup, styles.popup)}>{props.children}</Base.Popup>
      </Base.Positioner>
    </Base.Portal>
  </Base.Root>
);
