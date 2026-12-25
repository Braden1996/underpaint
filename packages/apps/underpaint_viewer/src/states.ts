import type { Progress } from "@underpaint/design";

import { type Key, pictureOf, type Shot } from "./desk.ts";
import { filmed } from "./find.ts";
import type { Scene } from "./movie.ts";

/** How far a shot is on its way from a script to a film. */
export interface State {
  progress: Progress;
  /** From 0 to 1, while it is under way. */
  share: number;
  name: string;
  /** What that means. */
  means: string;
}

const STAGED: State = {
  progress: "waiting",
  share: 0,
  name: "Staged",
  means: "It plays in 3D, and has no pictures yet",
};
const FILMED: State = { progress: "done", share: 1, name: "Filmed", means: "A take shows it" };
const READY: State = {
  progress: "ready",
  share: 0.75,
  name: "Ready to film",
  means: "The room and everybody in it have a picture",
};
const FAULTY: State = { progress: "fault", share: 0, name: "Has a problem", means: "The checks found something in it" };

/** In the order of the work. */
const ORDER = [FAULTY.name, STAGED.name, "Pictures under way", READY.name, FILMED.name];

/** Who of the cast is in the picture during a shot. */
export const facesIn = (scene: Scene, shot: Shot): string[] =>
  scene.people.map(({ id }) => id).filter((id) => shot.sights.some(({ of }) => of === id));

/** Read from what is really there: the findings of the checks, the takes, and the pictures of the room and the people. */
export const stateOf = (scene: Scene, shot: Shot): State => {
  const isFaulty = scene.findings.some(({ at }) => {
    const film = filmed(scene, at);
    return film >= shot.start && film < shot.end;
  });
  if (isFaulty) return FAULTY;
  if (scene.takes.length > 0) return FILMED;
  const wanted = [shot.id, ...facesIn(scene, shot)];
  const there = wanted.filter((of) => pictureOf(scene, of) !== undefined).length;
  if (there === 0) return STAGED;
  if (there === wanted.length) return READY;
  return {
    progress: "going",
    share: there / wanted.length,
    name: "Pictures under way",
    means: `${there} of ${wanted.length} pictures are there`,
  };
};

/** The state of the shot that is least far. */
export const stateOfScene = (scene: Scene): State =>
  scene.shots
    .map((shot) => stateOf(scene, shot))
    .toSorted((one, other) => ORDER.indexOf(one.name) - ORDER.indexOf(other.name))[0] ?? STAGED;

/** How much a picture of this key frame settles for a video model. */
export const weightOf = ({ worth }: Key): { of: 1 | 2 | 3; name: string } => {
  if (worth >= 0.65) return { of: 3, name: "High" };
  return worth >= 0.45 ? { of: 2, name: "Medium" } : { of: 1, name: "Low" };
};
