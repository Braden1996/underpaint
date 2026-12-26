import { Lens } from "@underpaint/block-in-stage/lens.ts";
import { poseAt } from "@underpaint/block-in-stage/pose.ts";
import type { Frame, Staged, Take, Track } from "@underpaint/block-in-stage/scene.ts";
import { Set3D } from "@underpaint/block-in-stage/set.ts";
import { HalfFloatType, PCFShadowMap, WebGLRenderer, WebGLRenderTarget } from "three";

import { isStill, whenNear } from "../lib/films.ts";
import { BEFORE_COPY } from "../menu/picture.ts";

/** What `scripts/crossing.sh` writes about `examples/western/crossing.ts`. */
export interface Crossing {
  readonly set: Staged;
  /** The names of the parts of her body. */
  readonly parts: string[];
  /** Which of the props she wears. */
  readonly worn: readonly number[];
  readonly camera: number[];
  readonly props: number[][];
  /** For each frame her body, her coat, and what she wears. */
  readonly moments: readonly (readonly [body: number[], coat: number[], worn: number[]])[];
}

/** The lane in which the file has her walk. All other lanes are the same walk beside it. */
const WRITTEN = 1.4;
/** The numbers of one part of a body, of a ring of a coat, and of a prop. */
const PART = 8;
const RING = 5;
const PLACE = 12;
/** How much of the way to another lane she goes in a second. */
const GLIDES = 9;
/** How long she stands at what she walked into, in seconds. */
const STANDS = 1.6;

/** Moves whatever has its place at `first`, and the next one `every` numbers later. */
const beside = (values: readonly number[], first: number, every: number, by: number): number[] =>
  values.map((value, index) => (index >= first && (index - first) % every === 0 ? value + by : value));

function trackOf({ parts, worn, camera, props, moments }: Crossing): Track {
  const frames = moments.map(([body, coat, hat]): Frame => {
    const all = [...props];
    for (const [index, prop] of worn.entries()) {
      all[prop] = hat.slice(index * PLACE, (index + 1) * PLACE);
    }
    return { camera, people: [body], skirts: [coat], props: all };
  });
  return { parts: [parts], frames };
}

/** The same frame with her, her coat and her hat `by` metres further east. */
function shifted({ camera, people, skirts, props }: Frame, worn: readonly number[], by: number): Frame {
  return {
    camera,
    // A part has the middle of both its ends, and each middle starts with how far east it is.
    people: people.map((body) => beside(beside(body, 0, PART, by), PART / 2, PART, by)),
    skirts: skirts.map((coat) => beside(coat, 2, RING, by)),
    props: props.map((prop, index) => (worn.includes(index) ? beside(prop, 0, PLACE, by) : prop)),
  };
}

/** The scene of the editor in three dimensions, played again and again in the lane that the slider says. */
export class Walk {
  readonly #renderer: WebGLRenderer;
  readonly #glass = new Lens();
  readonly #canvas: HTMLCanvasElement;
  readonly #worn: readonly number[];
  readonly #set: Set3D;
  readonly #shot: Take;
  readonly #onHit: (isStopped: boolean) => void;
  readonly #track: Track;
  /** The lane that she is in, and the one that she goes to. */
  #lane = WRITTEN;
  #goal = WRITTEN;
  /** When she walks into something, in seconds. */
  #hit: number | undefined;
  #time = 0;
  #stood = 0;
  #last = 0;
  #frame = 0;
  #isNear = false;
  #isWarm = false;

