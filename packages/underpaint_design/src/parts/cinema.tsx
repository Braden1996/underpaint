import { Dialog } from "@base-ui/react/dialog";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useRef } from "react";

import { color, corner, media, motion, space } from "../tokens.stylex.ts";
import { Scroll } from "./scroll.tsx";

/** What stands round the picture: the head, the clock, and enough of the facts to see that they are there. */
const REST = 330;

const styles = stylex.create({
  back: {
    position: "fixed",
    inset: 0,
    zIndex: 32,
    backgroundColor: color.curtain,
    backdropFilter: "blur(10px)",
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "opacity",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
  },
  window: {
    position: "fixed",
    zIndex: 33,
    inset: { default: "24px", [media.phone]: 0 },
    maxWidth: "1360px",
    marginInline: "auto",
    display: "flex",
    flexDirection: "column",
    overflow: "hidden",
    borderRadius: { default: "16px", [media.phone]: 0 },
    backgroundColor: color.sheet,
    boxShadow: color.shadow,
    outline: "none",
    transformOrigin: "50% 60%",
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    scale: { default: "1", ":is([data-starting-style], [data-ending-style])": "0.97" },
    transitionProperty: "opacity, scale",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
  head: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "none",
    height: "48px",
    paddingLeft: space.s16,
    paddingRight: space.s8,
  },
  name: { display: "flex", alignItems: "center", gap: space.s8, flex: "1", minWidth: 0, overflow: "hidden" },
  side: { display: "flex", alignItems: "center", gap: space.s4, flex: "none" },
  screen: (shape: number) => ({
    flex: "none",
    width: "100%",
    height: `min(calc(100dvh - 48px - ${REST}px), calc(min(100vw - 48px, 1360px) / ${shape}))`,
    minHeight: "180px",
    backgroundColor: "#000",
  }),
  bar: { flex: "none", paddingInline: space.s16 },
  facts: {
    display: "grid",
    gridTemplateColumns: { default: "repeat(auto-fit, minmax(min(300px, 100%), 1fr))" },
    alignItems: "start",
    gap: space.s8,
    padding: space.s16,
    paddingTop: space.s8,
  },
  wide: { gridColumn: "1 / -1", borderRadius: corner.row },
});

interface Props {
  open: boolean;
  onClose: () => void;
  /** Read aloud when it opens. */
  label: string;
  children: ReactNode;
}

/** A window over the whole desk with one picture in it. A press beside it closes it. */
export const Root = ({ open, onClose, label, children }: Props): ReactElement => {
  // The keys belong to the film, so no button is chosen when it opens.
  const popup = useRef<HTMLDivElement>(null);
  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <Dialog.Portal>
        <Dialog.Backdrop {...stylex.props(styles.back)} />
        <Dialog.Popup ref={popup} initialFocus={popup} aria-label={label} data-cinema {...stylex.props(styles.window)}>
          {children}
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  );
};

/** What is showing, and at the right what can be done with it. */
export const Head = ({ end, children }: { end: ReactNode; children: ReactNode }): ReactElement => (
  <header {...stylex.props(styles.head)}>
    <div {...stylex.props(styles.name)}>{children}</div>
    <div {...stylex.props(styles.side)}>{end}</div>
  </header>
);

/** The picture, as large as the window allows with the facts still in sight. */
export const Screen = ({ shape, children }: { shape: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.screen(shape))}>{children}</div>
);

/** The line of the film and its buttons. */
export const Bar = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.bar)}>{children}</div>
);

/** Cards under the picture, beside each other. */
export const Facts = ({ children }: { children: ReactNode }): ReactElement => (
  <Scroll>
    <div {...stylex.props(styles.facts)}>{children}</div>
  </Scroll>
);

/** A card as wide as the window. */
export const Wide = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.wide)}>{children}</div>
);
