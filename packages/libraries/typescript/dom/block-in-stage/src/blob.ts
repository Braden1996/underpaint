import { type BufferGeometry, Group, Mesh, Quaternion, Vector3 } from "three";

import type { Performer } from "./scene.ts";
import { limb } from "./forms.ts";
import { type Block, pushed } from "./melt.ts";
import type { Surface } from "./surface.ts";

const UP = new Vector3(0, 0, 1);
/** Numbers for each part of a body. */
const PART = 8;
/** Rows of corners along a solid: enough for the straight sides of a block. */
const ROWS = 14;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

interface Solid {
  mesh: Mesh;
  long: number;
  /** Its corners before anything pushes them. */
  own: Float32Array;
}

/** One solid for each person, with a head that shows which way they look: what the guide film shows of them. */
export class Blob {
  readonly group: Group = new Group();
  /** What it is painted with. */
  readonly material: Surface;
  readonly #feet: number[];
  readonly #neck: number;
  /** The place of the bones of the head, each with its solid. */
  readonly #head: { at: number; solid: Solid }[];
  readonly #legs: Solid;
  readonly #trunk: Solid;
  readonly #tall: number;
  #isMelted = false;

  constructor(person: Performer, names: string[], first: number[], material: Surface) {
    const places = (name: string): number[] => names.flatMap((one, at) => (one === name ? [at * PART] : []));
    this.material = material;
    this.#feet = places("foot");
    this.#neck = places("neck").at(0) ?? 0;
    // A big head takes from the body, as in the film.
    this.#tall = person.height / (1 + 0.13 * ((person.build?.head ?? 1) - 1));
    const broad = this.#tall * (person.build?.wide ?? 1);
    const { hips, ground, neck } = this.#axis(first);
    this.#legs = this.#add(hips.distanceTo(ground), 0.085 * broad, 0.095 * broad);
    this.#trunk = this.#add(neck.distanceTo(hips), 0.095 * broad, 0.105 * broad);
    this.#head = ["neck", "head", "nose"].flatMap((name) =>
      places(name).map((at) => {
        const long = three(first, at).distanceTo(three(first, at + 4));
        return { at, solid: this.#add(long, first[at + 3] ?? 0.1, first[at + 7] ?? 0.1) };
      }),
    );
  }

  pose(numbers: number[], block?: Block): void {
    const { hips, ground, neck } = this.#axis(numbers);
    stand(this.#legs, ground, hips);
    stand(this.#trunk, hips, neck);
    for (const { at, solid } of this.#head) stand(solid, three(numbers, at), three(numbers, at + 4));
    if (block) this.#melt(block);
    else if (this.#isMelted) this.#set();
  }

  get #solids(): Solid[] {
    return [this.#legs, this.#trunk, ...this.#head.map(({ solid }) => solid)];
  }

  /** Pushes every corner out to a block of room, as `melt.rs` does. */
  #melt(block: Block): void {
    const parts = this.#solids.map((solid) => ({ ...solid, corners: cornersOf(solid) }));
    const all = parts.flatMap(({ corners }) => corners);
    const middle = all.reduce((sum, corner) => sum.add(corner), new Vector3()).divideScalar(all.length);
    for (const { mesh, corners } of parts) {
      const back = mesh.matrix.clone().invert();
      write(mesh.geometry, corners, (corner) =>
        new Vector3(...pushed(corner.toArray(), middle.toArray(), block)).applyMatrix4(back),
      );
    }
    this.#isMelted = true;
  }

  /** Is a body again. */
  #set(): void {
    for (const { mesh, own } of this.#solids) {
      mesh.geometry.getAttribute("position").array.set(own);
      renew(mesh.geometry);
    }
    this.#isMelted = false;
  }

  #axis(numbers: number[]): { hips: Vector3; ground: Vector3; neck: Vector3 } {
    const hips = three(numbers, 0);
    const ground = new Vector3();
    for (const at of this.#feet) ground.addScaledVector(three(numbers, at), 1 / this.#feet.length);
    const up = hips.clone().sub(ground).normalize();
    return { hips, ground: ground.addScaledVector(up, 0.07 * this.#tall), neck: three(numbers, this.#neck) };
  }

  #add(long: number, from: number, to: number): Solid {
    const mesh = new Mesh(limb(long, Math.max(0.001, from), Math.max(0.001, to), ROWS), this.material);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    this.group.add(mesh);
    const own = new Float32Array(mesh.geometry.getAttribute("position").array);
    return { mesh, long: Math.max(0.001, long), own };
  }
}

/** Where each corner of a solid is on the stage. */
const cornersOf = ({ mesh, own }: Solid): Vector3[] => {
  mesh.updateMatrix();
  const corners: Vector3[] = [];
  for (let at = 0; at < own.length; at += 3) corners.push(new Vector3().fromArray(own, at).applyMatrix4(mesh.matrix));
  return corners;
};

const write = (shape: BufferGeometry, corners: readonly Vector3[], to: (corner: Vector3) => Vector3): void => {
  const places = shape.getAttribute("position");
  for (const [index, corner] of corners.entries()) places.setXYZ(index, ...to(corner).toArray());
  renew(shape);
};

const renew = (shape: BufferGeometry): void => {
  shape.getAttribute("position").needsUpdate = true;
  shape.computeVertexNormals();
  shape.computeBoundingSphere();
};

/** Puts a solid between two places. */
const stand = ({ mesh, long }: Solid, from: Vector3, to: Vector3): void => {
  const way = to.clone().sub(from);
  mesh.position.copy(from);
  mesh.scale.set(1, 1, way.length() / long);
  mesh.quaternion.copy(new Quaternion().setFromUnitVectors(UP, way.normalize()));
};
