import type { Picture, Take } from "@underpaint/overpaint/take";

import type { Shape } from "./cursor.ts";
import { Screen } from "./screen.ts";

/** What the renderer calls in the page. */
export interface Projector {
  readonly open: (take: Take) => void;
  readonly draw: (index: number, picture: Picture, shape: Shape) => Promise<void>;
}

/** Draws a take for the renderer. Each picture of the page comes from the renderer, and goes back in every format. */
export function play(): void {
  let screen: Screen | undefined;
  globalThis.overpaintScreen = {
    open: (take) => {
      screen = new Screen(take);
    },
    draw: async (index, picture, shape) => {
      const answer = await fetch(`/film/${index}`);
      const page = await createImageBitmap(await answer.blob());
      const drawn = screen?.draw(page, picture, shape) ?? [];
      page.close();
      await fetch(`/done/${index}`, { method: "POST", body: new Blob(drawn.map((pixels) => pixels.slice())) });
    },
  };
}
