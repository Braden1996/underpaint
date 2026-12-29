import type { Shot } from "./desk.ts";
import type { Movie, Scene } from "./movie.ts";

export const sceneAt = ({ scenes }: Movie, time: number): Scene => {
  const found = scenes.find((scene) => time < scene.end) ?? scenes.at(-1);
  if (!found) throw new Error("this movie has no scenes");
  return found;
};

export const shotAt = (scene: Scene, time: number): Shot => {
  const found = scene.shots.find((shot) => time < shot.end) ?? scene.shots.at(-1);
  if (!found) throw new Error("this scene has no shots");
  return found;
};

export const sceneOf = ({ scenes }: Movie, script: string): Scene | undefined =>
  scenes.find((scene) => scene.script === script);

export const shotOf = (scene: Scene | undefined, id: string): Shot | undefined =>
  scene?.shots.find((shot) => shot.id === id);

/** The last key frame that has come by, in the shot that is showing. */
export const keyAt = (scene: Scene, time: number): number => {
  const shot = shotAt(scene, time).id;
  const last = scene.keys.findLastIndex((key) => key.shot === shot && key.film <= time + 0.05);
  return last < 0 ? scene.keys.findIndex((key) => key.shot === shot) : last;
};

/** The places of the key frames of a shot in the list of its scene. */
export const keysOf = (scene: Scene, shot: string): number[] =>
  scene.keys.flatMap((key, at) => (key.shot === shot ? [at] : []));

/** So many pictures of a shot in a row, as on a film strip: each is the key frame that has come by last. */
export const stillsOf = (scene: Scene, shot: Shot, count: number): number[] => {
  const keys = keysOf(scene, shot.id);
  const many = Math.max(1, count);
  return Array.from({ length: many }, (_, index) => {
    const time = shot.start + ((index + 0.5) / many) * (shot.end - shot.start);
    return keys.findLast((at) => (scene.keys.at(at)?.film ?? 0) <= time) ?? keys.at(0) ?? 0;
  });
};

/** The second of the movie at a second of the scene. */
export const filmed = (scene: Scene, time: number): number => {
  const plans = scene.scene.shots.map((plan, index) => ({ from: plan.from, shot: scene.shots.at(index) }));
  const found = plans.find(
    ({ from, shot }) => shot !== undefined && time >= from && time <= from + shot.end - shot.start,
  );
  return found?.shot ? time - found.from + found.shot.start : scene.start;
};
