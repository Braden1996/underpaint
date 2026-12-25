import { Pane } from "../lib/pane.ts";
import { frontAt, LINE, litAt, loadWave } from "./line.ts";

/** The light alone, without the pictures. How bright what lies under it is, is not known here, so it takes a middle value. */
const FRAGMENT = `uniform float front,lit,high;
${LINE}
void main(){
 float d=beyond(at,front);vec3 tint=tintAt(at.x);
 float edge=exp(-pow(d/.007,2.));float warm=exp(-abs(d)/.05);
 vec3 light=edge*.95*(.55*tint+.6)+(.55*tint+.6)*.34*exp(-abs(d)/.014)+tint*warm*(d>0.?.5:.24)+tint*.14*exp(-abs(d)/.09);
 light=(light+grains(at,front,high))*lit;
 paint=vec4(light,clamp(max(light.r,max(light.g,light.b)),0.,1.));
}`;

/** One hidden canvas draws the light of every picture that turns, because a phone allows few of them. */
let shared: Promise<Pane | undefined> | undefined;

async function open(): Promise<Pane | undefined> {
  const pane = Pane.open(document.createElement("canvas"), FRAGMENT, true);
  pane?.picture("wave", await loadWave());
  return pane;
}

/** The line of light over a part of the page. It adds light and covers nothing, so what is under it can never be black. */
export class Light {
  readonly #pen: CanvasRenderingContext2D;
  #pane: Pane | undefined;

  constructor(pen: CanvasRenderingContext2D) {
    this.#pen = pen;
    pen.canvas.className = "light";
    pen.canvas.ariaHidden = "true";
  }

  /** Lies over everything in `box`. */
  static over(box: HTMLElement): Light | undefined {
    const pen = document.createElement("canvas").getContext("2d");
    if (pen === null) {
      return undefined;
    }
    box.append(pen.canvas);
    return new Light(pen);
  }

  /** Without WebGL there is no light, and the pictures still turn. */
  async load(): Promise<void> {
    shared ??= open();
    this.#pane = await shared;
  }

  /** Draws the line where `share` of the picture has turned, at the time that the edge was cut with. */
  draw(share: number, time: number): void {
    const { canvas } = this.#pen;
    canvas.hidden = share <= 0 || share >= 1 || this.#pane === undefined;
    if (canvas.hidden || this.#pane === undefined) {
      return;
    }
    const dense = Math.min(devicePixelRatio, canvas.clientWidth < 700 ? 2 : 1.25);
    const [width, height] = [Math.round(canvas.clientWidth * dense), Math.round(canvas.clientHeight * dense)];
    if (width === 0 || height === 0) {
      return;
    }
    if (canvas.width !== width || canvas.height !== height) {
      [canvas.width, canvas.height] = [width, height];
    }
    const { canvas: sheet } = this.#pane;
    if (sheet.width < width || sheet.height < height) {
      [sheet.width, sheet.height] = [Math.max(sheet.width, width), Math.max(sheet.height, height)];
    }
    this.#pane.set("front", frontAt(share));
    this.#pane.set("lit", litAt(share));
    this.#pane.set("high", height / width);
    this.#pane.set("time", time);
    this.#pane.draw(width, height);
    this.#pen.globalCompositeOperation = "copy";
    this.#pen.drawImage(sheet, 0, 0, width, height, 0, 0, width, height);
  }
}
