/** What the desktop app tells a page before it draws anything. In a browser there is nothing. */
interface Window {
  readonly underpaint?: {
    /** As Rust calls it: "macos", "windows", "linux". */
    readonly system: string;
    /** What this person wore last, in any window. */
    readonly theme: "dark" | "light";
  };
}
