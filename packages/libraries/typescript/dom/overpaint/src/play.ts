import { type Overlay, Stage } from "./stage.ts";

/** What the renderer calls in the page, one picture after the other. */
export interface Player {
  readonly width: number;
  readonly height: number;
  readonly draw: (picture: number, time: number) => Promise<void>;
}

/** Gives an overlay to the renderer. Each picture of the film comes from the renderer, and goes back with the overlay on it. */
export async function play(overlay: Overlay): Promise<void> {
  const canvas = document.createElement("canvas");
  canvas.style.cssText = `display:block;width:${overlay.width}px;height:${overlay.height}px`;
  document.body.style.margin = "0";
  document.body.append(canvas);
  const stage = new Stage(canvas, overlay);
  await Promise.all([...document.fonts].map((face) => face.load()));
  globalThis.overpaint = {
    width: overlay.width,
    height: overlay.height,
    draw: async (picture, time) => {
      const film = await fetch(`/film/${picture}`);
      await stage.draw(time, new Uint8Array(await film.arrayBuffer()));
      const body = new Blob([stage.read().slice()]);
      await fetch(`/done/${picture}`, { method: "POST", body });
    },
  };
}
