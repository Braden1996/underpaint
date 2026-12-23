import * as stylex from "@stylexjs/stylex";
import {
  Children,
  createContext,
  type PointerEvent,
  type ReactElement,
  type ReactNode,
  use,
  useRef,
  useState,
} from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  strip: { display: "flex", alignItems: "center", gap: space.s2, flex: "1" },
  tab: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    flex: "1",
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
  slot: { display: "flex", flex: "0 1 200px", touchAction: "none" },
  /** Moves out of the way of the tab that is dragged. */
  aside: (pixels: number) => ({
    translate: `${pixels}px 0`,
    transitionProperty: "translate",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
  }),
  held: (pixels: number) => ({
    translate: `${pixels}px 0`,
    zIndex: 2,
    position: "relative",
    borderRadius: corner.row,
    backgroundColor: color.frame,
  }),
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

interface Drag {
  /** The tab that is held, the place where it would land, and how far it was dragged. */
  from: number;
  to: number;
  pixels: number;
  /** How far the others make way. */
  wide: number;
}

interface RootProps {
  label: string;
  /** A tab was dragged from one place to another. */
  onMove: (from: number, to: number) => void;
  /** After the last tab. */
  end?: ReactNode;
  children: ReactNode;
}

/** Whether a drag just ended, so that the press which ended it opens nothing. */
const Dragged = createContext<{ current: boolean }>({ current: false });

/** The pages that are open, above the page itself. A tab can be dragged to another place. */
export const Root = ({ label, onMove, end, children }: RootProps): ReactElement => {
  const [drag, hold] = useState<Drag>();
  const start = useRef<{ x: number; index: number; boxes: DOMRect[] }>(undefined);
  const dragged = useRef(false);
  const move = (event: PointerEvent): void => {
    const { x, index, boxes } = start.current ?? {};
    const own = boxes?.at(index ?? 0);
    if (x === undefined || index === undefined || !boxes || !own) return;
    const pixels = event.clientX - x;
    if (!drag && Math.abs(pixels) < 5) return;
    if (!drag) event.currentTarget.setPointerCapture(event.pointerId);
    dragged.current = true;
    const middle = own.left + own.width / 2 + pixels;
    const passed = boxes.filter((box, at) => at !== index && box.left + box.width / 2 < middle).length;
    hold({ from: index, to: passed, pixels, wide: own.width + 2 });
  };
  const drop = (): void => {
    start.current = undefined;
    if (drag && drag.from !== drag.to) onMove(drag.from, drag.to);
    hold(undefined);
  };
  return (
    <Dragged value={dragged}>
      <div role="group" aria-label={label} {...stylex.props(styles.strip)}>
        {Children.toArray(children).map((tab, index) => (
          <div
            key={typeof tab === "object" && "key" in tab ? tab.key : index}
            onPointerDown={(event) => {
              dragged.current = false;
              if (event.button !== 0) return;
              const all = [...(event.currentTarget.parentElement?.querySelectorAll(":scope > [data-tab]") ?? [])];
              start.current = { x: event.clientX, index, boxes: all.map((one) => one.getBoundingClientRect()) };
            }}
            onPointerMove={move}
            onPointerUp={drop}
            onPointerCancel={drop}
            data-tab
            {...stylex.props(
              styles.slot,
              drag && (drag.from === index ? styles.held(drag.pixels) : styles.aside(shiftOf(drag, index))),
            )}
          >
            {tab}
          </div>
        ))}
        {end}
      </div>
    </Dragged>
  );
};

/** How far a tab stands from its own place while one is dragged. */
const shiftOf = ({ from, to, pixels, wide }: Drag, index: number): number => {
  if (index === from) return pixels;
  if (index > from && index <= to) return -wide;
  return index < from && index >= to ? wide : 0;
};

interface TabProps {
  icon: IconName | ReactElement;
  current: boolean;
  onClick: () => void;
  /** Without it the tab stays. */
  onClose?: (() => void) | undefined;
  children: string;
}

export const Tab = ({ icon, current, onClick, onClose, children }: TabProps): ReactElement => {
  const dragged = use(Dragged);
  return (
    <div {...stylex.props(styles.tab, current && styles.on)}>
      <button
        type="button"
        aria-current={current ? "page" : undefined}
        onClick={() => {
          if (!dragged.current) onClick();
        }}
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
};
