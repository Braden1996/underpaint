import { Dialog } from "@base-ui/react/dialog";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useEffect, useRef, useState } from "react";

import { onFilm } from "../film.ts";
import { media, motion, space } from "../tokens.stylex.ts";

/** Milliseconds after which the controls go, when nobody moves the pointer. */
const IDLE = 2200;

const styles = stylex.create({
  whole: {
    position: "fixed",
    inset: 0,
    zIndex: 36,
    display: "flex",
    outline: "none",
    backgroundColor: "#000",
    colorScheme: "dark",
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "opacity",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
  },
  idle: { cursor: "none" },
  controls: {
    position: "absolute",
    zIndex: 2,
    insetInline: 0,
    bottom: 0,
    paddingInline: space.s24,
    paddingTop: "56px",
    paddingBottom: space.s16,
    backgroundImage: "linear-gradient(transparent, rgb(0 0 0 / 0.78))",
    transitionProperty: "opacity",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
  },
  gone: { opacity: { default: 0, ":focus-within": 1 }, pointerEvents: "none" },
});

interface Props {
  open: boolean;
  label: string;
  /** Whether the film runs. While it stands still the controls stay. */
  running: boolean;
  onClose: () => void;
  controls: ReactNode;
  children: ReactNode;
}

/** The film and nothing else, on the whole screen. The controls come with the pointer and go without it. */
export const Cinema = ({ open, ...rest }: Props): ReactElement => (
  <Dialog.Root
    open={open}
    onOpenChange={(next) => {
      if (!next) rest.onClose();
    }}
  >
    <Dialog.Portal>
      <Screen {...rest} />
    </Dialog.Portal>
  </Dialog.Root>
);

const Screen = ({ label, running, onClose, controls, children }: Omit<Props, "open">): ReactElement => {
  const popup = useRef<HTMLDivElement>(null);
  const [moved, move] = useState(0);
  const [idle, rest] = useState(false);
  useEffect(() => {
    rest(false);
    const timer = setTimeout(() => {
      rest(true);
    }, IDLE);
    return () => {
      clearTimeout(timer);
    };
  }, [moved]);
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  });
  useEffect(() => {
    const page = document.documentElement;
    // Where a browser says no, the film still fills the window.
    page.requestFullscreen().catch(() => undefined);
    // The browser takes Escape for itself, and then only this says so.
    const left = (): void => {
      if (!document.fullscreenElement) close.current();
    };
    document.addEventListener("fullscreenchange", left);
    return () => {
      document.removeEventListener("fullscreenchange", left);
      if (document.fullscreenElement) document.exitFullscreen().catch(() => undefined);
    };
  }, []);
  const isGone = idle && running;
  return (
    <Dialog.Popup
      ref={popup}
      initialFocus={popup}
      aria-label={label}
      data-window
      onPointerMove={() => {
        // Many of these come in a second, and one of them is enough.
        move(Math.floor(performance.now() / 250));
      }}
      {...stylex.props(onFilm, styles.whole, isGone && styles.idle)}
    >
      {children}
      <div {...stylex.props(styles.controls, isGone && styles.gone)}>{controls}</div>
    </Dialog.Popup>
  );
};
