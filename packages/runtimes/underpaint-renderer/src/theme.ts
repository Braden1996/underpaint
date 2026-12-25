import { desk, hello } from "@underpaint/bridge";
import { dress, type ThemeName } from "@underpaint/design";

/**
 * Where the theme is kept. The desktop app keeps it itself, for all windows, and serves each movie at another address. So
 * there the page remembers only as long as its window lives.
 */
const kept = (): Storage => (hello() ? sessionStorage : localStorage);

/** Puts on a theme and remembers it. A page inside another page may not be allowed to remember. */
export const wear = (theme: ThemeName): void => {
  dress(document.documentElement, theme);
  try {
    kept().setItem("theme", theme);
  } catch {
    // The next visit starts as the last one did.
  }
  if (hello()) desk.wear(theme).catch(() => undefined);
};

/** The theme of the last visit. */
export const worn = (): ThemeName => {
  const first = hello()?.theme ?? "dark";
  try {
    const last = kept().getItem("theme");
    return last === "light" || last === "dark" ? last : first;
  } catch {
    return first;
  }
};
