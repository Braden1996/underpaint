import type { Triple } from "./scene.ts";

/** Somebody or something that the viewer should see. */
export interface Point {
  /** Its middle. */
  at: Triple;
  /** From its foot to its top, in metres. */
  tall: number;
  /** 1 for whoever the shot is about, and less for who stands beside them. */
  weight: number;
}

/** What a view of the stage has to show. */
export interface Subject {
  /** The film camera, and the way that it looks. */
  camera: Triple;
  ahead: Triple;
  points: readonly Point[];
  /** Whether something stands between two places. */
  isBlocked: (from: Triple, to: Triple) => boolean;
}

/** The part of the picture that nothing covers: its left, right, low and high edge, from -1 to 1. */
export type Free = readonly [number, number, number, number];

/** The lens of the viewer: half its picture at one metre, across and up. */
export interface Lens {
  across: number;
  up: number;
  free: Free;
}

interface View {
  eye: Triple;
  target: Triple;
}

const plus = (one: Triple, other: Triple, by = 1): Triple => [
  one[0] + other[0] * by,
  one[1] + other[1] * by,
  one[2] + other[2] * by,
];
const dot = (one: Triple, other: Triple): number => one[0] * other[0] + one[1] * other[1] + one[2] * other[2];
const unit = (one: Triple): Triple => {
  const longValue = Math.hypot(...one);
  const long = longValue === 0 ? 1 : longValue;
  return [one[0] / long, one[1] / long, one[2] / long];
};
const RAD = Math.PI / 180;

/** Degrees round the scene from right behind the film camera, and degrees above the ground. */
const ROUND = [-75, -58, -42, -28, 28, 42, 58, 75] as const;
const ABOVE = [12, 22, 34, 48] as const;
/** What suits most scenes: over the shoulder of the camera, and high enough to look over the heads in front. */
const BEST = [38, 24] as const;
/** The share of the picture that stays empty round what it shows. */
const AIR = 0.84;
/** How many views are looked at closely. Whether something is in the way takes the longest to find out. */
const CLOSELY = 14;

interface Basis {
  right: Triple;
  up: Triple;
  way: Triple;
}

const basisOf = (way: Triple): Basis => {
  const right = unit([way[1], -way[0], 0]);
  const up: Triple = [right[1] * way[2] - 0, -right[0] * way[2], right[0] * way[1] - right[1] * way[0]];
  return { right, up, way };
};

/** The place from which all the points are just inside the free part of the picture. */
const fit = ({ right, up, way }: Basis, points: readonly Triple[], lens: Lens): Triple => {
  const { free } = lens;
  const [left, end, low, high] = [free[0] * AIR, free[1] * AIR, free[2] * AIR, free[3] * AIR];
  const along = (axis: Triple, from: number, to: number): { depth: number; at: (depth: number) => number } => {
    const [first, last] = [
      Math.max(...points.map((one) => dot(one, axis) - to * dot(one, way))),
      Math.min(...points.map((one) => dot(one, axis) - from * dot(one, way))),
    ];
    return { depth: (last - first) / (to - from), at: (depth) => (first + to * depth + last + from * depth) / 2 };
  };
  const [x, y] = [along(right, left * lens.across, end * lens.across), along(up, low * lens.up, high * lens.up)];
  const depth = Math.min(x.depth, y.depth, Math.min(...points.map((one) => dot(one, way))) - 0.6);
  return plus(plus(plus([0, 0, 0], right, x.at(depth)), up, y.at(depth)), way, depth);
};

/** Where a place is in the picture, from -1 to 1, and how far away it is. */
const seenAt = (eye: Triple, { right, up, way }: Basis, lens: Lens, place: Triple): Triple => {
  const to = plus(place, eye, -1);
  const depth = dot(to, way);
  return [dot(to, right) / (depth * lens.across), dot(to, up) / (depth * lens.up), depth];
};

const isInside = ([x, y, depth]: Triple, [left, right, low, high]: Free): boolean =>
  depth > 0.1 && x > left && x < right && y > low && y < high;

const headOf = ({ at, tall }: Point): Triple => [at[0], at[1], at[2] + tall * 0.42];

