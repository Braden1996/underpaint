import { Glass, type Ink, type Pane } from "./glass.ts";

/** Something that lies over a film: an element with a fixed size, and where its glass is at a second. */
export interface Layer {
  readonly element: HTMLElement;
  readonly width: number;
  readonly height: number;
  readonly draw: (time: number) => Pane;
}

/** Everything that lies over one film. */
export interface Overlay {
  readonly width: number;
  readonly height: number;
  readonly layers: readonly Layer[];
}

/** The canvas on which a film and what lies over it become one picture. The same second and film always give the same one. */
export class Stage {
  readonly #canvas: HTMLCanvasElement;
  readonly #gl: WebGL2RenderingContext;
  readonly #glass: Glass;
  readonly #layers: readonly (readonly [Layer, Ink])[];

  constructor(canvas: HTMLCanvasElement, { width, height, layers }: Overlay) {
    const gl = canvas.getContext("webgl2", { antialias: false, preserveDrawingBuffer: true });
    if (gl === null || !("texElementSubImage2D" in gl)) {
      throw new Error("Overpaint needs Chrome 157 or later, which draws HTML into a canvas");
    }
    canvas.width = width;
    canvas.height = height;
    canvas.setAttribute("content", "drawable");
    this.#canvas = canvas;
    this.#gl = gl;
    this.#glass = new Glass(gl, width, height);
    this.#layers = layers.map((layer) => {
      layer.element.setAttribute("drawable", "");
      return [layer, this.#glass.ink(layer.width, layer.height)];
    });
    canvas.replaceChildren(...layers.map(({ element }) => element));
  }

  /** Draws one second over one picture of the film, four bytes for each pixel, from the top. */
  async draw(time: number, film: Uint8Array): Promise<void> {
    const panes = this.#layers.map(([layer, ink]) => ({ pane: layer.draw(time), ink, element: layer.element }));
    // The browser hands out what an element looks like only while it paints.
    const painted = new Promise<void>((resolve) => {
      this.#canvas.onpaint = (): void => {
        this.#canvas.onpaint = null;
        for (const { ink, element } of panes) {
          this.#glass.write(ink, element);
        }
        resolve();
      };
    });
    this.#canvas.requestPaint();
    await painted;
    this.#glass.begin(film);
    for (const { pane, ink } of panes) {
      if (pane.seen > 0) {
        this.#glass.draw(pane, ink, time);
      }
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
