import type { Second } from "@underpaint/overpaint";

import type { Contact } from "./contact.ts";
import type { SoundtrackPlan, TakeSound } from "./plan.ts";
import { loudnessOf } from "./strike.ts";
import { count, faded, gainOf, lay, part, shaped, type Stereo, strength } from "./tone.ts";

/** A contact as loud as this is a large one. */
const LARGE = 3;
/** Seconds in which one take flows into the next. */
const OVER = 0.04;

export const isLarge = (contact: Contact): boolean => contact.kind !== "step" && loudnessOf(contact) >= LARGE;

/** Where a take ends, as far as the plan says. */
export const endOfTake = ({ at, from = 0, until }: TakeSound, long: Second | undefined): Second =>
  until ?? (long === undefined ? Number.POSITIVE_INFINITY : at + long - from);

/**
 * The contacts that are made anew.
 *
 * A take that plays has its steps and hits already, all in one room. The same ones twice are two people in two rooms. We once laid only the large ones under
 * it, for weight, and people heard loud noises that did not belong there.
 */
export const laidContacts = (
  { contacts = [], takes = [] }: SoundtrackPlan,
  lengths: (file: string) => Second | undefined,
): readonly Contact[] =>
  contacts.filter(({ at }) => !takes.some((take) => at >= take.at && at < endOfTake(take, lengths(take.file))));

/** The part of a take that is heard, as strong as every other one. Its cries keep the strength that they had beside it. */
export function ownSound(sound: Stereo, take: TakeSound, cries?: Stereo): Stereo {
  const { at, from = 0, until, louder = 0 } = take;
  const last = until === undefined ? sound[0].length : count(from + until - at + OVER);
  const cut = (one: Stereo): Stereo => faded(part(one, count(from), last), OVER, OVER);
  const heard = cut(sound);
  const gain = gainOf(louder) / Math.max(strength(heard), 1e-6);
  if (cries !== undefined) {
    const whole = cut(cries);
    for (const [first, end] of take.cries?.during ?? []) {
      const [starts, ends] = [count(first - at), count(end - at)];
      lay(heard, faded(part(whole, starts, ends), OVER, 2 * OVER), starts);
    }
  }
  return shaped(heard, () => gain);
}
