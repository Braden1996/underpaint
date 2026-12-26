import type { SoundtrackFinding } from "./check.ts";
import type { Mixed } from "./mix.ts";
import type { SoundtrackPlan } from "./plan.ts";
import { count, decibelsOf, high, lay, low, part, silence, strength } from "./tone.ts";

/** Loudness units between the quiet and the loud parts of a film. The takes as they came had 3, the mix that its owner liked best had 5.5, and one with 7.8
 * was turned down: more is not better. */
const RANGE = 4;
/** Decibels by which a voice stands over everything else, where words are understood. */
const CLEAR = 4;

/** A phone and a laptop play little below this. */
const SMALL = 300;
/** Decibels that music may lose there. The score of a film that sounded cheap lost 28, and was not heard at all. */
const DEEP = 15;
/** Decibels that everything but the voices may lose there. In that same film it was 12, and 6 in the sound that people liked better. */
const THIN = 9;

/** What was measured of a finished mix. */
export interface Heard {
  /** How far its loud parts are from its quiet ones, in LU, by EBU R 128. */
  readonly range: number;
}

/** Only what words are made of. */
const words = (sound: Mixed["all"]): Mixed["all"] => low(high(sound, 300), 6000);

/** Decibels that a sound loses on small speakers. Silence loses nothing. */
const lostOn = (sound: Mixed["all"]): number => {
  const whole = strength(sound);
  return whole === 0 ? 0 : decibelsOf(whole) - decibelsOf(strength(high(high(sound, SMALL), SMALL)));
};

/** Whether small speakers play the music, and whether they leave anything under the voices. */
function smallSpeakers(plan: SoundtrackPlan, score: Mixed["score"], rest: Mixed["all"]): readonly SoundtrackFinding[] {
  const [music, all] = [lostOn(score), lostOn(rest)];
  if (plan.score !== undefined && music > DEEP) {
    return [
      {
        rule: "deep-music",
        severity: "warning",
        who: plan.score.file,
        at: 0,
        message: `a phone plays it ${music.toFixed(0)} dB softer, because nearly all of it is below ${SMALL} Hz`,
        fix: "take a piece with strings, brass or drums in the middle, or shorten its `muffled` stretches",
      },
    ];
  }
  if (all <= THIN) {
    return [];
  }
  return [
    {
      rule: "thin",
      severity: "warning",
      who: "the mix",
      at: 0,
      message: `a phone plays everything but the voices ${all.toFixed(0)} dB softer, and only the voices are left`,
      fix: "lay the takes' own steps and hits under it with `takes`, or use recordings that are not only deep",
    },
  ];
}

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
  for (const track of ["takes", "steps", "hits", "places", "score", "tension"] as const) {
    lay(rest, mixed[track], 0);
  }
  found.push(...smallSpeakers(plan, mixed.score, rest));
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
