import {
  type BufferGeometry,
  Group,
  type Material,
  Mesh,
  MeshStandardMaterial,
  Quaternion,
  SphereGeometry,
  Vector3,
} from "three";

import data from "./dressed.json";
import { solid } from "./stand-in.ts";

const UP = new Vector3(0, 0, 1);
const ACROSS = new Vector3(1, 0, 0);
const HEAD: ReadonlySet<string> = new Set(["bare", "cap", "eyes", "hair", "head", "nose"]);

/** What each part of a body wears, as in examples/the-part.ts. */
interface Clothes {
  readonly top: string;
  readonly legs: string;
  readonly hair: string;
}
const CLOTHES: readonly [Clothes, Clothes] = [
  { top: "#a02a20", legs: "#2b2523", hair: "#3b2016" },
  { top: "#2a4aa8", legs: "#1d2026", hair: "#17130f" },
];

function colourOf(part: string, { top, legs, hair }: Clothes): string {
  switch (part) {
    case "forearm":
    case "shoulder":
    case "top":
    case "trunk":
    case "upperArm":
      return top;
    case "legs":
    case "shin":
    case "thigh":
      return legs;
    case "cap":
    case "hair":
      return hair;
    case "eyes":
      return "#14100e";
    case "foot":
      return "#1c1714";
    default:
      return "#c29274";
  }
}

/** Half a ball, open at the bottom: hair. */
const cap = (thick: number): BufferGeometry =>
  new SphereGeometry(thick, 28, 16, 0, Math.PI * 2, 0, Math.PI / 2 + 0.15).rotateX(Math.PI / 2);

interface Limb {
  readonly mesh: Mesh;
  readonly long: number;
  readonly isHead: boolean;
}

const point = (moment: readonly number[], index: number): Vector3 =>
  new Vector3(moment[index * 3], moment[index * 3 + 1], moment[index * 3 + 2]);

/** A person with a face, arms and clothes: what somebody who reads the scene sees, in the same place as the plain solid. */
export class Dressed {
  readonly group: Group = new Group();
  readonly #limbs: readonly Limb[];
  readonly #nape: number;

  constructor(index: number) {
    const { parts, thick, moments } = data[index] ?? { parts: [], thick: [], moments: [] };
    const first = moments[0] ?? [];
    const cloths = new Map<string, Material>();
    const clothOf = (part: string): Material => {
      const colour = colourOf(part, CLOTHES[index === 0 ? 0 : 1]);
      const cloth = cloths.get(colour) ?? new MeshStandardMaterial({ color: colour, roughness: 0.72 });
      cloths.set(colour, cloth);
      return cloth;
    };
    this.#nape = parts.indexOf("neck") * 2 + 1;
    this.#limbs = parts.map((part, at) => {
      const long = Math.max(0.0001, point(first, at * 2).distanceTo(point(first, at * 2 + 1)));
      const [below = 0, above = 0] = thick[at] ?? [];
      const mesh = new Mesh(part === "cap" ? cap(below) : solid(long, below, above), clothOf(part));
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      this.group.add(mesh);
      return { mesh, long, isHead: HEAD.has(part) };
    });
  }

  /** Where every part is at each moment of the walk. */
  static moments(index: number): readonly (readonly number[])[] {
    return data[index]?.moments ?? [];
  }

  pose(moment: readonly number[], yaw = 0, pitch = 0): void {
    const nape = point(moment, this.#nape);
    const turn = new Quaternion().setFromAxisAngle(UP, yaw).multiply(new Quaternion().setFromAxisAngle(ACROSS, pitch));
    for (const [at, { mesh, long, isHead }] of this.#limbs.entries()) {
      const from = point(moment, at * 2);
      const to = point(moment, at * 2 + 1);
      if (isHead) {
        from.sub(nape).applyQuaternion(turn).add(nape);
        to.sub(nape).applyQuaternion(turn).add(nape);
      }
      const way = to.sub(from);
      mesh.position.copy(from);
      mesh.scale.z = way.length() / long;
      mesh.quaternion.setFromUnitVectors(UP, way.normalize());
    }
  }
}
