import { useSyncExternalStore } from "react";

const query = matchMedia("(max-width: 900px)");

const watch = (tell: () => void): (() => void) => {
  query.addEventListener("change", tell);
  return () => {
    query.removeEventListener("change", tell);
  };
};

/** Whether the window has room for one thing beside another. */
export const isNarrow = (): boolean => query.matches;

export const useNarrow = (): boolean => useSyncExternalStore(watch, isNarrow);
