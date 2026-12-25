import {
  type Format,
  type Moment,
  type Pane,
  paneOf,
  type Picture,
  type Take,
  type View,
} from "@underpaint/overpaint/take";

import { drawCursor, type Shape } from "./cursor.ts";

/** Pixels of the page by which the corners of the window are round, as on a Mac. */
const CORNER = 12;
/** How much of the zoom of the window its backdrop takes part in: it lies farther away. */
const DEPTH = 0.35;
/** The backdrop is that much larger than the picture, so that a camera never sees its end. */
const BEYOND = 1.25;
/** The shadow is soft, so a small drawing of it will do. */
const COARSE = 4;
const SHADOW = { reach: 90, falls: 34, dark: 0.62 } as const;
/** A camera and a hand that move fewer pixels than this in a picture leave no blur, and need one drawing. */
const BLURS = 0.7;

type Pen = CanvasRenderingContext2D;

function sheet(width: number, height: number, isDeep = false): Pen {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [Math.ceil(width), Math.ceil(height)];
  // Eight drawings laid over each other lose the dark tones when each is rounded to 256 steps.
  const how: CanvasRenderingContext2DSettings & { readonly colorType: "float16" | "unorm8" } = {
    colorType: isDeep ? "float16" : "unorm8",
    willReadFrequently: true,
  };
  const pen = canvas.getContext("2d", how);
  if (pen === null) {
    throw new Error("This browser gives no canvas to draw on");
  }
  pen.imageSmoothingQuality = "high";
  return pen;
}

/** A backdrop with its lights, and grain so fine that it only keeps the light from falling in steps. */
function backdropOf({ backdrop }: Take, [width, height]: Format["size"]): HTMLCanvasElement {
  const pen = sheet(width * BEYOND, height * BEYOND, true);
  const { canvas } = pen;
  pen.fillStyle = backdrop.color;
  pen.fillRect(0, 0, canvas.width, canvas.height);
  for (const { color, at, size } of backdrop.lights) {
    const [x, y] = [at[0] * canvas.width, at[1] * canvas.height];
    const light = pen.createRadialGradient(x, y, 0, x, y, size * canvas.width);
    // A light that falls off in a straight line has an edge that people see.
    for (let step = 0; step <= 12; step += 1) {
      const share = step / 12;
      light.addColorStop(
        share,
        `color-mix(in srgb, ${color} ${((1 - share * share) ** 3 * 100).toFixed(2)}%, transparent)`,
      );
    }
    pen.fillStyle = light;
    pen.fillRect(0, 0, canvas.width, canvas.height);
  }
  const made = pen.getImageData(0, 0, canvas.width, canvas.height);
  let seed = 7;
  for (let index = 0; index < made.data.length; index += 4) {
    seed = (seed * 16_807) % 2_147_483_647;
    const grain = (seed / 2_147_483_647 - 0.5) * 2.4;
    for (const channel of [0, 1, 2]) {
      made.data[index + channel] = Math.round((made.data[index + channel] ?? 0) + grain);
    }
  }
  const flat = sheet(canvas.width, canvas.height);
  flat.putImageData(made, 0, 0);
  return flat.canvas;
}

/** One format of a take: a window on a backdrop, a camera and a cursor. */
class Print {
  readonly #format: Format;
  readonly #index: number;
  readonly #pane: Pane;
  readonly #window: Take["window"];
  readonly #backdrop: HTMLCanvasElement;
  readonly #shadow: HTMLCanvasElement;
  readonly #work: Pen;
  readonly #out: Pen;
  /** The first picture, into which a take that loops goes back. */
  readonly #first: Pen;
  #hasFirst = false;

  constructor(take: Take, format: Format, index: number) {
    const [width, height] = format.size;
    this.#format = format;
    this.#index = index;
    this.#window = take.window;
    this.#pane = paneOf(format, take.window);
    this.#backdrop = backdropOf(take, format.size);
    [this.#work, this.#out, this.#first] = [sheet(width, height), sheet(width, height, true), sheet(width, height)];
    this.#shadow = this.#shade();
  }

  #shade(): HTMLCanvasElement {
    const [wide, high] = this.#window;
    const { reach, dark } = SHADOW;
    const pen = sheet((wide + 2 * reach) / COARSE, (high + 2 * reach) / COARSE);
    pen.filter = `blur(${reach / 3 / COARSE}px)`;
    pen.fillStyle = `rgb(0 0 0 / ${dark})`;
    pen.beginPath();
    pen.roundRect(reach / COARSE, reach / COARSE, wide / COARSE, high / COARSE, CORNER / COARSE);
    pen.fill();
    return pen.canvas;
  }

