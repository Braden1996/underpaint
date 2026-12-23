import {
  type BufferGeometry,
  Color,
  DoubleSide,
  Mesh,
  MeshDistanceMaterial,
  MeshStandardMaterial,
  PointLight,
  type Scene,
  Vector3,
} from "three";

import { FULL } from "./air.ts";
import type { Prop, Triple } from "./desk.ts";
import { form, ring, usual } from "./forms.ts";

/** Each lamp that throws shadows draws the stage six times more. The strongest do, and the others only light. */
const SHADOWS = 4;
/** Thinner than this, a thing has gone. */
const GONE = 0.0005;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

/** A lamp stands in no lamp's shadow, or it would put itself out. It throws the shadow of the sun. */
const NOTHING = new MeshDistanceMaterial({ colorWrite: false, depthWrite: false });

/** One prop on the stage, with its light. */
export class Thing {
  readonly prop: Prop;
  readonly mesh: Mesh<BufferGeometry, MeshStandardMaterial>;
  readonly #light: PointLight | undefined;
  /** The size that the tube of a ring was made for. */
  #made = "";
  readonly #colours: readonly [own: Color, grey: Color];
  /** Whether it is too small to be seen in this frame. */
  gone = false;
  /** Whether the film crew took it away for this shot. */
  away = false;

  constructor(prop: Prop, shape: BufferGeometry, shadow: boolean) {
    this.prop = prop;
    const material = new MeshStandardMaterial({
      color: usual(prop.material, prop.colour),
      roughness: 0.9,
      side: DoubleSide,
    });
    const { r, g, b } = material.color;
    this.#colours = [material.color.clone(), new Color().setScalar(0.2126 * r + 0.7152 * g + 0.0722 * b)];
    this.mesh = new Mesh(shape, material);
    this.mesh.matrixAutoUpdate = false;
    this.mesh.castShadow = true;
    this.mesh.receiveShadow = !prop.glow;
    if (!prop.glow) return;
    material.emissive = new Color(prop.glow.colour);
    if (prop.glow.reach <= 0) return;
    this.mesh.customDistanceMaterial = NOTHING;
    this.#light = new PointLight(prop.glow.colour, 1, 0, 2);
    this.#light.castShadow = shadow;
    this.#light.shadow.bias = -0.004;
    this.#light.shadow.normalBias = 0.03;
  }

  addTo(scene: Scene): void {
    scene.add(this.mesh);
    if (this.#light) scene.add(this.#light);
  }

  /** Puts it where it is in this frame, with the size and the shine that it has there. */
  pose(at: number[]): void {
    const [wide, deep, high] = this.prop.size;
    const size: Triple = [at[12] ?? wide, at[13] ?? deep, at[14] ?? high];
    const shine = at[15] ?? 1;
    const middle = three(at, 0);
    const ways = [three(at, 3), three(at, 6), three(at, 9)] as const;
    this.gone = Math.min(...size) < GONE;
    if (this.prop.shape === "ring") this.#tube(size);
    else for (const [index, way] of ways.entries()) way.multiplyScalar(size.at(index) ?? 1);
    this.mesh.matrix.makeBasis(...ways).setPosition(middle);
    this.mesh.material.emissiveIntensity = 2.6 * shine;
    if (!this.#light || !this.prop.glow) return;
    this.#light.position.copy(middle);
    this.#light.intensity = FULL * this.prop.glow.reach ** 2 * shine;
  }

  /** Grey, as in the guide film. */
  set plain(on: boolean) {
    this.mesh.material.color.copy(this.#colours[on ? 1 : 0]);
  }

  /** What is not seen throws its shadow all the same, so no sun comes in through a wall that was taken away. */
  show(seen: boolean): void {
    this.mesh.visible = !this.gone;
    this.mesh.material.colorWrite = seen;
    this.mesh.material.depthWrite = seen;
  }

  /** A ring that grows keeps a round tube, so it can't be stretched. */
  #tube(size: Triple): void {
    const made = size.join();
    if (made === this.#made) return;
    this.#made = made;
    this.mesh.geometry.dispose();
    this.mesh.geometry = ring(size);
  }
}

/** Every prop of a scene, in its order. Things of one shape share their form. */
export const things = (props: Prop[]): Thing[] => {
  const forms = new Map<Prop["shape"], BufferGeometry>();
  const formOf = (shape: Prop["shape"]): BufferGeometry => {
    const made = forms.get(shape) ?? form(shape);
    forms.set(shape, made);
    return made;
  };
  const lamps = props.filter((prop) => (prop.glow?.reach ?? 0) > 0);
  lamps.sort((a, b) => (b.glow?.reach ?? 0) - (a.glow?.reach ?? 0));
  const strong = new Set(lamps.slice(0, SHADOWS));
  return props.map((prop) => new Thing(prop, formOf(prop.shape), strong.has(prop)));
};
