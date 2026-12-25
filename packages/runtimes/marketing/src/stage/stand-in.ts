import { Group, LatheGeometry, type Material, Mesh, Quaternion, Vector2, Vector3 } from "three";

import type { Track } from "./walk.ts";

const UP = new Vector3(0, 0, 1);
const ACROSS = new Vector3(1, 0, 0);
/** Steps in each round end of a solid. */
const ROUND = 14;

/** A solid with round ends that stands on the ground and is `long` metres high. */
export function solid(long: number, below: number, above: number, sides = 48): LatheGeometry {
  const outline: Vector2[] = [];
  for (let step = 0; step <= ROUND; step += 1) {
    const turn = ((step / ROUND - 1) * Math.PI) / 2;
    outline.push(new Vector2(Math.max(1e-4, Math.cos(turn) * below), Math.sin(turn) * below));
  }
  for (let step = 0; step <= ROUND; step += 1) {
    const turn = ((step / ROUND) * Math.PI) / 2;
    outline.push(new Vector2(Math.max(1e-4, Math.cos(turn) * above), long + Math.sin(turn) * above));
  }
  return new LatheGeometry(outline, sides).rotateX(Math.PI / 2);
}

interface Limb {
  readonly mesh: Mesh;
  readonly long: number;
  /** Which two points of a moment it goes between. */
  readonly ends: readonly [number, number];
  readonly isHead: boolean;
}

const point = (moment: readonly number[], index: number): Vector3 =>
  new Vector3(moment[index * 3], moment[index * 3 + 1], moment[index * 3 + 2]);

/** One plain solid for a person, as the video model gets it. The head can turn a little further than the scene says. */
export class StandIn {
  readonly group: Group = new Group();
  readonly #head = new Group();
  readonly #limbs: readonly Limb[];

  constructor({ tall, thick, moments }: Track, material: Material) {
    const [neck = 0, throat = 0, jaw = 0, brow = 0, tip = 0, bridge = 0] = thick;
    const first = moments[0] ?? [];
    const limb = (from: number, to: number, below: number, above: number, isHead = false): Limb => {
      const long = Math.max(0.001, point(first, from).distanceTo(point(first, to)));
      const mesh = new Mesh(solid(long, below, above), material);
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      (isHead ? this.#head : this.group).add(mesh);
      return { mesh, long, ends: [from, to], isHead };
    };
    this.group.add(this.#head);
    this.#limbs = [
      limb(0, 1, 0.085 * tall, 0.095 * tall),
      limb(1, 2, 0.095 * tall, 0.105 * tall),
      limb(2, 3, neck, throat),
      limb(4, 5, jaw, brow, true),
      limb(6, 7, tip, bridge, true),
    ];
  }

  /** Puts every solid where the moment has it, and turns the head by `yaw` and `pitch` on top. */
  pose(moment: readonly number[], yaw = 0, pitch = 0): void {
    const nape = point(moment, 3);
    this.#head.position.copy(nape);
    this.#head.quaternion.setFromAxisAngle(UP, yaw).multiply(new Quaternion().setFromAxisAngle(ACROSS, pitch));
    for (const { mesh, long, ends, isHead } of this.#limbs) {
      const from = point(moment, ends[0]);
      const way = point(moment, ends[1]).sub(from);
      mesh.position.copy(isHead ? from.sub(nape) : from);
      mesh.scale.z = way.length() / long;
      mesh.quaternion.setFromUnitVectors(UP, way.normalize());
    }
  }
}
