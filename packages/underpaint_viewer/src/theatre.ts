import { CustomToneMapping, PCFShadowMap, PerspectiveCamera, type Vector3, WebGLRenderer } from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

import { developAsFilm } from "./air.ts";
import type { Set3D, Stand } from "./set.ts";

/** Draws one scene after another on one canvas, and a second view of it on another. */
export class Theatre {
  readonly #canvas: HTMLCanvasElement;
  readonly #renderer: WebGLRenderer;
  readonly #eye = new PerspectiveCamera(40, 1, 0.02, 200);
  readonly #controls: OrbitControls;
  /** Where the viewer stood in each scene, to come back to. */
  readonly #stands = new Map<string, Stand>();
  #set: Set3D | undefined;
  #through = false;
  #wide = 1;
  #high = 1;
  #second: HTMLCanvasElement | undefined;
  /** Who or what the viewer goes along with, and where it was. */
  #subject: { id: string; place: Vector3 } | undefined;

  /** Whom to turn to as soon as they have a place. */
  #wanted: { id: string; follow: boolean } | undefined;

  /** While it plays the second view keeps the shadows of the picture before. Drawing them takes the longest. */
  hurries = false;
  /** After every picture, with the place of each head in it, from 0 to 1. */
  onDraw: (heads: (readonly [number, number] | undefined)[]) => void = () => undefined;

  constructor(canvas: HTMLCanvasElement) {
    developAsFilm();
    this.#canvas = canvas;
    this.#renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.#renderer.toneMapping = CustomToneMapping;
    this.#renderer.shadowMap.enabled = true;
    this.#renderer.shadowMap.type = PCFShadowMap;
    this.#eye.up.set(0, 0, 1);
    this.#controls = new OrbitControls(this.#eye, canvas);
    this.#controls.maxPolarAngle = Math.PI * 0.495;
    this.#controls.addEventListener("change", () => {
      this.draw();
    });
  }

  /** Puts another scene on, or the same one after a change to its script. The viewer stays where they stood. */
  put(set: Set3D): void {
    this.#leave();
    this.#set = set;
    this.#subject = undefined;
    this.#wanted = undefined;
    this.#stand(this.#stands.get(set.scene.script) ?? set.home);
  }

  #stand([eye, target]: Stand): void {
    this.#eye.position.copy(eye);
    this.#controls.target.copy(target);
    this.#controls.update();
  }

  #leave(): void {
    if (!this.#set) return;
    this.#stands.set(this.#set.scene.script, [this.#eye.position.clone(), this.#controls.target.clone()]);
    this.#set.end();
    this.#set = undefined;
  }

  /** Looks through the film camera, or from anywhere. */
  look(through: boolean): void {
    this.#through = through;
    this.#controls.enabled = !through;
    this.draw();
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
    this.draw();
  }

  /** Turns the view to somebody or something, comes near, and goes along with it. */
  goTo(id: string, follow = false): void {
    const found = this.#set?.whereIs(id);
    // Before the first pose nothing has a place. The next move of the scene looks again.
    this.#wanted = found ? undefined : { id, follow };
    if (!found) return;
    const { place, size } = found;
    const away = this.#eye.position.clone().sub(this.#controls.target);
    this.#controls.target.copy(place);
    this.#eye.position.copy(place).add(away.setLength(size * 2.1));
    this.#subject = follow ? { id, place } : undefined;
    this.#controls.update();
    this.draw();
  }

  /** The scene has moved on. */
  moved(): void {
    if (this.#wanted) this.goTo(this.#wanted.id, this.#wanted.follow);
    const now = this.#subject && this.#set?.whereIs(this.#subject.id)?.place;
    if (this.#subject && now) {
      const by = now.clone().sub(this.#subject.place);
      this.#eye.position.add(by);
      this.#controls.target.add(by);
      this.#subject.place = now;
      this.#controls.update();
    } else if (this.#set?.isLost(this.#eye)) {
      this.#stand(this.#set.overlook());
    }
    this.draw();
  }

  whoAt(across: number, up: number): string | undefined {
    const set = this.#set;
    return set?.whoAt(across, up, this.#through ? set.lens() : this.#eye);
  }

  draw(): void {
    const set = this.#set;
    if (!set) return;
    if (this.#second) this.#copy(set, this.#second);
    this.#renderer.setViewport(0, 0, this.#wide, this.#high);
    this.#renderer.setScissorTest(false);
    const camera = this.#view(set, this.#through, this.#wide / this.#high);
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
    this.#view(set, !this.#through, wide / high);
    this.#renderer.shadowMap.autoUpdate = true;
    const [w, h] = [Math.floor(wide * dots), Math.floor(high * dots)];
    if (to.width !== w || to.height !== h) [to.width, to.height] = [w, h];
    to.getContext("2d")?.drawImage(this.#canvas, 0, this.#canvas.height - h, w, h, 0, 0, w, h);
  }

  #view(set: Set3D, through: boolean, shape: number): PerspectiveCamera {
    if (!through) {
      this.#eye.aspect = shape;
      this.#eye.updateProjectionMatrix();
    }
    const camera = through ? set.lens() : this.#eye;
    set.draw(this.#renderer, camera, through ? undefined : this.#controls.target);
    return camera;
  }

  end(): void {
    this.#leave();
    this.#controls.dispose();
    this.#renderer.dispose();
  }
}
