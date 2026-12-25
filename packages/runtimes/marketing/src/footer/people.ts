/** Where the crowd stands: columns to each side of the middle, and rows from the front to the back. */
const COLUMNS = 5;
const ROWS = 5;
/** How far from their place somebody strolls, in metres, and how much room they keep to others. */
const FAR = 1.3;
const ROOM = 0.62;
/** Nobody comes nearer than this: it is a little more than one of them is wide. */
const TOUCHES = 0.4;
/** How long somebody stands before they go somewhere else, in seconds, at least and at most. */
const STANDS = [1.5, 8] as const;
/** How much of the way to a new pace somebody gets in a second. */
const EASES = 2.6;

export interface Extra {
  /** The place that they come back to. */
  readonly home: readonly [number, number];
  readonly tall: number;
  /** How fast they walk, in metres a second. */
  readonly pace: number;
  readonly phase: number;
  x: number;
  y: number;
  /** Their speed. */
  across: number;
  along: number;
  goal: [number, number];
  /** Seconds until they go on. */
  waits: number;
  yaw: number;
  pitch: number;
}

export type Dice = () => number;

/** The same numbers every time, so that the crowd is the same on every visit. */
export function dice(seed: number): Dice {
  let state = seed;
  return () => {
    state = (state * 16_807) % 2_147_483_647;
    return state / 2_147_483_647;
  };
}

export function gather(roll: Dice): Extra[] {
  const extras: Extra[] = [];
  for (let row = 0; row < ROWS; row += 1) {
    for (let column = -COLUMNS; column <= COLUMNS; column += 1) {
      const x = column * 1.62 + (row % 2) * 0.81 + (roll() - 0.5) * 0.7;
      const y = row * 1.3 + (roll() - 0.5) * 0.7;
      extras.push({
        home: [x, y],
        tall: 0.93 + roll() * 0.16,
        pace: 0.45 + roll() * 0.45,
        phase: roll() * 6,
        x,
        y,
        across: 0,
        along: 0,
        goal: [x, y],
        waits: roll() * STANDS[1],
        yaw: roll() - 0.5,
        pitch: 0,
      });
    }
  }
  return extras;
}

/** Everybody strolls about for `passed` seconds, and steps aside for whoever comes too near. */
export function stroll(extras: readonly Extra[], passed: number, roll: Dice): void {
  for (const one of extras) {
    const [across, along] = [one.goal[0] - one.x, one.goal[1] - one.y];
    const left = Math.hypot(across, along);
    let [wantsX, wantsY] = [0, 0];
    if (one.waits > 0) {
      one.waits -= passed;
      if (one.waits <= 0) {
        const [turn, far] = [roll() * Math.PI * 2, FAR * (0.4 + 0.6 * roll())];
        one.goal = [one.home[0] + Math.cos(turn) * far, one.home[1] + Math.sin(turn) * far];
      }
    } else if (left < 0.12) {
      one.waits = STANDS[0] + roll() * (STANDS[1] - STANDS[0]);
    } else {
      const pace = one.pace * Math.min(1, left / 0.4);
      [wantsX, wantsY] = [(across / left) * pace, (along / left) * pace];
    }
    for (const other of extras) {
      const [x, y] = [one.x - other.x, one.y - other.y];
      const between = Math.hypot(x, y);
      if (other !== one && between < ROOM && between > 0) {
        const push = ((ROOM - between) / ROOM) * 1.6;
        wantsX += (x / between) * push;
        wantsY += (y / between) * push;
      }
    }
    const share = Math.min(1, passed * EASES);
    one.across += (wantsX - one.across) * share;
    one.along += (wantsY - one.along) * share;
    one.x += one.across * passed;
    one.y += one.along * passed;
  }
  part(extras);
}

/** Moves two that touch apart, each by half of what is missing. */
function part(extras: readonly Extra[]): void {
  for (const [index, one] of extras.entries()) {
    for (const other of extras.slice(index + 1)) {
      const [x, y] = [one.x - other.x, one.y - other.y];
      const between = Math.hypot(x, y);
      if (between < TOUCHES && between > 0) {
        const share = (TOUCHES - between) / between / 2;
        one.x += x * share;
        one.y += y * share;
        other.x -= x * share;
        other.y -= y * share;
      }
    }
  }
}
