import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, type ReactNode, useRef } from "react";

import { color, corner, motion, space } from "../tokens.stylex.ts";
import { Hotkey } from "./hotkey.tsx";
import { Tip } from "./tip.tsx";

const LEAST = 200;
const MOST = 360;

const styles = stylex.create({
  root: { display: "flex", height: "100dvh", overflow: "hidden", backgroundColor: color.frame },
  side: (width: number) => ({ width: `${width}px`, flex: "none" }),
  main: { position: "relative", display: "flex", flexDirection: "column", flex: "1", paddingRight: space.s8 },
  alone: { paddingLeft: space.s8 },
  /** Without the sidebar the buttons of a Mac window stand at the start of the strip. */
  first: { paddingLeft: { default: 0, ":is([data-system=macos]:not([data-full]) *)": "76px" } },
  strip: { display: "flex", alignItems: "center", gap: space.s2, flex: "none", height: "44px" },
  page: {
    display: "flex",
    flexDirection: "column",
    flex: "1",
    minHeight: 0,
    marginBottom: space.s8,
    borderRadius: corner.sheet,
    overflow: "hidden",
    backgroundColor: color.sheet,
    boxShadow: `0 0 0 0.5px ${color.edge}, 0 1px 2px rgb(0 0 0 / 0.2)`,
  },
  edge: {
    position: "absolute",
    zIndex: 5,
    top: "52px",
    bottom: "16px",
    left: "-5px",
    width: "9px",
    cursor: "col-resize",
    touchAction: "none",
    outline: "none",
    "::after": {
      content: "''",
      position: "absolute",
      insetBlock: 0,
      left: "4px",
      width: "1.5px",
      borderRadius: corner.round,
      backgroundColor: { default: "transparent", ":is(button:hover, button:focus-visible)": color.accent },
      transitionProperty: "background-color",
      transitionDuration: motion.leave,
    },
  },
  how: { display: "grid", rowGap: space.s2 },
  line: { display: "flex", alignItems: "center", gap: space.s8 },
  quiet: { color: color.quiet },
});

interface Props {
  /** What stands at the left, or nothing while it is folded away. */
  side: ReactNode;
  /** The pages that are open, above the page. */
  strip: ReactNode;
  width: number;
  onWidth: (width: number) => void;
  onFold: () => void;
  children: ReactNode;
}

/** The window: a dark ground with the sidebar on it, and the page as one sheet let into it. */
export const Root = ({ side, strip, width, onWidth, onFold, children }: Props): ReactElement => (
  <div {...stylex.props(styles.root)}>
    {side ? <div {...stylex.props(styles.side(width))}>{side}</div> : undefined}
    <div {...stylex.props(styles.main, !side && styles.alone)}>
      {side ? <Edge width={width} onWidth={onWidth} onFold={onFold} /> : undefined}
      <div data-tauri-drag-region="deep" {...stylex.props(styles.strip, !side && styles.first)}>
        {strip}
      </div>
      <main {...stylex.props(styles.page)}>{children}</main>
    </div>
  </div>
);

/** Between the sidebar and the page. A drag makes the sidebar wider, and a click folds it away. */
const Edge = ({ width, onWidth, onFold }: Pick<Props, "width" | "onWidth" | "onFold">): ReactElement => {
  const from = useRef({ x: 0, width: 0, moved: false });
  const drag = (event: PointerEvent): void => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const { x, width: first } = from.current;
    if (Math.abs(event.clientX - x) > 3) from.current.moved = true;
    if (from.current.moved) onWidth(Math.min(MOST, Math.max(LEAST, first + event.clientX - x)));
  };
  return (
    <Tip
      side="right"
      label={
        <span {...stylex.props(styles.how)}>
          <span>
            Drag <span {...stylex.props(styles.quiet)}>to resize</span>
          </span>
          <span {...stylex.props(styles.line)}>
            <span>
              Click <span {...stylex.props(styles.quiet)}>to fold away</span>
            </span>
            <Hotkey boxed>[</Hotkey>
          </span>
        </span>
      }
    >
      <button
        type="button"
        aria-label="Fold the sidebar away"
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          from.current = { x: event.clientX, width, moved: false };
        }}
        onPointerMove={drag}
        onClick={() => {
          if (!from.current.moved) onFold();
        }}
        {...stylex.props(styles.edge)}
      />
    </Tip>
  );
};
