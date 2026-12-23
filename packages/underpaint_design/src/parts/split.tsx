import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";
import { Group, Panel, Separator } from "react-resizable-panels";

import { color, motion } from "../tokens.stylex.ts";

const styles = stylex.create({
  bar: {
    position: "relative",
    flex: "none",
    backgroundColor: { default: color.line, ":is([data-separator='hover'], [data-separator='active'])": color.accent },
    transitionProperty: "background-color",
    transitionDuration: motion.leave,
    outline: "none",
  },
  upright: { width: "1px" },
  flat: { height: "1px" },
});

export interface Part {
  id: string;
  /** Pixels. The part without them gets what is left. */
  size?: number;
  least?: number;
  most?: number;
  content: ReactNode;
}

/** Parts beside or above each other, with an edge between them that can be dragged. */
export const Split = ({ upright = false, parts }: { upright?: boolean; parts: readonly Part[] }): ReactElement => (
  <Group orientation={upright ? "vertical" : "horizontal"}>
    {parts.flatMap(({ id, size, least, most, content }, index) => [
      ...(index === 0
        ? []
        : [<Separator key={`${id}-edge`} {...stylex.props(styles.bar, upright ? styles.flat : styles.upright)} />]),
      <Panel
        key={id}
        id={id}
        {...(size === undefined ? {} : { defaultSize: size, groupResizeBehavior: "preserve-pixel-size" as const })}
        {...(least === undefined ? {} : { minSize: least })}
        {...(most === undefined ? {} : { maxSize: most })}
        style={{ overflow: "hidden" }}
      >
        {content}
      </Panel>,
    ])}
  </Group>
);
