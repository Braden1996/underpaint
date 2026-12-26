import type { Frame, Take, Track } from "./scene.ts";

const between = (from: number[], to: number[], share: number): number[] =>
  from.map((value, index) => value + ((to[index] ?? value) - value) * share);

/** Where everything is at one second of the film: evenly between the two frames beside it, and never over a cut. */
export const poseAt = (shot: Take, { frames }: Track, time: number): Frame => {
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
    loose: all(from.loose ?? [], to.loose ?? []),
    soft: between(from.soft ?? [], to.soft ?? [], part),
  };
};
