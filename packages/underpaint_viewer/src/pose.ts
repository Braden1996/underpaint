import type { Frame, Shot } from "./desk.ts";

const between = (from: number[], to: number[], share: number): number[] =>
  from.map((value, index) => value + ((to[index] ?? value) - value) * share);

/** Where everything is at one second of the film: evenly between the two frames beside it, and never over a cut. */
export const poseAt = (shot: Shot, time: number): Frame => {
  const { frames } = shot.track;
  const share = Math.min(1, Math.max(0, (time - shot.start) / (shot.end - shot.start)));
  const place = share * (frames.length - 1);
  const from = frames[Math.floor(place)];
  const to = frames[Math.ceil(place)];
  if (!from || !to) throw new Error(`shot ${shot.id} has no frames`);
  const part = place - Math.floor(place);
  const all = (a: number[][], b: number[][]): number[][] =>
    a.map((values, index) => between(values, b[index] ?? values, part));
  return {
    camera: between(from.camera, to.camera, part),
    people: all(from.people, to.people),
    skirts: all(from.skirts, to.skirts),
    props: all(from.props, to.props),
  };
};

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** The part of the picture that somebody fills, from 0 to 1, or nothing when they are outside it. */
export const boxOf = (bones: number[], camera: number[], aspect: number): Box | undefined => {
  const [ex = 0, ey = 0, ez = 0, ax = 0, ay = 0, az = 0, ux = 0, uy = 0, uz = 0, lens = 35] = camera;
  const right = [ay * uz - az * uy, az * ux - ax * uz, ax * uy - ay * ux] as const;
  let [left, top, most, low] = [1, 1, 0, 0];
  for (let at = 0; at < bones.length; at += 4) {
    const [x, y, z] = [(bones[at] ?? 0) - ex, (bones[at + 1] ?? 0) - ey, (bones[at + 2] ?? 0) - ez];
    const far = x * ax + y * ay + z * az;
    if (far < 0.1) continue;
    const scale = lens / 18 / far / 2;
    const wide = (bones[at + 3] ?? 0) * scale;
    const across = (x * right[0] + y * right[1] + z * right[2]) * scale + 0.5;
    const down = 0.5 - (x * ux + y * uy + z * uz) * scale * aspect;
    left = Math.min(left, across - wide);
    most = Math.max(most, across + wide);
    top = Math.min(top, down - wide * aspect);
    low = Math.max(low, down + wide * aspect);
  }
  [left, top, most, low] = [Math.max(0, left), Math.max(0, top), Math.min(1, most), Math.min(1, low)];
  return most - left > 0.01 && low - top > 0.01 ? { left, top, width: most - left, height: low - top } : undefined;
};
