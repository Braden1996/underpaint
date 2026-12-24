import { useEffect, useRef } from "react";

import { step, type Studio, turn, turnDock, useStudio } from "./studio.ts";

const FRAME = 1 / 24;

const goTo =
  (kind: "stage" | "board" | "brief") =>
  ({ open }: Studio): void => {
    open({ kind });
  };

const KEYS: Record<string, (studio: Studio) => void> = {
  " ": ({ player }) => {
    player.toggle();
  },
  ArrowRight: ({ player }) => {
    player.seek(player.time + FRAME);
  },
  ArrowLeft: ({ player }) => {
    player.seek(player.time - FRAME);
  },
  ArrowDown: (studio) => {
    step(studio, 1);
  },
  ArrowUp: (studio) => {
    step(studio, -1);
  },
  "1": goTo("stage"),
  "2": goTo("board"),
  "3": goTo("brief"),
  "[": ({ sidebar, show }) => {
    show({ sidebar: !sidebar });
  },
  "]": ({ rail, show }) => {
    show({ rail: !rail });
  },
  t: (studio) => {
    turnDock(studio);
  },
  c: ({ through, show }) => {
    show({ through: !through });
  },
  v: ({ second, show }) => {
    show({ second: { ...second, on: !second.on } });
  },
  f: ({ follows, show }) => {
    show({ follows: !follows });
  },
  b: ({ dress, show }) => {
    show({ dress: dress === "guide" ? "animatic" : "guide" });
  },
  m: ({ loud, show }) => {
    show({ loud: !loud });
  },
  l: ({ player }) => {
    player.repeat(!player.loop);
  },
  j: (studio) => {
    turn(studio, 1);
  },
  k: (studio) => {
    turn(studio, -1);
  },
  Escape: ({ show }) => {
    show({ chosen: undefined });
  },
};

/** Whether this key already means something where it was pressed. */
const isTaken = ({ target, defaultPrevented }: KeyboardEvent): boolean => {
  if (defaultPrevented || !(target instanceof HTMLElement)) return defaultPrevented;
  // The space bar plays, also after a press on a button. Enter presses a button again.
  return target.closest("input, [role=menu], [role=dialog]:not([data-cinema]), [role=separator]") !== null;
};

/** The keys of an editing desk. */
export const useHotkeys = (): void => {
  const studio = useStudio();
  const now = useRef(studio);
  useEffect(() => {
    now.current = studio;
  });
  useEffect(() => {
    const press = (event: KeyboardEvent): void => {
      const search = (event.metaKey || event.ctrlKey) && event.key === "k";
      if (search) now.current.show({ finding: "here" });
      else if (event.metaKey || event.ctrlKey || event.altKey || isTaken(event)) return;
      else if (KEYS[event.key]) KEYS[event.key]?.(now.current);
      else return;
      event.preventDefault();
    };
    addEventListener("keydown", press);
    return () => {
      removeEventListener("keydown", press);
    };
  }, []);
};
