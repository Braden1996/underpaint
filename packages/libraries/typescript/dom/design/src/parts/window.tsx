import { Dialog } from "@base-ui/react/dialog";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useRef } from "react";

import { color, control, leading, media, motion, size, space } from "../tokens.stylex.ts";

/** What stands round a picture in a window: its head, its tabs, the clock, and the shelf under them. */
const REST = 396;

const rise = stylex.keyframes({
  from: { opacity: 0, transform: "translateY(18px) scale(0.985)" },
  to: { opacity: 1, transform: "none" },
});

const styles = stylex.create({
  back: {
    position: "fixed",
    inset: 0,
    zIndex: 32,
    backgroundColor: color.curtain,
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "opacity",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
  },
  /** Holds the pile. Over it there is room for the edges of the windows behind the one in front. */
  pile: {
    position: "fixed",
    zIndex: 33,
    top: { default: "52px", [media.phone]: "36px" },
    bottom: { default: "24px", [media.phone]: 0 },
    insetInline: { default: "24px", [media.phone]: 0 },
    maxWidth: "1240px",
    marginInline: "auto",
    outline: "none",
    opacity: { default: 1, ":is([data-ending-style])": 0 },
    transitionProperty: "opacity",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
  },
  window: {
    position: "absolute",
    inset: 0,
    display: "flex",
    flexDirection: "column",
    overflow: "hidden",
    borderRadius: { default: "14px", [media.phone]: "14px 14px 0 0" },
    backgroundColor: color.sheet,
    boxShadow: color.shadow,
    transformOrigin: "50% 0",
    animationName: rise,
    animationDuration: { default: motion.calm, [media.still]: "0ms" },
    animationTimingFunction: motion.out,
    transitionProperty: "transform, filter",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
  /** Each window behind is a little narrower and looks out a little further up. */
  behind: (deep: number) => ({
    transform: `translateY(${-13 * deep}px) scale(${1 - 0.03 * deep})`,
    filter: `brightness(${1 - 0.16 * deep})`,
  }),
  /** The edge that looks out. A press on it goes back to that window. */
  edge: { position: "absolute", zIndex: 40, top: 0, insetInline: 0, height: "18px", cursor: "pointer" },
  head: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "none",
    height: "48px",
    paddingLeft: space.s16,
    paddingRight: space.s8,
  },
  name: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "1",
    overflow: "hidden",
    fontSize: size.text,
    lineHeight: leading.text,
  },
  side: { display: "flex", alignItems: "center", gap: space.s4, flex: "none" },
  tabs: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    flex: "none",
    minHeight: control.bar,
    paddingInline: space.s12,
    borderBottomWidth: "1px",
    borderBottomStyle: "solid",
    borderBottomColor: color.line,
  },
  body: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  screen: (shape: number) => ({
    flex: "1 1 auto",
    minHeight: "160px",
    maxHeight: `max(calc(100dvh - ${REST}px), calc(min(100vw - 48px, 1240px) / ${shape}))`,
    padding: space.s8,
  }),
  bar: { flex: "none", paddingInline: space.s16 },
});

interface PileProps {
  open: boolean;
  /** Read aloud when it opens. */
  label: string;
  /** Escape, or a press beside it. */
  onClose: () => void;
  children: ReactNode;
}

/** The windows over the desk, one behind the other. Only the one in front can be used. */
export const Pile = ({ open, label, onClose, children }: PileProps): ReactElement => {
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
        <Dialog.Popup ref={popup} initialFocus={popup} aria-label={label} data-window {...stylex.props(styles.pile)}>
          {children}
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  );
};

interface RootProps {
  /** What it shows. */
  label: string;
  /** How many windows lie over it. */
  deep: number;
  /** Comes back to the front. */
  onFront: () => void;
  children: ReactNode;
}

/** One window: a head, tabs under it, and what they show. Every window has these parts in this order. */
export const Root = ({ label, deep, onFront, children }: RootProps): ReactElement => (
  <section aria-label={label} {...stylex.props(styles.window, deep > 0 && styles.behind(deep))}>
    <div inert={deep > 0} {...stylex.props(styles.body)}>
      {children}
    </div>
    {deep > 0 ? (
      <button type="button" aria-label={`Back to ${label}`} onClick={onFront} {...stylex.props(styles.edge)} />
    ) : undefined}
  </section>
);

/** What is showing, and at the right what can be done with it. */
export const Head = ({ end, children }: { end: ReactNode; children: ReactNode }): ReactElement => (
  <header {...stylex.props(styles.head)}>
    <div {...stylex.props(styles.name)}>{children}</div>
    <div {...stylex.props(styles.side)}>{end}</div>
  </header>
);

/** The line right under the head, always: the tabs at the left, and how to look at them at the right. */
export const Tabs = ({ end, children }: { end?: ReactNode; children?: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.tabs)}>
    <div {...stylex.props(styles.side)}>{children}</div>
    <div {...stylex.props(styles.side)}>{end}</div>
  </div>
);

/** The picture, as large as the window allows with the clock and the shelf still in sight. */
export const Screen = ({ shape, children }: { shape: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.screen(shape))}>{children}</div>
);

/** The line of the film and its buttons. */
export const Bar = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.bar)}>{children}</div>
);
