/** What the desktop app tells a page before it draws anything. */
interface Native {
  /** As Rust calls it: "macos", "windows", "linux". */
  readonly system: string;
  /** What this person wore last, in any window. */
  readonly theme: "dark" | "light";
}

const isNative = (told: unknown): told is Native =>
  typeof told === "object" &&
  told !== null &&
  "system" in told &&
  typeof told.system === "string" &&
  "theme" in told &&
  (told.theme === "dark" || told.theme === "light");

/** The window of the desktop app that this page stands in, if it does. */
export const native = (): Native | undefined => {
  const page: object = globalThis;
  const told = "underpaint" in page ? page.underpaint : undefined;
  return isNative(told) ? told : undefined;
};