  /** From the pixels of the page to those of the picture. */
  #toPage(pen: Pen, view: View): number {
    const [width, height] = this.#format.size;
    const { left, top, scale } = this.#pane;
    const zoom = width / view.width;
    const dots = scale * zoom;
    pen.setTransform(dots, 0, 0, dots, width / 2 + (left - view.x) * zoom, height / 2 + (top - view.y) * zoom);
    return dots;
  }

  #drawBackdrop(pen: Pen, view: View): void {
    const [width, height] = this.#format.size;
    const zoom = (width / view.width) ** DEPTH;
    const [aside, down] = [(width / 2 - view.x) * DEPTH * 0.5, (height / 2 - view.y) * DEPTH * 0.5];
    pen.setTransform(zoom, 0, 0, zoom, width / 2 + aside, height / 2 + down);
    pen.drawImage(this.#backdrop, (-width * BEYOND) / 2, (-height * BEYOND) / 2);
  }

  #drawWindow(pen: Pen, page: ImageBitmap, view: View): void {
    const [wide, high] = this.#window;
    const { reach, falls } = SHADOW;
    const dots = this.#toPage(pen, view);
    pen.drawImage(this.#shadow, -reach, falls - reach, wide + 2 * reach, high + 2 * reach);
    pen.save();
    pen.beginPath();
    pen.roundRect(0, 0, wide, high, CORNER);
    pen.clip();
    pen.drawImage(page, 0, 0, wide, high);
    pen.restore();
    // Light from above catches the edge of the window.
    const edge = pen.createLinearGradient(0, 0, 0, high);
    edge.addColorStop(0, "rgb(255 255 255 / .22)");
    edge.addColorStop(0.3, "rgb(255 255 255 / .09)");
    edge.addColorStop(1, "rgb(255 255 255 / .05)");
    pen.strokeStyle = edge;
    pen.lineWidth = 1.5 / dots;
    pen.beginPath();
    pen.roundRect(0, 0, wide, high, CORNER);
    pen.stroke();
  }

  #drawHand(pen: Pen, view: View, { hand, lean }: Moment, shape: Shape, { pressed, shown }: Picture): void {
    if (shown === 0) {
      return;
    }
    this.#toPage(pen, view);
    pen.translate(...hand);
    // Close by, a cursor that grew with the page would hide what it presses.
    const size = (this.#format.size[0] / view.width) ** -0.35;
    pen.scale(size, size);
    drawCursor(pen, shape, { lean, pressed, shown });
  }

  /** How many pixels the fastest thing moves while the shutter is open. */
  #moves({ moments }: Picture): number {
    const [first, last] = [moments.at(0), moments.at(-1)];
    const [from, to] = [first?.views[this.#index], last?.views[this.#index]];
    if (!first || !last || !from || !to) {
      return 0;
    }
    const zoom = this.#format.size[0] / to.width;
    const hand = Math.hypot(last.hand[0] - first.hand[0], last.hand[1] - first.hand[1]) * this.#pane.scale;
    return (hand + Math.hypot(to.x - from.x, to.y - from.y) + Math.abs(to.width - from.width) / 2) * zoom;
  }

  draw(page: ImageBitmap, picture: Picture, shape: Shape): Uint8ClampedArray {
    const [width, height] = this.#format.size;
    const moved = this.#moves(picture);
    const count = moved < BLURS ? 1 : Math.min(picture.moments.length, Math.max(3, Math.ceil(moved / 2)));
    const [pen, out] = [this.#work, this.#out];
    for (let turn = 0; turn < count; turn += 1) {
      const moment = picture.moments[Math.floor((turn * picture.moments.length) / count)];
      const view = moment?.views[this.#index];
      if (moment && view) {
        this.#drawBackdrop(pen, view);
        this.#drawWindow(pen, page, view);
        this.#drawHand(pen, view, moment, shape, picture);
        out.globalAlpha = 1 / (turn + 1);
        out.drawImage(pen.canvas, 0, 0);
      }
    }
    if (picture.closes > 0) {
      out.globalAlpha = picture.closes;
      out.drawImage(this.#first.canvas, 0, 0);
    }
    if (!this.#hasFirst) {
      this.#first.drawImage(out.canvas, 0, 0);
      this.#hasFirst = true;
    }
    return out.getImageData(0, 0, width, height).data;
  }
}

/** Draws every format of a take from one picture of its page. */
export class Screen {
  readonly #prints: readonly Print[];

  constructor(take: Take) {
    this.#prints = take.formats.map((format, index) => new Print(take, format, index));
  }

  draw(page: ImageBitmap, picture: Picture, shape: Shape): readonly Uint8ClampedArray[] {
    return this.#prints.map((print) => print.draw(page, picture, shape));
  }
}
