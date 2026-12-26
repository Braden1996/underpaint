import type { Camera, Material } from "three";
import { Vector3 } from "three";

/** Something that is drawn, and whom it belongs to. The ground and the sky belong to nobody. */
export interface Coat {
  id?: string;
  paint: Material;
  /** Whether a viewer sees it from here. What they don't see still throws its shadow. */
  seen: boolean;
  /** Whether it never hides anything, as the sky and a line. */
  isFlat?: boolean;
}

/** Things of one group, for the camera that looks at them now. */
export interface Layer {
  /** How far their edge fades, as a share of the width of the picture. */
  reach: number;
  /** Metres from the camera to the nearest of them. What stands before that keeps its own edge. */
  near: number;
  /** Lets only them be drawn. All else still hides what is behind it. */
  only: () => void;
}

/** What is out of focus in one picture. */
export interface Focus {
  layers: readonly Layer[];
  /** How far the whole picture is out of focus, as a share of its width. */
  whole: number;
  /** Lets all be drawn but what is in a layer. */
  rest: () => void;
  /** Lets everything be drawn again. */
  all: () => void;
}

const set = (coats: readonly Coat[], how: (coat: Coat) => { colour: boolean; depth: boolean }): void => {
  for (const coat of coats) {
    const { colour, depth } = how(coat);
    coat.paint.colorWrite = coat.seen && colour;
    coat.paint.depthWrite = coat.seen && depth;
  }
};

/** The ground, the sky and the lines of the camera: `isDeep` when it can hide something. */
export const plainCoat = (paint: Material, isDeep: boolean): Coat => ({
  paint,
  seen: true,
  isFlat: !isDeep,
});

/** Where a member of a group is, and how large it is. */
export interface Member {
  id: string;
  at: Vector3;
  size: number;
}

/** How far a group is from the camera, as its largest part in the picture has it, and how far its nearest part is. */
export const farOf = (
  members: readonly Member[],
  of: ReadonlySet<string>,
  camera: Camera,
): { far: number; near: number } | undefined => {
  const eye = camera.getWorldPosition(new Vector3());
  const ahead = camera.getWorldDirection(new Vector3());
  let [sum, all, near] = [0, 0, Number.POSITIVE_INFINITY];
  for (const { id, at, size } of members) {
    if (!of.has(id)) continue;
    const deep = at.clone().sub(eye).dot(ahead);
    if (deep + size / 2 <= 0) continue;
    const far = Math.max(0.1, deep);
    const weight = (size / far) ** 2;
    [sum, all, near] = [sum + far * weight, all + weight, Math.min(near, far - size / 2)];
  }
  return all > 0 ? { far: sum / all, near: Math.max(0.05, near) } : undefined;
};

const has = (of: ReadonlySet<string>, { id }: Coat): boolean => id !== undefined && of.has(id);
const isDeep = ({ isFlat = false }: Coat): boolean => !isFlat;

/** Draws the parts of a stage apart. */
export const apart = (
  coats: readonly Coat[],
  groups: readonly { of: ReadonlySet<string>; reach: number; near: number }[],
  whole: number,
): Focus => {
  return {
    whole,
    // The farthest first, so that a near group lies over it.
    layers: groups
      .toSorted((one, other) => other.near - one.near)
      .map(({ of, reach, near }) => ({
        reach,
        near,
        only: () => {
          set(coats, (coat) => ({ colour: has(of, coat), depth: isDeep(coat) }));
        },
      })),
    rest: () => {
      set(coats, (coat) => {
        const isOut = groups.some(({ of }) => has(of, coat));
        return { colour: !isOut, depth: !isOut && isDeep(coat) };
      });
    },
    all: () => {
      set(coats, (coat) => ({ colour: true, depth: isDeep(coat) }));
    },
  };
};
