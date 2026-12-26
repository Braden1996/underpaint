import { type Contact, type Material, natureOf } from "./contact.ts";
import type { Recording } from "./plan.ts";

/** One hit of one recording. */
export interface Take {
  readonly recording: Recording;
  /** The number of the hit in the recording. */
  readonly hit: number;
}

/** What people and things weigh, and how fast they come, when nobody has said it. */
const USUAL = {
  hit: { mass: 4, speed: 3 },
  break: { mass: 4, speed: 4 },
  debris: { mass: 1, speed: 3 },
  slide: { mass: 20, speed: 1 },
  roll: { mass: 5, speed: 1.5 },
  step: { mass: 70, speed: 1.5 },
} as const satisfies Readonly<Record<Recording["kind"], { mass: number; speed: number }>>;

/** The mass and the speed of a contact or a recording. */
export const forceOf = ({
  kind,
  mass,
  speed,
}: Pick<Recording, "kind" | "mass" | "speed">): { readonly mass: number; readonly speed: number } => ({
  mass: Math.max(0.001, mass ?? USUAL[kind].mass),
  speed: Math.max(0.05, speed ?? USUAL[kind].speed),
});

/** How far one material is from another: the same one, one of its family, or a stranger. */
const between = (one: Material, two: Material): number =>
  one === two ? 0 : natureOf(one).family === natureOf(two).family ? 1 : 4;

/** From here on a recording has the wrong material, and people hear another thing. */
export const STRANGE = 4;

/** How badly the materials of a recording fit a contact. */
export function strangeness({ of: [thing, ground] }: Contact, { of }: Recording): number {
  const nearest = (material: Material): number => Math.min(...of.map((one) => between(material, one)));
  // For most sounds one of the two materials rings, and the other one only strikes it.
  return of.length === 1 ? Math.min(nearest(thing), nearest(ground)) + 0.5 : nearest(thing) + nearest(ground);
}

const mayBe = (contact: Contact, { kind }: Recording): boolean =>
  kind === contact.kind || (contact.kind === "break" && kind === "hit");

/** Every hit of every recording that could stand for a contact, with how badly it fits. */
export function fitting(
  contact: Contact,
  recordings: readonly Recording[],
): readonly (Take & { readonly off: number })[] {
  const wanted = forceOf(contact);
  return recordings
    .filter((recording) => mayBe(contact, recording))
    .flatMap((recording) => {
      const has = forceOf(recording);
      const force = Math.abs(Math.log2(wanted.mass / has.mass)) / 4 + Math.abs(Math.log2(wanted.speed / has.speed)) / 4;
      const off = strangeness(contact, recording) + force + (recording.kind === contact.kind ? 0 : 1);
      return (recording.hits ?? [0]).map((_, hit) => ({ recording, hit, off }));
    })
    .toSorted((one, two) => one.off - two.off);
}

const nameOf = ({ recording, hit }: Take): string => `${recording.file}#${hit}`;

/** Chooses a take for every contact. The same one never comes twice in a row while another one fits as well. */
export function chooser(
  recordings: readonly Recording[],
  random: () => number,
): (contact: Contact) => Take | undefined {
  const heard = new Map<string, readonly string[]>();
  return (contact) => {
    const all = fitting(contact, recordings);
    const good = all.filter(({ off }) => off <= (all[0]?.off ?? 0) + 0.75);
    const who = `${contact.kind} ${contact.of.join(" ")}`;
    const before = heard.get(who) ?? [];
    const fresh = good.filter((take) => !before.includes(nameOf(take)));
    const from = fresh.length > 0 ? fresh : good;
    const take = from[Math.floor(random() * from.length)];
    if (take === undefined) {
      return undefined;
    }
    heard.set(who, [...before, nameOf(take)].slice(-Math.min(6, Math.max(1, good.length - 1))));
    return take;
  };
}
