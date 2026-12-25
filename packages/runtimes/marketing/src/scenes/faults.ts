import found from "../data/findings.json";
import { typeset } from "../lib/typeset.ts";

/** Something that the check says about the broken scene. */
export interface Finding {
  readonly rule: string;
  readonly message: string;
  readonly fix: string;
  /** The second of the film whose frame shows it best, as it is in the names of the frames. */
  readonly second: string;
}

/** `scripts/frames.sh` draws a frame of both scenes at each of these seconds. */
const SHOWN: readonly Pick<Finding, "rule" | "second">[] = [
  { rule: "walk-through", second: "3.3" },
  { rule: "camera-blocked", second: "7" },
  { rule: "crosses-line", second: "11" },
  { rule: "time-jump", second: "12.4" },
  { rule: "hidden-subject", second: "13.2" },
];

/** What the check says, in the order of the file. */
export const FINDINGS: readonly Finding[] = SHOWN.map(({ rule, second }) => {
  const one = found.find((finding) => finding.rule === rule);
  if (one === undefined) {
    throw new Error(`The check no longer finds ${rule} in gate-broken.ts. Run scripts/frames.sh and look.`);
  }
  return { rule, second, message: typeset(one.message), fix: typeset(one.fix) };
});
