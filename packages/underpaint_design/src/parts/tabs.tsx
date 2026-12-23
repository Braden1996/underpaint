import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  strip: { display: "flex", alignItems: "center", gap: space.s2, flex: "1" },
  tab: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    flex: "0 1 200px",
    minWidth: "40px",
    height: control.row,
    borderRadius: corner.row,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    transitionProperty: "background-color, color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  on: { color: color.ink, backgroundColor: { default: color.chosen, ":hover": color.chosen } },
  open: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "1",
    height: "100%",
    paddingInline: space.s8,
    borderRadius: corner.row,
    outlineColor: color.accent,
    outlineOffset: "-2px",
  },
  lead: { display: "grid", placeItems: "center", flex: "none", width: "16px" },
  words: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  close: {
    display: "grid",
    placeItems: "center",
    position: "absolute",
    right: space.s4,
    width: "20px",
    height: "20px",
    borderRadius: "5px",
    color: color.quiet,
    backgroundColor: { default: color.float, ":hover": color.edge },
    opacity: { default: 0, ":focus-visible": 1, ":is(div:hover > *)": 1 },
    outlineColor: color.accent,
  },
});

/** The pages that are open, above the page itself. */
export const Root = ({ label, children }: { label: string; children: ReactNode }): ReactElement => (
  <div role="group" aria-label={label} {...stylex.props(styles.strip)}>
    {children}
  </div>
);

interface TabProps {
  icon: IconName | ReactElement;
  current: boolean;
  onClick: () => void;
  /** Without it the tab stays. */
  onClose?: (() => void) | undefined;
  children: string;
}

export const Tab = ({ icon, current, onClick, onClose, children }: TabProps): ReactElement => (
  <div {...stylex.props(styles.tab, current && styles.on)}>
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      onClick={onClick}
      onAuxClick={(event) => {
        if (event.button === 1) onClose?.();
      }}
      {...stylex.props(styles.open)}
    >
      <span {...stylex.props(styles.lead)}>{typeof icon === "string" ? <Icon name={icon} /> : icon}</span>
      <span {...stylex.props(styles.words)}>{children}</span>
    </button>
    {onClose ? (
      <button type="button" aria-label={`Close ${children}`} onClick={onClose} {...stylex.props(styles.close)}>
        <Icon name="close" size={12} />
      </button>
    ) : undefined}
  </div>
);
