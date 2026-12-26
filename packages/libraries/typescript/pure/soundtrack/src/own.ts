import type { Second } from "@underpaint/overpaint";

import type { Contact } from "./contact.ts";
import type { SoundtrackPlan, TakeSound } from "./plan.ts";
import { loudnessOf } from "./strike.ts";
import { count, faded, gainOf, part, type Stereo, strength } from "./tone.ts";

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
 * A take that plays has its steps and small hits already, all in one room. The same ones twice are two people in two rooms. A large one is laid under it,
 * because models make those too light.
 */
export const laidContacts = (
  { contacts = [], takes = [] }: SoundtrackPlan,
  lengths: (file: string) => Second | undefined,
): readonly Contact[] =>
  contacts.filter(
    (contact) =>
      isLarge(contact) ||
      !takes.some((take) => contact.at >= take.at && contact.at < endOfTake(take, lengths(take.file))),
  );

/** The part of a take that is heard, as strong as every other one. */
export function ownSound(sound: Stereo, { at, from = 0, until, louder = 0 }: TakeSound): Stereo {
  const last = until === undefined ? sound[0].length : count(from + until - at + OVER);
  const heard = faded(part(sound, count(from), last), OVER, OVER);
  const gain = gainOf(louder) / Math.max(strength(heard), 1e-6);
  return [heard[0].map((value) => value * gain), heard[1].map((value) => value * gain)];
}
