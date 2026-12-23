import type { Progress } from "@underpaint/design";

import { type Desk, filmed, type Key, pictureOf, type Shot } from "./desk.ts";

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

/** In the order of the work. A list of shots is grouped by them. */
export const ORDER = [FAULTY.name, STAGED.name, "Pictures under way", READY.name, FILMED.name];

/** Who is seen in a shot, as far as its key frames say. */
export const seenIn = (desk: Desk, shot: string): string[] => [
  ...new Set(desk.keys.flatMap((key) => (key.shot === shot ? key.people : []))),
];

/** Read from what is really there: the findings of the checks, the takes, and the pictures of the room and the people. */
export const stateOf = (desk: Desk, shot: Shot): State => {
  const isFaulty = desk.findings.some(({ at }) => {
    const film = filmed(desk, at);
    return film >= shot.start && film < shot.end;
  });
  if (isFaulty) return FAULTY;
  if (desk.takes.length > 0) return FILMED;
  const wanted = [shot.id, ...seenIn(desk, shot.id)];
  const there = wanted.filter((of) => pictureOf(desk, of) !== undefined).length;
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
export const stateOfScene = (desk: Desk): State =>
  desk.shots
    .map((shot) => stateOf(desk, shot))
    .toSorted((one, other) => ORDER.indexOf(one.name) - ORDER.indexOf(other.name))[0] ?? STAGED;

/** How much a picture of this key frame settles for a video model. */
export const weightOf = ({ worth }: Key): { of: 1 | 2 | 3; name: string } => {
  if (worth >= 0.65) return { of: 3, name: "High" };
  return worth >= 0.45 ? { of: 2, name: "Medium" } : { of: 1, name: "Low" };
};
