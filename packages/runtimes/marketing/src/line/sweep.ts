import { Pane, type Source } from "../lib/pane.ts";
import { frontAt, LINE, litAt, loadWave } from "./line.ts";

/** A picture, or one of some rows that lie under each other in it: which one, of how many. */
export interface Side {
  readonly of: Source;
  readonly row?: readonly [number, number];
}

const FRAGMENT = `uniform sampler2D before,after;
uniform vec2 first,second;
uniform float front,lit,high;
${LINE}
vec3 side(sampler2D picture,vec2 row){vec2 p=clamp(at,vec2(.002,.004),vec2(.998,.996));return texture(picture,vec2(p.x,(row.x+p.y)/row.y)).rgb;}
void main(){
 vec3 from=side(before,first),to=side(after,second);
 vec3 seen=lit>0.?turned(from,to,at,front,lit,high):(front>.5?to:from);
 paint=vec4(seen,1.);
}`;

/** One hidden canvas draws every picture of the page that turns, because a phone allows few of them. */
class Sweep {
  readonly #pane: Pane;
  readonly #held: Record<"after" | "before", Source | undefined> = { before: undefined, after: undefined };

  constructor(pane: Pane) {
    this.#pane = pane;
  }

  #put(name: "after" | "before", source: Source): void {
    // A still picture that is there already does not have to go to the card again.
    if (this.#held[name] !== source || source instanceof HTMLVideoElement) {
      this.#pane.picture(name, source);
      this.#held[name] = source;
    }
  }

  /** Draws `from`, of which the line has turned `share` into `to`, from the left. */
  draw(pen: CanvasRenderingContext2D, from: Side, to: Side, share: number): void {
    const { width, height } = pen.canvas;
    const { canvas } = this.#pane;
    if (canvas.width < width || canvas.height < height) {
      [canvas.width, canvas.height] = [Math.max(canvas.width, width), Math.max(canvas.height, height)];
    }
    this.#put("before", from.of);
    this.#put("after", to.of);
    this.#pane.set("first", ...(from.row ?? [0, 1]));
    this.#pane.set("second", ...(to.row ?? [0, 1]));
    this.#pane.set("front", frontAt(share));
    this.#pane.set("lit", litAt(share));
    this.#pane.set("high", height / width);
    this.#pane.set("time", (performance.now() / 1000) % 1000);
    this.#pane.draw(width, height);
    pen.globalCompositeOperation = "copy";
    pen.drawImage(canvas, 0, 0, width, height, 0, 0, width, height);
  }
}

export type { Sweep };

let shared: Promise<Sweep | undefined> | undefined;

async function open(): Promise<Sweep | undefined> {
  const pane = Pane.open(document.createElement("canvas"), FRAGMENT);
  if (pane === undefined) {
    return undefined;
  }
  pane.picture("wave", await loadWave());
  return new Sweep(pane);
}

/** What draws the line of light, or nothing without WebGL. */
export function loadSweep(): Promise<Sweep | undefined> {
  shared ??= open();
  return shared;
}
