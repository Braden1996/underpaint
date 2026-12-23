import { type BufferGeometry, Group, Mesh, MeshStandardMaterial, Quaternion, Vector3 } from "three";

import type { Performer } from "./desk.ts";
import { limb } from "./forms.ts";

const UP = new Vector3(0, 0, 1);
/** Numbers for each part of a body. */
const PART = 8;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

interface Solid {
  mesh: Mesh<BufferGeometry, MeshStandardMaterial>;
  long: number;
}

/** One solid for each person, with a head that shows which way they look: what the guide film shows of them. */
export class Blob {
  readonly group: Group = new Group();
  readonly #material: MeshStandardMaterial;
  readonly #feet: number[];
  readonly #neck: number;
  /** The place of the bones of the head, each with its solid. */
  readonly #head: { at: number; solid: Solid }[];
  readonly #legs: Solid;
  readonly #trunk: Solid;
  readonly #tall: number;

  constructor(person: Performer, names: string[], first: number[], colour: string) {
    const places = (name: string): number[] => names.flatMap((one, at) => (one === name ? [at * PART] : []));
    this.#material = new MeshStandardMaterial({ color: colour, roughness: 0.85 });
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

  pose(numbers: number[]): void {
    const { hips, ground, neck } = this.#axis(numbers);
    stand(this.#legs, ground, hips);
    stand(this.#trunk, hips, neck);
    for (const { at, solid } of this.#head) stand(solid, three(numbers, at), three(numbers, at + 4));
  }

  #axis(numbers: number[]): { hips: Vector3; ground: Vector3; neck: Vector3 } {
    const hips = three(numbers, 0);
    const ground = new Vector3();
    for (const at of this.#feet) ground.addScaledVector(three(numbers, at), 1 / this.#feet.length);
    const up = hips.clone().sub(ground).normalize();
    return { hips, ground: ground.addScaledVector(up, 0.07 * this.#tall), neck: three(numbers, this.#neck) };
  }

  #add(long: number, from: number, to: number): Solid {
    const mesh = new Mesh(limb(long, Math.max(0.001, from), Math.max(0.001, to)), this.#material);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    this.group.add(mesh);
    return { mesh, long: Math.max(0.001, long) };
  }
}

/** Puts a solid between two places. */
const stand = ({ mesh, long }: Solid, from: Vector3, to: Vector3): void => {
  const way = to.clone().sub(from);
  mesh.position.copy(from);
  mesh.scale.set(1, 1, way.length() / long);
  mesh.quaternion.copy(new Quaternion().setFromUnitVectors(UP, way.normalize()));
};