  constructor(canvas: HTMLCanvasElement, crossing: Crossing, onHit: (isStopped: boolean) => void) {
    const [shot] = crossing.set.shots;
    if (shot === undefined) {
      throw new Error("The scene of the editor has no shot");
    }
    this.#canvas = canvas;
    this.#worn = crossing.worn;
    this.#shot = shot;
    this.#onHit = onHit;
    this.#renderer = new WebGLRenderer({ canvas });
    this.#renderer.shadowMap.enabled = true;
    this.#renderer.shadowMap.type = PCFShadowMap;
    this.#track = trackOf(crossing);
    this.#set = new Set3D(crossing.set, [this.#track]);
    this.#set.wear("animatic");
    // Somebody who wants less movement sees her beside the box.
    this.#time = isStill() ? 2.7 : 0;
    new ResizeObserver(() => {
      this.#resize();
    }).observe(canvas);
    canvas.addEventListener(BEFORE_COPY, () => {
      this.#draw();
    });
    whenNear(canvas, (near) => {
      this.#isNear = near;
      this.#wake();
    });
  }

  /** Makes the programs of the set beside the page. Nothing is drawn before that. */
  async warm(): Promise<void> {
    const film = new WebGLRenderTarget(1, 1, { type: HalfFloatType });
    this.#pose();
    // The lens takes its picture on a target, and that needs other programs than a canvas does.
    this.#renderer.setRenderTarget(film);
    const isMade = this.#renderer.compileAsync(this.#set.ready(this.#set.lens(), undefined, 1), this.#set.lens());
    this.#renderer.setRenderTarget(null);
    await isMade;
    film.dispose();
    this.#isWarm = true;
    this.#wake();
  }

  /** Puts her in a lane. `hit` is the second at which the check says that she walks into something. */
  put(lane: number, hit: number | undefined): void {
    this.#goal = lane;
    this.#hit = hit;
    this.#stood = 0;
    if (hit !== undefined && this.#time > hit) {
      this.#time = isStill() ? hit : Math.max(0, hit - 1.1);
    }
    this.#wake();
  }

  #resize(): void {
    const dots = Math.min(1.5, devicePixelRatio);
    this.#renderer.setPixelRatio(dots);
    this.#renderer.setSize(this.#canvas.clientWidth, this.#canvas.clientHeight, false);
    this.#wake();
  }

  #wake(): void {
    cancelAnimationFrame(this.#frame);
    this.#last = performance.now();
    this.#frame = requestAnimationFrame(this.#step);
  }

  readonly #step = (now: number): void => {
    const passed = isStill() ? 0 : Math.min(0.05, (now - this.#last) / 1000);
    this.#last = now;
    this.#lane = isStill() ? this.#goal : this.#lane + (this.#goal - this.#lane) * Math.min(1, passed * GLIDES);
    const isStopped = this.#hit !== undefined && this.#time >= this.#hit;
    if (isStopped) {
      this.#stood += passed;
      if (this.#stood > STANDS) {
        [this.#time, this.#stood] = [0, 0];
      }
    } else {
      this.#time = (this.#time + passed) % this.#shot.end;
    }
    this.#onHit(isStopped);
    this.#draw();
    if (this.#isNear && !isStill()) {
      this.#frame = requestAnimationFrame(this.#step);
    }
  };

  #pose(): void {
    const frame = poseAt(this.#shot, this.#track, this.#time);
    this.#set.pose(shifted(frame, this.#worn, this.#lane - WRITTEN), this.#shot, undefined);
  }

  #draw(): void {
    const { clientWidth: wide, clientHeight: high } = this.#canvas;
    if (wide === 0 || high === 0 || !this.#isWarm) {
      return;
    }
    this.#pose();
    const camera = this.#set.lens();
    // The picture of the page may be higher than that of the film. It then shows more above and below, and never less at the sides.
    const across = Math.tan((camera.fov * Math.PI) / 360) * camera.aspect;
    camera.aspect = wide / high;
    camera.fov = (Math.atan((across * 0.8) / camera.aspect) * 360) / Math.PI;
    camera.updateProjectionMatrix();
    const dots = this.#renderer.getPixelRatio();
    const graph = this.#set.ready(camera, undefined, wide * dots);
    this.#glass.take(this.#renderer, graph, camera, { wide: wide * dots, high: high * dots, corners: 0.13 });
  }
}
