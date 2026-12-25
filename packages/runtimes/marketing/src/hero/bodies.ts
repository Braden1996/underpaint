import { clamp } from "../lib/share.ts";

/** What a piece of glass looks like at rest. Sizes are shares of its `size`. */
export interface Form {
  /** How large it is, as a share of the first one. */
  readonly size: number;
  /** Half of how wide and how high it is, and how round its corners are. */
  readonly half: readonly [number, number];
  readonly corner: number;
  /** A round piece with this many soft points, and how far they stand out. A piece without points is a box. */
  readonly points: number;
  readonly out: number;
}

export interface Body {
  readonly form: Form;
  size: number;
  x: number;
  y: number;
  /** In pixels a second. */
  across: number;
  down: number;
  turn: number;
  spin: number;
  /** How far it is squashed: along which way, held as two numbers that add up when it is hit from two sides. */
  squash: [number, number];
  back: [number, number];
  /** How much its edge shakes after a hit, from 0 to 1. */
  shake: number;
  isHeld: boolean;
}

/** Left, top, right and bottom of where the glass may go. */
export type Room = readonly [number, number, number, number];

const SOFT = 90;
/** How fast a squashed piece comes back, and how soon it stops shaking. */
const [STIFF, CALM] = [230, 9];
const MOST = 0.2;
/** How fast a piece floats by itself, in its own sizes a second. */
const FLOATS = 0.55;
/** However hard it is thrown, it goes no faster than this. */
const FASTEST = 15;

/** How strongly the first piece wants to be at home. */
const PULL = 2.6;

/** How far the edge is from the middle, in the direction of an angle. */
export function reach({ form: { half, points, out }, size, turn }: Body, angle: number): number {
  const at = angle - turn;
  if (points > 0) {
    return size * (1 + out * Math.cos(points * at));
  }
  const [wide, high] = half;
  return size * (Math.abs(Math.cos(at) / wide) ** 4 + Math.abs(Math.sin(at) / high) ** 4) ** -0.25;
}

/** Pushes on a piece from one side, by a share of its size. */
function press(body: Body, angle: number, share: number, passed: number): void {
  const push = share * STIFF * 1.5 * passed;
  body.back[0] -= Math.cos(2 * angle) * push;
  body.back[1] -= Math.sin(2 * angle) * push;
  body.shake = Math.min(1, body.shake + share * passed * 9);
}

/** Two pieces that touch push each other away, and both give way where they touch. */
function meet(one: Body, two: Body, passed: number): void {
  const angle = Math.atan2(two.y - one.y, two.x - one.x);
  const deep = reach(one, angle) + reach(two, angle + Math.PI) - Math.hypot(two.x - one.x, two.y - one.y);
  if (deep <= 0) {
    return;
  }
  const [heavy, light] = [one.size ** 2, two.size ** 2];
  const force = deep * SOFT * passed;
  const [x, y] = [Math.cos(angle) * force, Math.sin(angle) * force];
  const [mine, yours] = [(2 * light) / (heavy + light), (2 * heavy) / (heavy + light)];
  one.across -= x * mine;
  one.down -= y * mine;
  two.across += x * yours;
  two.down += y * yours;
  const slide = (two.across - one.across) * -Math.sin(angle) + (two.down - one.down) * Math.cos(angle);
  one.spin += (slide / one.size) * passed * mine;
  two.spin += (slide / two.size) * passed * yours;
  press(one, angle, deep / one.size, passed);
  press(two, angle, deep / two.size, passed);
}

/** The edge of the room pushes back softly, too. */
function stay(body: Body, [left, top, right, bottom]: Room, passed: number): void {
  const walls = [
    [Math.PI, left - body.x],
    [0, body.x - right],
    [-Math.PI / 2, top - body.y],
    [Math.PI / 2, body.y - bottom],
  ] as const;
  for (const [angle, beyond] of walls) {
    const deep = beyond + reach(body, angle);
    if (deep > 0) {
      body.across -= Math.cos(angle) * deep * SOFT * passed;
      body.down -= Math.sin(angle) * deep * SOFT * passed;
      press(body, angle, Math.min(0.3, deep / body.size), passed);
    }
  }
}

function float(body: Body, passed: number): void {
  const speed = Math.hypot(body.across, body.down);
  const wanted = body.size * FLOATS;
  // A thrown piece slows down, and one that nearly stands still goes on.
  const next = speed + (wanted - speed) * Math.min(1, passed * 0.9);
  const change = Math.min(next, body.size * FASTEST) / Math.max(speed, 1);
  body.across *= change;
  body.down *= change;
  body.x += body.across * passed;
  body.y += body.down * passed;
  body.spin *= 1 - Math.min(1, passed * 0.5);
  body.turn += body.spin * passed;
}

function recover(body: Body, passed: number): void {
  const spring = (now: number, speed: number): [number, number] => {
    const faster = (speed - now * STIFF * passed) * Math.exp(-CALM * passed);
    return [clamp(now + faster * passed, -MOST, MOST), faster];
  };
  const [first, firstBack] = spring(body.squash[0], body.back[0]);
  const [second, secondBack] = spring(body.squash[1], body.back[1]);
  body.squash = [first, second];
  body.back = [firstBack, secondBack];
  body.shake *= Math.exp(-1.6 * passed);
}

/** Moves every piece on by `passed` seconds. `home` is where the first one likes to be, so that it shows a face. */
export function step(bodies: readonly Body[], room: Room, home: readonly [number, number], passed: number): void {
  for (const [index, body] of bodies.entries()) {
    for (const other of bodies.slice(index + 1)) {
      meet(body, other, passed);
    }
    if (body.isHeld) {
      body.across *= 0.9;
      body.down *= 0.9;
    } else {
      stay(body, room, passed);
      if (index === 0) {
        body.across += (home[0] - body.x) * PULL * passed;
        body.down += (home[1] - body.y) * PULL * passed;
        body.spin -= body.turn * 3 * passed;
      }
      float(body, passed);
    }
    recover(body, passed);
  }
}
