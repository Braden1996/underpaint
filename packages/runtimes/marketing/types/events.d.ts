import type { Shown } from "../src/editor/editor.ts";

declare global {
  interface HTMLElementEventMap {
    /** An editor shows another finding, or makes a swap. */
    editorchange: CustomEvent<Shown>;
  }
}
