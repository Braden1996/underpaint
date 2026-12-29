import { PCFShadowMap, PerspectiveCamera, Vector3, WebGLRenderer } from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

import { type Free, frame, type Lens, type Subject, worth } from "@underpaint/block-in-stage/framing.ts";
import { Glide, type Stand } from "./glide.ts";
import { type Seat, seated, seatFor, seatOf } from "@underpaint/block-in-stage/ride.ts";
import { Lens as Glass } from "@underpaint/block-in-stage/lens.ts";
import type { Set3D } from "@underpaint/block-in-stage/set.ts";
import type { Look } from "./machine.ts";

/** A view stays over a cut when it is nearly as good as the best one. */
const GOOD = 0.9;
/** Within a shot it stays until much of what it showed has gone. */
const POOR = 0.76;
const room = ([left, right, low, high]: Free): number => (right - left) * (high - low);
/** How often a view is looked at again within a shot while the film plays, in milliseconds. */
const AGAIN = 700;

/** Draws one scene after another on one canvas, and a second view of it on another. */
export class Theatre {
  readonly #canvas: HTMLCanvasElement;
  readonly #renderer: WebGLRenderer;
  /** One for each view, because they are not of one size. */
  readonly #glass = { first: new Glass(), second: new Glass() };
  readonly #eye = new PerspectiveCamera(40, 1, 0.02, 200);
  readonly #controls: OrbitControls;
  /** Whether the view goes along with the film, or stays where the viewer put it. */
  #follows = true;
  /** Whether the viewer has the view in their hand. */
  #held = false;
  #script = "";
  #shot = "";
  #glide: Glide | undefined;
  /** How good the view was when it was chosen, and when somebody last looked. */
  #chosen = { worth: 0, at: 0 };
  #set: Set3D | undefined;
  #look: Look = "orbit";
  /** Where the viewer sits behind the film camera, once they have chosen it, and of which shot. */
  #seat: { shot: string; seat: Seat; isOwn: boolean } | undefined;
  #wide = 1;
  #high = 1;
  #second: HTMLCanvasElement | undefined;
  /** Who or what the viewer goes along with, and where it was. */
  #subject: { id: string; place: Vector3 } | undefined;

  /** Whom to turn to as soon as they have a place. */
  #wanted: { id: string; follow: boolean } | undefined;

  /** While it plays the second view keeps the shadows of the picture before. Drawing them takes the longest. */
  hurries = false;
  /** The viewer has turned the view, so it follows the film no longer. */
  onTurn: () => void = () => undefined;
  /** After every picture, with the place of each head in it, from 0 to 1. */
  onDraw: (heads: (readonly [number, number] | undefined)[]) => void = () => undefined;