/** What a view shows, without asking what stands in the way. */
const roughly = (eye: Triple, basis: Basis, lens: Lens, { points, camera }: Subject): number => {
  const heads = points.map((point) => ({ point, seen: seenAt(eye, basis, lens, headOf(point)) }));
  const all = points.reduce((sum, { weight }) => sum + weight, 0);
  const inside = heads.filter(({ seen }) => isInside(seen, lens.free));
  const shown = inside.reduce((sum, { point }) => sum + point.weight, 0) / all;
  // A person who fills a third of the height is large enough to read.
  const large =
    heads.reduce(
      (sum, { point, seen }) =>
        sum + (seen[2] > 0.1 ? point.weight * Math.min(1, point.tall / (seen[2] * lens.up * 2) / 0.34) : 0),
      0,
    ) / all;
  const gaps = inside.flatMap(({ seen: [x, y] }, index) =>
    inside.slice(index + 1).map(({ seen }) => Math.hypot(x - seen[0], (y - seen[1]) * 0.6)),
  );
  const apart = Math.min(1, Math.min(...gaps, 1) / 0.16);
  const film = seenAt(eye, basis, lens, camera);
  // The film camera is in the picture, and not in front of somebody.
  const isClear = heads.every(
    ({ seen }) => film[2] > seen[2] || Math.hypot(film[0] - seen[0], film[1] - seen[1]) > 0.22,
  );
  return 2.2 * shown + 1.6 * large + 0.6 * apart + (isInside(film, lens.free) ? 1.4 : 0) + (isClear ? 0.4 : 0);
};

/** The share of the people whose head or chest can be seen from there. */
const clearly = (eye: Triple, { points, isBlocked }: Subject): number => {
  const all = points.reduce((sum, { weight }) => sum + weight, 0);
  const seen = points.map((point) => {
    const open = [headOf(point), point.at].filter((place) => !isBlocked(eye, place)).length;
    return (point.weight * open) / 2;
  });
  return seen.reduce((sum, one) => sum + one, 0) / all;
};

const CLEAR = 3;

/** How well a view shows the subject. Only compare it with the number of another view of the same subject. */
export const worth = ({ eye, target }: View, lens: Lens, subject: Subject): number =>
  roughly(eye, basisOf(unit(plus(target, eye, -1))), lens, subject) + CLEAR * clearly(eye, subject);

/**
 * A view of the whole shot: who is in it and where the film camera stands and looks. Views round and above the camera are
 * tried, each as near as it can be with everything in the picture. The best one has large people, nobody behind
 * anything or anybody, and the film camera in sight.
 */
export const frame = (subject: Subject, lens: Lens): View => {
  const { camera, ahead, points } = subject;
  const bodies = points.flatMap(({ at, tall }): Triple[] => [
    [at[0], at[1], at[2] - tall / 2],
    [at[0], at[1], at[2] + tall * 0.62],
  ]);
  const flat = Math.atan2(ahead[1], ahead[0]);
  const all = ROUND.flatMap((round) =>
    ABOVE.flatMap((above) => {
      const [turn, down] = [flat + round * RAD, -above * RAD];
      const basis = basisOf([Math.cos(turn) * Math.cos(down), Math.sin(turn) * Math.cos(down), Math.sin(down)]);
      const taste = (Math.abs(Math.abs(round) - BEST[0]) / 38) * 0.5 + (Math.abs(above - BEST[1]) / 24) * 0.45;
      return [[...bodies, camera], bodies].map((shown) => {
        const eye = fit(basis, shown, lens);
        const low = eye[2] < 0.25 ? 2 : 0;
        return { eye, basis, rough: roughly(eye, basis, lens, subject) - taste - low };
      });
    }),
  );
  const near = all.toSorted((one, other) => other.rough - one.rough).slice(0, CLOSELY);
  const best = near
    .map(({ eye, basis, rough }) => ({ eye, basis, sum: rough + CLEAR * clearly(eye, subject) }))
    .toSorted((one, other) => other.sum - one.sum)
    .at(0);
  const [eye, way]: [Triple, Triple] = best ? [best.eye, best.basis.way] : [plus(camera, ahead, -3), ahead];
  // The view turns round the middle of the people.
  const weight = points.reduce((sum, one) => sum + one.weight, 0);
  const depth =
    points.reduce((sum, one) => sum + one.weight * dot(plus(one.at, eye, -1), way), 0) / (weight === 0 ? 1 : weight);
  return { eye, target: plus(eye, way, Math.max(0.5, depth)) };
};
