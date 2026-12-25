import found from "../data/findings.json";

/** A piece of `gate-broken.ts` that is wrong, and what stands in its place in `gate.ts`. */
export interface Swap {
  readonly id: string;
  /** A stretch of the file that is there once and holds `was`. */
  readonly around: string;
  readonly was: string;
  readonly now: string;
}

/** Something that the check says about the broken scene. */
export interface Finding {
  readonly rule: string;
  readonly name: string;
  readonly severity: string;
  readonly message: string;
  readonly fix: string;
  /** Why the repair is not the one that the check proposes. */
  readonly because?: string | undefined;
  /** The swap that repairs it. */
  readonly swap: string;
  /** The second of the film whose frame shows it best, as it is in the names of the frames. */
  readonly second: string;
}

export const SWAPS: readonly Swap[] = [
  { id: "walk", around: ".walk([0, 8.7])", was: "[0, 8.7]", now: "[-1.4, 5], [0, 8.7]" },
  { id: "name", around: 'mara.look("guards")', was: '"guards"', now: "guard" },
  { id: "arrival", around: 'size: "wide", side: "front left"', was: '"front left"', now: '"back right"' },
  { id: "answer", around: 'size: "close", side: "front left"', was: '"front left"', now: '"front right"' },
  { id: "clock", around: "from: 13, ", was: "from: 13, ", now: "" },
  { id: "light", around: '"extreme close", side: "front"', was: '"front"', now: '"front right"' },
];

/** `scripts/frames.sh` draws a frame of both scenes at each of these seconds. */
const SHOWN: readonly Pick<Finding, "because" | "name" | "rule" | "second" | "swap">[] = [
  { rule: "walk-through", name: "Walk through", swap: "walk", second: "3.3" },
  { rule: "unknown-name", name: "Unknown name", swap: "name", second: "8.5" },
  {
    rule: "camera-blocked",
    name: "Camera blocked",
    swap: "arrival",
    second: "7",
    because: "From there the next cut would cross the line, so this repair takes “back right”.",
  },
  { rule: "crosses-line", name: "Crosses the line", swap: "answer", second: "11" },
  { rule: "unmet", name: "Not as expected", swap: "answer", second: "11" },
  { rule: "time-jump", name: "Time jump", swap: "clock", second: "12.4" },
  { rule: "hidden-subject", name: "Hidden subject", swap: "light", second: "13.2" },
];

/** The broken scene with every swap made. It stops the build when that is not the repaired one, because then the page would say what is not so. */
export function repair(broken: string, repaired: string, swaps: readonly Swap[]): string {
  let text = broken;
  for (const { id, around, was, now } of swaps) {
    if (text.split(around).length !== 2) {
      throw new Error(`The scene has to hold ${around} once, for the swap "${id}"`);
    }
    text = text.replace(around, around.replace(was, now));
  }
  if (text !== repaired) {
    throw new Error("examples/gate/gate-broken.ts with every swap made is not examples/gate/gate.ts");
  }
  return text;
}

/** The check writes in lower case with straight quotes, for a terminal. */
export function typeset(text: string): string {
  const quoted = text.replaceAll(/"([^"]*)"/gu, "“$1”").replaceAll("'", "’");
  return quoted.charAt(0).toUpperCase() + quoted.slice(1);
}

/** What the check says, in the order of the file. */
export const FINDINGS: readonly Finding[] = SHOWN.map((shown) => {
  const one = found.find(({ rule }) => rule === shown.rule);
  if (one === undefined) {
    throw new Error(`The check no longer finds ${shown.rule} in gate-broken.ts. Run scripts/frames.sh and look.`);
  }
  const { rule, name, swap, second, because } = shown;
  return {
    rule,
    name,
    swap,
    second,
    because,
    severity: one.severity,
    message: typeset(one.message),
    fix: typeset(one.fix),
  };
});
