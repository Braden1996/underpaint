import { Collapsible } from "@base-ui/react/collapsible";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useState } from "react";

import type { Progress } from "../icons/status.tsx";
import { color, corner, leading, size, space } from "../tokens.stylex.ts";
import { Adornment } from "./adornment.tsx";
import { Arrow } from "./tree.tsx";

const TINT = {
  idea: color.quiet,
  waiting: color.quiet,
  going: color.going,
  ready: color.ready,
  done: color.accentInk,
  fault: color.fault,
} as const;

const styles = stylex.create({
  group: { paddingBottom: space.s2 },
  head: {
    position: "sticky",
    top: 0,
    zIndex: 2,
    /** As wide as the rows and with no round corners, so that nothing shows beside it while they go under it. */
    backgroundColor: color.sheet,
  },
  plate: {
    display: "flex",
    alignItems: "center",
    height: "36px",
    borderRadius: corner.row,
    backgroundColor: color.card,
  },
  tint: (hue: string) => ({
    backgroundImage: `linear-gradient(90deg, color-mix(in oklab, ${hue} 7%, transparent), transparent 70%)`,
  }),
  name: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "1",
    height: "100%",
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    color: color.ink,
    outlineColor: color.accent,
    outlineOffset: "-2px",
  },
  arrow: { display: "grid", placeItems: "center", width: "16px", color: color.faint },
  icon: { display: "grid" },
  detail: {
    flex: "1",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    fontWeight: 400,
    color: color.quiet,
    fontVariantNumeric: "tabular-nums",
  },
  end: { display: "flex", alignItems: "center", gap: space.s8, flex: "none", paddingRight: space.s8 },
});

interface Props {
  title: string;
  icon: ReactNode;
  /** The colour of the state that all of them share. */
  tone?: Progress;
  /** More about all of them, in quiet words after the name. */
  detail?: ReactNode;
  /** At the right, with buttons of its own. */
  end?: ReactNode;
  children: ReactNode;
}

/** Rows that have something in common, under a line that says what. It stays at the top while its rows go under it, so the page that holds it has no fade there. */
export const Group = ({ title, icon, tone = "waiting", detail, end, children }: Props): ReactElement => {
  const [open, fold] = useState(true);
  return (
    <Collapsible.Root open={open} onOpenChange={fold} {...stylex.props(styles.group)}>
      <div {...stylex.props(styles.head)}>
        <h2 {...stylex.props(styles.plate, styles.tint(TINT[tone]))}>
          <Collapsible.Trigger {...stylex.props(styles.name)}>
            <span {...stylex.props(styles.arrow)}>
              <Arrow open={open} />
            </span>
            <span {...stylex.props(styles.icon)}>
              <Adornment room={20}>{icon}</Adornment>
            </span>
            {title}
            <span {...stylex.props(styles.detail)}>{detail}</span>
          </Collapsible.Trigger>
          <span {...stylex.props(styles.end)}>{end}</span>
        </h2>
      </div>
      <Collapsible.Panel>{children}</Collapsible.Panel>
    </Collapsible.Root>
  );
};
