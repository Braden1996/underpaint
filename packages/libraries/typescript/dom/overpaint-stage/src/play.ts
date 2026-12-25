import type { Overlay } from "@underpaint/overpaint";

import type { Own } from "./own.ts";
import { Stage } from "./stage.ts";

/** What the renderer calls in the page, one picture after the other. */
export interface Player {
  readonly draw: (picture: number, time: number) => Promise<void>;
}

/** Gives an overlay to the renderer. Each picture of the film comes from the renderer, and goes back with the overlay on it. */
export async function play(overlay: Overlay<Own>): Promise<void> {
  const canvas = document.createElement("canvas");
  const [width, height] = overlay.film.size;
  canvas.style.cssText = `display:block;width:${width}px;height:${height}px`;
  document.body.style.margin = "0";
  document.body.append(canvas);
  const stage = await Stage.open(canvas, overlay);
  globalThis.overpaint = {
    draw: async (picture, time) => {
      const film = await fetch(`/film/${picture}`);
      await stage.draw(time, new Uint8Array(await film.arrayBuffer()));
      await fetch(`/done/${picture}`, { method: "POST", body: new Blob([stage.read().slice()]) });
    },
  };
}
