import found from "../data/findings.json";
import { typeset } from "../lib/typeset.ts";

/** Something that the check says about the broken scene. */
export interface Finding {
  readonly rule: string;
  readonly message: string;
  readonly fix: string;
}

/** The rules that `examples/western/ambush-broken.ts` breaks on purpose, in the order of the film. */
const RULES = ["walk-through", "hidden-subject", "crosses-line", "out-of-picture"] as const;

/** What the check says, in that order. */
export const FINDINGS: readonly Finding[] = RULES.map((rule) => {
  const one = found.find((finding) => finding.rule === rule);
  if (one === undefined) {
    throw new Error(`The check no longer finds ${rule} in ambush-broken.ts. Run scripts/studio.sh and look.`);
  }
  return { rule, message: typeset(one.message), fix: typeset(one.fix) };
});
