import type { Layer, Letter, Overlay, Second } from "@underpaint/overpaint";

import { artFor } from "./art.ts";
import { Glass, type Ink } from "./glass/glass.ts";
import { PanelPane } from "./glass/panel.ts";
import { behind, Letters } from "./letters/letters.ts";
import type { Own } from "./own.ts";
import { Signs } from "./signs/signs.ts";

/** Draws one layer over what is there. */
type Lay = (time: Second) => void;

/** An element behind glass, and room for what the browser gives of it. */
type Inked = readonly [pane: PanelPane, ink: Ink];

/** Pixels by which the film goes out of focus behind a letter, on a picture 1080 pixels high or wide. */
const SOFT = 9;

const isUp = ({ at, until }: { readonly at: Second; readonly until: Second }, time: Second): boolean =>
  at <= time && time < until;

/** The canvas on which a film and what lies over it become one picture. The same second and film always give the same one. */
export class Stage {
  readonly #overlay: Overlay<Own>;
  readonly #canvas: HTMLCanvasElement;
  readonly #gl: WebGL2RenderingContext;
  readonly #glass: Glass;
  readonly #panes: Inked[] = [];
  readonly #letters: readonly Letter[];
  readonly #draws: ((time: Second) => Promise<void>)[] = [];
  #lays: readonly Lay[] = [];

  private constructor(canvas: HTMLCanvasElement, overlay: Overlay<Own>) {
    const gl = canvas.getContext("webgl2", { antialias: false, preserveDrawingBuffer: true });
    if (gl === null || !("texElementSubImage2D" in gl)) {
      throw new Error("Overpaint needs Chrome 157 or later, which draws HTML into a canvas");
    }
    const [width, height] = overlay.film.size;
    canvas.width = width;
    canvas.height = height;
    canvas.setAttribute("content", "drawable");
    this.#overlay = overlay;
    this.#canvas = canvas;
    this.#gl = gl;
    this.#glass = new Glass(gl, width, height);
    this.#letters = overlay.layers.filter((layer) => layer.kind === "letter");
  }

  /** Loads what the layers need, and gets every one of them ready. */
  static async open(canvas: HTMLCanvasElement, overlay: Overlay<Own>): Promise<Stage> {
    const stage = new Stage(canvas, overlay);
    const pictures = await artFor(overlay);
    // All lettering shares one canvas, and so do all letters: a page has only a few contexts for WebGL.
    let signs: Signs | undefined;
    let letters: Letters | undefined;
    const opening: Promise<void>[] = [];
    const layOf = (layer: Layer | Own): Lay => {
      switch (layer.kind) {
        case "panel":
          return stage.#pane(new PanelPane(layer, overlay.film));
        case "captions":
        case "note":
        case "title": {
          signs ??= new Signs(overlay.film);
          const drawn = signs;
          return (time) => {
            if (drawn.shows(layer, time)) {
              drawn.draw(layer, time);
              stage.#glass.lay(drawn.canvas);
            }
          };
        }
        case "letter": {
          letters ??= new Letters(overlay.film, pictures);
          const drawn = letters;
          return (time) => {
            if (isUp(layer, time)) {
              drawn.draw(layer, time);
              stage.#glass.lay(drawn.canvas);
            }
          };
        }
        case "own": {
          const sheet = document.createElement("canvas");
          [sheet.width, sheet.height] = overlay.film.size;
          opening.push(stage.#open(layer, sheet));
          return (time) => {
            if (isUp(layer, time)) {
              stage.#glass.lay(sheet);
            }
          };
        }
        default:
          throw new Error("Unknown layer");
      }
    };
    stage.#lays = overlay.layers.map(layOf);
    await Promise.all(opening);
    canvas.replaceChildren(...stage.#panes.map(([{ element }]) => element));
    return stage;
  }

  #pane(pane: PanelPane): Lay {
    pane.element.setAttribute("drawable", "");
    const ink = this.#glass.ink(pane.width, pane.height);
    this.#panes.push([pane, ink]);
    return (time) => {
      const place = pane.draw(time);
      if (place.seen > 0) {
        this.#glass.draw(place, ink, time);
      }
    };
  }

  async #open(layer: Own, canvas: HTMLCanvasElement): Promise<void> {
    const draw = await layer.open(canvas);
    this.#draws.push(async (time) => {
      if (isUp(layer, time)) {
        await draw(time);
      }
    });
  }

  /** The browser hands out what an element looks like only while it paints. */
  async #write(time: Second): Promise<void> {
    if (this.#panes.length === 0) {
      return;
    }
    for (const [pane] of this.#panes) {
      pane.draw(time);
    }
    const { promise, resolve } = Promise.withResolvers<undefined>();
    this.#canvas.onpaint = (): void => {
      this.#canvas.onpaint = null;
      for (const [{ element }, ink] of this.#panes) {
        this.#glass.write(ink, element);
      }
      resolve(undefined);
    };
    this.#canvas.requestPaint();
    await promise;
  }

  /** Draws one second over one picture of the film, four bytes for each pixel, from the top. */
  async draw(time: Second, film: Uint8Array): Promise<void> {
    await Promise.all([this.#write(time), ...this.#draws.map(async (draw) => draw(time))]);
    const away = Math.max(0, ...this.#letters.map((letter) => behind(letter, time)));
    this.#glass.begin(film, (away * SOFT * Math.min(...this.#overlay.film.size)) / 1080);
    // Each layer goes over the one before it.
    for (const lay of this.#lays) {
      lay(time);
    }
  }

  /** The picture, four bytes for each pixel, from the bottom. */
  read(): Uint8Array {
    const { width, height } = this.#canvas;
    const pixels = new Uint8Array(width * height * 4);
    this.#gl.readPixels(0, 0, width, height, this.#gl.RGBA, this.#gl.UNSIGNED_BYTE, pixels);
    return pixels;
  }
}
