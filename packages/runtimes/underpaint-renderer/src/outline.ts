import { useEffect } from "react";

/** Takes the outline of `index.html` away, once the page under it has something to show. */
export const useReady = (ready: boolean): void => {
  useEffect(() => {
    if (!ready) return undefined;
    // The browser first draws the page under it. Otherwise the outline fades into nothing.
    let next = requestAnimationFrame(() => {
      next = requestAnimationFrame(() => {
        document.documentElement.dataset["ready"] = "";
      });
    });
    return () => {
      cancelAnimationFrame(next);
    };
  }, [ready]);
};