  constructor(canvas: HTMLCanvasElement) {
    this.#canvas = canvas;
    this.#renderer = new WebGLRenderer({ canvas, preserveDrawingBuffer: true });
    this.#renderer.shadowMap.enabled = true;
    this.#renderer.shadowMap.type = PCFShadowMap;
    this.#eye.up.set(0, 0, 1);
    this.#controls = new OrbitControls(this.#eye, canvas);
    this.#controls.maxPolarAngle = Math.PI * 0.495;
    this.#controls.addEventListener("start", () => {
      this.#held = true;
    });
    this.#controls.addEventListener("end", () => {
      this.#held = false;
    });
    this.#controls.addEventListener("change", () => {
      if (!this.#held) return;
      this.#let();
      this.draw();
    });
  }

  /** Puts another scene on, or the same one after a change to its script. */
  put(set: Set3D): void {
    this.#leave();
    this.#set = set;
    this.#subject = undefined;
    this.#wanted = undefined;
    if (set.scene.script === this.#script) return;
    // Nobody can stay where they stood in another place.
    [this.#script, this.#shot, this.#follows, this.#seat] = [set.scene.script, "", true, undefined];
  }

  /** The viewer takes the view over. */
  #let(): void {
    this.#glide = undefined;
    const rig = this.#set?.rig();
    if (this.#look === "ride" && rig && this.#set) {
      const [eye, target] = [this.#eye.position, this.#controls.target];
      const seat = seatOf(rig, { eye: [eye.x, eye.y, eye.z], target: [target.x, target.y, target.z] });
      this.#seat = { shot: this.#set.shot, seat, isOwn: true };
    }
    if (!this.#follows) return;
    this.#follows = false;
    this.onTurn();
  }

  /** Lets the view go along with the film again, or not. */
  follow(does: boolean): void {
    if (this.#follows === does) return;
    this.#follows = does;
    if (!does) return;
    this.#seat = undefined;
    if (this.#look === "ride") {
      this.#ride();
      this.draw();
    } else this.#frame();
  }

  #stand([eye, target]: Stand): void {
    this.#eye.position.copy(eye);
    this.#controls.target.copy(target);
    this.#controls.update();
  }

  #lens(): Lens {
    const up = Math.tan((this.#eye.fov * Math.PI) / 360);
    return { across: (up * this.#wide) / this.#high, up, free: this.#free() };
  }

  /** The part of the canvas beside or under the second view, whichever is larger. */
  #free(): Free {
    const [left, right, low, high] = [-1, 1, -0.9, 0.94];
    const over = this.#second?.getBoundingClientRect();
    if (!over || over.width === 0) return [left, right, low, high];
    const whole = this.#canvas.getBoundingClientRect();
    const [from, to] = [over.left, over.right].map((x) => ((x - whole.left) / whole.width) * 2 - 1);
    const [top, foot] = [over.top, over.bottom].map((y) => 1 - ((y - whole.top) / whole.height) * 2);
    if (from === undefined || to === undefined || top === undefined || foot === undefined)
      return [left, right, low, high];
    const beside: Free = from + to < 0 ? [to, right, low, high] : [left, from, low, high];
    const along: Free = top + foot > 0 ? [left, right, low, foot] : [left, right, top, high];
    return room(beside) > room(along) ? beside : along;
  }

  #worth(subject: Subject): number {
    const [eye, target] = [this.#eye.position, this.#controls.target];
    return worth({ eye: [eye.x, eye.y, eye.z], target: [target.x, target.y, target.z] }, this.#lens(), subject);
  }

  /** Goes to the best view of what the film shows now, unless the view is good enough as it is. */
  #frame(enough = Number.POSITIVE_INFINITY): void {
    const subject = this.#set?.subject();
    if (!subject) return;
    const [lens, now] = [this.#lens(), this.#worth(subject)];
    const view = frame(subject, lens);
    const best = worth(view, lens, subject);
    this.#chosen = { worth: Math.max(now, best), at: performance.now() };
    if (now >= best * enough) return;
    const next: Stand = [new Vector3(...view.eye), new Vector3(...view.target)];
    // The first view of a scene is there at once.
    const isFirst = this.#shot === "";
    const isStill = matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (isFirst || isStill) {
      this.#glide = undefined;
      this.#stand(next);
      return;
    }
    const wasGliding = this.#glide !== undefined;
    this.#glide = new Glide([this.#eye.position, this.#controls.target], next, performance.now());
    if (!wasGliding) requestAnimationFrame(this.#go);
  }

  readonly #go = (): void => {
    if (!this.#glide || !this.#set) return;
    this.draw();
    requestAnimationFrame(this.#go);
  };

  /** Keeps the film in view: at every cut, and when everybody has walked out of the picture. */
  #keep(shot: string): void {
    if (shot !== this.#shot) {
      this.#frame(this.#shot === "" ? undefined : GOOD);
      this.#shot = shot;
      return;
    }
    const now = performance.now();
    if (this.#glide || (this.hurries && now - this.#chosen.at < AGAIN)) return;
    this.#chosen.at = now;
    const subject = this.#set?.subject();
    if (subject && this.#worth(subject) < this.#chosen.worth * POOR) this.#frame(GOOD);
  }

  #leave(): void {
    if (!this.#set) return;
    this.#set.end();
    this.#set = undefined;
  }

  /** Looks through the film camera, comes along behind it, or looks from anywhere. */
  look(look: Look): void {
    if (this.#look === "ride" && look === "orbit") {
      // From behind the camera the view goes back to the best place for the film.
      this.#glide = undefined;
      if (this.#follows) this.#frame();
    }
    this.#look = look;
    this.#controls.enabled = look !== "camera";
    if (look === "ride") this.#ride();
    this.draw();
  }

  get #isThrough(): boolean {
    return this.#look === "camera";
  }

  /** Takes the viewer along behind the film camera. At every cut they get a new seat, unless they chose their own. */
  #ride(): void {
    const set = this.#set;
    const rig = set?.rig();
    if (!set || !rig || set.shot === "") return;
    this.#glide = undefined;
    if (!this.#seat || (this.#seat.shot !== set.shot && !this.#seat.isOwn))
      this.#seat = { shot: set.shot, seat: seatFor(set.far()), isOwn: false };
    const { eye, target } = seated(rig, this.#seat.seat);
    this.#stand([new Vector3(...eye), new Vector3(...target)]);
  }

  /** Draws the other view on this canvas as well. */
  also(second: HTMLCanvasElement | undefined): void {
    this.#second = second;
    this.draw();
  }

  size(wide: number, high: number): void {
    [this.#wide, this.#high] = [Math.max(1, wide), Math.max(1, high)];
    this.#renderer.setPixelRatio(Math.min(2, devicePixelRatio));
    this.#renderer.setSize(this.#wide, this.#high, false);
    if (this.#follows && !this.#subject && this.#shot !== "" && this.#look !== "ride") this.#frame(GOOD);
    this.draw();
  }

  /** From where somebody can be seen well: with nothing in the way, and rather from the side of the film camera. */
  #clearOf(id: string): Vector3 | undefined {
    const subject = this.#set?.subject(id);
    if (!subject) return undefined;
    return new Vector3(...frame(subject, this.#lens()).eye);
  }

  /** Turns the view to somebody or something, comes near, and goes along with it. */
  goTo(id: string, follow = false): void {
    const found = this.#set?.whereIs(id);
    // Before the first pose nothing has a place. The next move of the scene looks again.
    this.#wanted = found ? undefined : { id, follow };
    if (!found) return;
    this.#let();
    const { place, size } = found;
    const clear = follow ? this.#clearOf(id)?.sub(place) : undefined;
    const away = clear ?? this.#eye.position.clone().sub(this.#controls.target);
    // Farther away than the clear place there may be a wall in between.
    const far = Math.min(size * 2.1, clear?.length() ?? Infinity);
    this.#controls.target.copy(place);
    this.#eye.position.copy(place).add(away.setLength(far));
    this.#subject = follow ? { id, place } : undefined;
    this.#controls.update();
    this.draw();
  }

  /** The scene has moved on. */
  moved(): void {
    if (this.#look === "ride" && !this.#subject && !this.#wanted) {
      this.#ride();
      this.draw();
      return;
    }
    if (this.#wanted) this.goTo(this.#wanted.id, this.#wanted.follow);
    const now = this.#subject && this.#set?.whereIs(this.#subject.id)?.place;
    if (this.#subject && now) {
      const by = now.clone().sub(this.#subject.place);
      this.#eye.position.add(by);
      this.#controls.target.add(by);
      this.#subject.place = now;
      this.#controls.update();
    } else if (this.#follows && this.#set) {
      this.#keep(this.#set.shot);
    }
    this.draw();
  }

  whoAt(across: number, up: number): string | undefined {
    const set = this.#set;
    return set?.whoAt(across, up, this.#isThrough ? set.lens() : this.#eye);
  }

  draw(): void {
    const set = this.#set;
    // Before its first pose everybody stands in one spot, and so does the viewer.
    if (!set || set.shot === "") return;
    const step = this.#glide?.at(performance.now());
    if (step) this.#stand(step.stand);
    if (step?.isOver === true) this.#glide = undefined;
    if (this.#second) this.#copy(set, this.#second);
    this.#renderer.setViewport(0, 0, this.#wide, this.#high);
    this.#renderer.setScissorTest(false);
    const camera = this.#view(set, this.#isThrough, this.#glass.first, [this.#wide, this.#high]);
    this.onDraw(set.heads(camera));
  }

  /** The second view is drawn in a corner of the canvas, and copied before the first one covers it. */
  #copy(set: Set3D, to: HTMLCanvasElement): void {
    const dots = this.#renderer.getPixelRatio();
    const [wide, high] = [Math.min(to.clientWidth, this.#wide), Math.min(to.clientHeight, this.#high)];
    if (wide < 1 || high < 1) return;
    this.#renderer.setViewport(0, 0, wide, high);
    this.#renderer.setScissor(0, 0, wide, high);
    this.#renderer.setScissorTest(true);
    this.#renderer.shadowMap.autoUpdate = !this.hurries;
    this.#view(set, !this.#isThrough, this.#glass.second, [wide, high]);
    this.#renderer.shadowMap.autoUpdate = true;
    const [w, h] = [Math.floor(wide * dots), Math.floor(high * dots)];
    if (to.width !== w || to.height !== h) [to.width, to.height] = [w, h];
    to.getContext("2d")?.drawImage(this.#canvas, 0, this.#canvas.height - h, w, h, 0, 0, w, h);
  }

  #view(set: Set3D, through: boolean, glass: Glass, [across, up]: readonly [number, number]): PerspectiveCamera {
    if (!through) {
      this.#eye.aspect = across / up;
      this.#eye.updateProjectionMatrix();
    }
    const camera = through ? set.lens() : this.#eye;
    const dots = this.#renderer.getPixelRatio();
    const [wide, high] = [across * dots, up * dots];
    const graph = set.ready(camera, through ? undefined : this.#controls.target, wide);
    const focus = set.focus(camera, through);
    glass.take(this.#renderer, graph, camera, { wide, high, corners: through ? 0.13 : 0, focus });
    return camera;
  }

  end(): void {
    this.#leave();
    this.#controls.dispose();
    this.#glass.first.end();
    this.#glass.second.end();
    this.#renderer.dispose();
  }
}
