/** Something that a spring pulls: where it is, and how fast it moves. */
export interface Pulled {
  readonly at: number;
  readonly speed: number;
}

/** How hard a spring pulls, and how much slows it. It goes too far when `drag` is less than twice the root of `pull`. */
export interface Spring {
  readonly pull: number;
  readonly drag: number;
}

/** Long frames are taken in small steps, because a spring flies apart in large ones. */
const STEP = 1 / 240;

/** Moves something toward `goal` for some seconds. */
export function pulled({ at, speed }: Pulled, goal: number, { pull, drag }: Spring, seconds: number): Pulled {
  let [place, pace] = [at, speed];
  const steps = Math.max(1, Math.ceil(seconds / STEP));
  const part = seconds / steps;
  for (let step = 0; step < steps; step += 1) {
    pace += ((goal - place) * pull - pace * drag) * part;
    place += pace * part;
  }
  return { at: place, speed: pace };
}

/** Whether it has come to rest at `goal`, as far as anyone can see. */
export const rests = ({ at, speed }: Pulled, goal: number, near = 0.002): boolean =>
  Math.abs(goal - at) < near && Math.abs(speed) < near * 10;
