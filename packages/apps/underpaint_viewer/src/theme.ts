import { dress, type ThemeName } from "@underpaint/design";

/** Puts on a theme and remembers it. A page inside another page may not be allowed to remember. */
export const wear = (theme: ThemeName): void => {
  dress(document.documentElement, theme);
  try {
    localStorage.setItem("theme", theme);
  } catch {
    // The next visit starts dark.
  }
};

/** The theme of the last visit. */
export const worn = (): ThemeName => {
  try {
    return localStorage.getItem("theme") === "light" ? "light" : "dark";
  } catch {
    return "dark";
  }
};
