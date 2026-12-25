import { Vector3 } from "three";

/** A flat lamp, as Blender has it in the scene of the brand film. */
interface Lamp {
  readonly at: Triple;
  readonly to: Triple;
  readonly size: readonly [width: number, height: number];
  readonly colour: Triple;
  readonly watts: number;
  /** How far it is turned about the way it shines, in radians. */
  readonly turned?: number;
}

type Triple = readonly [number, number, number];

const PALE = [0.92, 0.96, 1] as const;
/** A tall window that only the glass sees. */
const tallWindow = (x: number): Lamp => ({
  at: [x, 1.9, 6.4],
  to: [x * 0.45, 0, 0.2],
  size: [0.2, 6],
  colour: PALE,
  watts: 34,
  turned: 0.55,
});

export const ON_CLAY: readonly Lamp[] = [
  { at: [-1.5, 3.6, 2.2], to: [0, 0, 0.1], size: [2.2, 0.7], colour: [1, 0.95, 0.88], watts: 260 },
  { at: [0.5, 1, 7], to: [0, 0, 0], size: [3, 3], colour: [1, 0.98, 0.96], watts: 90 },
  { at: [-4.2, -0.8, 0.9], to: [0, 0, 0.1], size: [0.8, 2], colour: [0.02, 0.13, 1], watts: 70 },
  { at: [4.2, -0.8, 0.9], to: [0, 0, 0.1], size: [0.8, 2], colour: [1, 0.035, 0.018], watts: 70 },
];

export const ON_GLASS: readonly Lamp[] = [
  { at: [-0.4, 3.4, 3.2], to: [0, 0, 0.1], size: [5, 0.35], colour: [1, 0.98, 0.95], watts: 130 },
  tallWindow(-2.5),
  tallWindow(0.35),
  tallWindow(3.1),
  { at: [-4.2, -0.5, 1.3], to: [0, 0, 0.1], size: [0.5, 3], colour: [0.1, 0.26, 1], watts: 120 },
  { at: [4.2, -0.5, 1.3], to: [0, 0, 0.1], size: [0.5, 3], colour: [1, 0.12, 0.07], watts: 100 },
  { at: [0, -3.5, 1.4], to: [0, 0, 0.1], size: [5, 0.25], colour: [0.8, 0.85, 1], watts: 35 },
];

interface Rig {
  readonly middle: { value: Vector3[] };
  /** From the middle to the middle of a side. */
  readonly right: { value: Vector3[] };
  readonly up: { value: Vector3[] };
  /** How bright its surface is. */
  readonly glow: { value: Vector3[] };
}

/** The lamps as a program takes them. */
export function hang(lamps: readonly Lamp[]): Rig {
  const rig: Rig = { middle: { value: [] }, right: { value: [] }, up: { value: [] }, glow: { value: [] } };
  for (const { at, to, size, colour, watts, turned = 0 } of lamps) {
    const back = new Vector3(...at).sub(new Vector3(...to)).normalize();
    const right = new Vector3(0, 1, 0).cross(back).normalize().applyAxisAngle(back, turned);
    const up = back.clone().cross(right);
    rig.middle.value.push(new Vector3(...at));
    rig.right.value.push(right.multiplyScalar(size[0] / 2));
    rig.up.value.push(up.multiplyScalar(size[1] / 2));
    rig.glow.value.push(new Vector3(...colour).multiplyScalar(watts / (Math.PI * size[0] * size[1])));
  }
  return rig;
}
