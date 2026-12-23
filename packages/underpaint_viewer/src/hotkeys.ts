import { useEffect, useRef } from "react";

import { nextKey, type Studio, useStudio } from "./studio.ts";

const FRAME = 1 / 24;

const step = (studio: Studio, way: 1 | -1): void => {
  const at = nextKey(studio, way);
  const key = studio.desk.keys[at];
  if (key) studio.go(key.film, { kind: "key", at });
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
  "1": ({ show }) => {
    show({ view: "stage" });
  },
  "2": ({ show }) => {
    show({ view: "board" });
  },
  c: ({ through, show }) => {
    show({ view: "stage", through: !through });
  },
  n: ({ notes }) => {
    if (notes.ready) notes.toggle();
  },
  Escape: ({ notes, show }) => {
    if (notes.placing) notes.toggle();
    else show({ choice: undefined });
  },
};

/** Whether this key already means something where it was pressed. */
const isTaken = ({ target, key, defaultPrevented }: KeyboardEvent): boolean => {
  if (defaultPrevented || !(target instanceof HTMLElement)) return defaultPrevented;
  if (target.closest("input, [role=menu], [role=dialog], [role=separator]")) return true;
  return target instanceof HTMLButtonElement && key === " ";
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
      if (search) now.current.show({ finding: true });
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
