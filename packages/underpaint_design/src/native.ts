/** The window of the desktop app that this page stands in, if it does. */
export const native = (): NonNullable<Window["underpaint"]> | undefined =>
  typeof window === "undefined" ? undefined : window.underpaint;
