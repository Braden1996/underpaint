import { invoke } from "@tauri-apps/api/core";
import { dress, native, type ThemeName } from "@underpaint/design";

/**
 * Where the theme is kept. The desktop app keeps it itself, for all windows, and serves each movie at another address. So
 * there the page remembers only as long as its window lives.
 */
const kept = (): Storage => (native() ? sessionStorage : localStorage);

/** Puts on a theme and remembers it. A page inside another page may not be allowed to remember. */
export const wear = async (theme: ThemeName): Promise<void> => {
  dress(document.documentElement, theme);
  try {
    kept().setItem("theme", theme);
    if (native()) await invoke("wear", { theme });
  } catch {
    // The next visit starts as the last one did.
  }
};

/** The theme of the last visit. */
export const worn = (): ThemeName => {
  const first = native()?.theme ?? "dark";
  try {
    const last = kept().getItem("theme");
    return last === "light" || last === "dark" ? last : first;
  } catch {
    return first;
  }
};
