import type { SoundtrackFinding } from "./check.ts";
import type { Mixed } from "./mix.ts";
import type { SoundtrackPlan } from "./plan.ts";
import { count, decibelsOf, high, lay, low, part, silence, strength } from "./tone.ts";

/** Loudness units between the quiet and the loud parts of a film. Below this an action film feels like one long noise. */
const RANGE = 6;
/** Decibels by which a voice stands over everything else, where words are understood. */
const CLEAR = 4;

/** What was measured of a finished mix. */
export interface Heard {
  /** How far its loud parts are from its quiet ones, in LU, by EBU R 128. */
  readonly range: number;
}

/** Only what words are made of. */
const words = (sound: Mixed["all"]): Mixed["all"] => low(high(sound, 300), 6000);

/** Listens to a finished mix, as far as numbers can. Whether it is good, only a person hears. */
export function judge(plan: SoundtrackPlan, mixed: Mixed, { range }: Heard): readonly SoundtrackFinding[] {
  const found: SoundtrackFinding[] = [];
  if (range < RANGE && plan.seconds >= 10) {
    found.push({
      rule: "flat",
      severity: "warning",
      who: "the mix",
      at: 0,
      message: `its loudness moves by ${range.toFixed(1)} LU, and a film that has quiet and loud parts by ${RANGE} or more`,
      fix: "lower the quiet parts in `course`, or add a silence before the largest moment",
    });
  }
  const rest = silence(count(plan.seconds));
  for (const track of ["steps", "hits", "places", "score"] as const) {
    lay(rest, mixed[track], 0);
  }
  const [voices, others] = [words(mixed.voices), words(rest)];
  for (const { who, words: said, at } of plan.lines ?? []) {
    const [from, until] = [count(at), count(at + Math.max(0.5, said.length / 15))];
    const over = decibelsOf(strength(part(voices, from, until))) - decibelsOf(strength(part(others, from, until)));
    if (over < CLEAR) {
      found.push({
        rule: "hidden-voice",
        severity: "warning",
        who,
        at,
        message: `"${said}" is ${over.toFixed(0)} dB over the rest, and words need ${CLEAR}`,
        fix: "move the line to a quieter second, or lower the `course` there",
      });
    }
  }
  return found;
}
