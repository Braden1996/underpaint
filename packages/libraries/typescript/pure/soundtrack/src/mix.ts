import type { Second } from "@underpaint/overpaint";

import { chooser } from "./choose.ts";
import { bent, towards } from "./bend.ts";
import { echoOf } from "./echo.ts";
import { isLarge, laidContacts, ownSound } from "./own.ts";
import { type Place, placeAt, type Recording, type SoundtrackPlan, type Spot, type Stretch } from "./plan.ts";
import { played } from "./score.ts";
import { going, loudnessOf, pieces, struck } from "./strike.ts";
import { tensed } from "./tension.ts";
import {
  along,
  lead,
  chance,
  clamp,
  count,
  faded,
  gainOf,
  high,
  lay,
  loudest,
  low,
  middle,
  type Mono,
  part,
  RATE,
  shaped,
  silence,
  type Stereo,
  strength,
} from "./tone.ts";
import { inRoom } from "./waves.ts";

export const TRACKS = ["voices", "takes", "steps", "hits", "places", "score", "tension"] as const;

export type Track = (typeof TRACKS)[number];

/** Every track by itself, as it sits in the mix, and all of them together. */
export type Mixed = Readonly<Record<Track | "all", Stereo>>;

/** A sound by the name of its file. */
export type Sounds = (file: string) => Stereo;

/** Decibels of each track against the voices, before its sounds move about. */
const LEVELS: Readonly<Record<Track, number>> = {
  voices: -17,
  takes: -24,
  steps: -2,
  hits: -8,
  places: -39,
  score: -29,
  tension: -22.5,
};
/** What steps back while somebody speaks, and while something large happens: the share that goes. */
const UNDER_VOICE: Readonly<Record<Track, number>> = {
  voices: 0,
  takes: 0.35,
  steps: 0.3,
  hits: 0.38,
  places: 0.35,
  score: 0.55,
  tension: 0.5,
};
const UNDER_BLOW: Readonly<Record<Track, number>> = {
  voices: 0,
  takes: 0,
  steps: 0.35,
  hits: 0,
  places: 0.4,
  score: 0.55,
  tension: 0.5,
};
/** Decibels that are left of steps and hits in a silence. Voices stay, and places and music stop. */
const HUSH = -14;

/** The tracks while they are filled: the sounds themselves, and what of them goes into each room. */
interface Desk {
  readonly long: number;
  readonly dry: Readonly<Record<Track, Stereo>>;
  readonly rooms: ReadonlyMap<Place, Readonly<Record<Track, Stereo>>>;
}

const empty = (long: number): Record<Track, Stereo> => ({
  voices: silence(long),
  takes: silence(long),
  steps: silence(long),
  hits: silence(long),
  places: silence(long),
  score: silence(long),
  tension: silence(long),
});

/** Puts a sound where the camera sees it: to its side, and softer, duller and with more of the room from far away. */
function put(
  desk: Desk,
  plan: SoundtrackPlan,
  track: Track,
  sound: Stereo,
  at: number,
  spot: Spot,
  decibels: number,
): void {
  const far = clamp(spot.far ?? 3, 0.5, 60);
  const wide = track === "voices" ? 0.35 : 0.75;
  const angle = ((clamp(spot.side ?? 0, -1, 1) * wide + 1) * Math.PI) / 4;
  const heard = far > 4 ? low(sound, clamp(18_000 - 450 * far, 3500, 18_000)) : sound;
  const one = middle(heard);
  const half = heard[0].map((value, index) => (value - (heard[1][index] ?? 0)) / 2);
  const side = (gain: number, sign: 1 | -1): Mono =>
    one.map((value, index) => value * gain * Math.SQRT2 + sign * 0.4 * (half[index] ?? 0));
  const placed: Stereo = [side(Math.cos(angle), 1), side(Math.sin(angle), -1)];
  const gain = gainOf(decibels + LEVELS[track] - 12 * Math.log10(Math.max(far, 2) / 2));
  lay(desk.dry[track], placed, at, gain);
  const place = placeAt(plan.places, at / RATE);
  const room = place === undefined ? undefined : desk.rooms.get(place);
  if (room !== undefined) {
    // More echo than this turns steps into knocks on a door.
    const wet = (track === "steps" ? 0.1 : 0.16) + 0.3 * Math.min(1, far / 20);
    lay(room[track], placed, at, gain * wet);
  }
}

/** Every contact of the film becomes a sound. */
function contacts(desk: Desk, plan: SoundtrackPlan, sounds: Sounds): void {
  const random = chance(plan.idea.length * 7919 + desk.long);
  const recordings = plan.recordings ?? [];
  const choose = chooser(recordings, random);
  const debris = chooser(
    recordings.flatMap((one): readonly Recording[] => (one.kind === "debris" ? [{ ...one, kind: "break" }] : [])),
    random,
  );
  for (const contact of laidContacts(plan, (file) => sounds(file)[0].length / RATE)) {
    const take = choose(contact);
    if (take === undefined) {
      continue;
    }
    const recorded = sounds(take.recording.file);
    const track = contact.kind === "step" ? "steps" : "hits";
    const loud = loudnessOf(contact);
    if (contact.kind === "slide" || contact.kind === "roll") {
      const seconds = Math.max(0.1, (contact.until ?? contact.at + 0.6) - contact.at);
      const from = take.recording.hits?.[take.hit] ?? 0;
      const one = going(recorded, seconds, from);
      const top = loudest(one);
      put(
        desk,
        plan,
        track,
        faded(one, 0.03, 0.08),
        count(contact.at),
        contact,
        loud - 6 - 20 * Math.log10(Math.max(top, 1e-6)),
      );
      continue;
    }
    const start = count(contact.at) - count(0.008);
    put(desk, plan, track, struck(recorded, take, contact, random()), start, contact, loud);
    const broken = contact.kind === "break" ? debris(contact) : undefined;
    if (broken !== undefined) {
      put(desk, plan, track, pieces(sounds(broken.recording.file), broken, contact, random), start, contact, loud - 5);
    }
  }
}

/** Brings the part of a sound that is heard to one strength. */
function even(sound: Stereo): Stereo {
  const top = loudest(sound);
  const heard = middle(sound).filter((value) => Math.abs(value) > top * 0.1);
  const power = strength([heard, heard]);
  return shaped(sound, () => 0.32 / Math.max(power, 1e-6));
}

/** Seconds of a recording of a line from its first sound on, which is what is laid on `at`. */
export const spokenIn = (sound: Stereo): number => sound[0].length / RATE - lead(sound);

function voicesAndCues(desk: Desk, plan: SoundtrackPlan, sounds: Sounds): Mono {
  const talk = new Float32Array(desk.long);
  for (const line of plan.lines ?? []) {
    if (line.file === undefined) {
      continue;
    }
    const recorded = sounds(line.file);
    const [skip, one] = [count(lead(recorded)), even(high(recorded, 90))];
    const start = count(line.at) - skip;
    put(desk, plan, "voices", one, start, line, 6);
    talk.fill(1, clamp(start + skip, 0, desk.long), clamp(start + one[0].length, 0, desk.long));
  }
  for (const cue of plan.cues ?? []) {
    const recorded = sounds(cue.file);
    const from = cue.from ?? 0;
    const one =
      cue.until === undefined
        ? faded(part(recorded, count(from), recorded[0].length), 0.003, 0.05)
        : faded(going(recorded, cue.until - cue.at, from), 0.08, 0.15);
    put(desk, plan, "hits", even(one), count(cue.at), cue, (cue.louder ?? 0) - 8);
  }
  return talk;
}

/** Each place goes on under its own part of the film, and flows into the next. */
function beds(desk: Desk, { places, seconds }: SoundtrackPlan, sounds: Sounds): void {
  const over = 0.15;
  for (const [index, { bed, from }] of places.entries()) {
    const until = places[index + 1]?.from ?? seconds;
    if (bed !== undefined) {
      const one = going(sounds(bed), until - from + 2 * over);
      const power = Math.max(strength(one), 1e-6);
      lay(desk.dry.places, faded(one, over, over), count(from) - count(over), gainOf(LEVELS.places) / power);
    }
  }
}

/** Music behind a wall: only its lowest part, and more of it the nearer the wall is to falling. */
function held(music: Stereo, muffled: readonly Stretch[]): Stereo {
  let out = music;
  for (const [from, until] of muffled) {
    const [first, last] = [count(from), count(until)];
    const [deep, nearer] = [low(low(music, 240), 240), low(music, 900)];
    const inside = (sample: number): boolean => sample >= first && sample < last;
    const come = (sample: number): number => ((sample - first) / Math.max(1, last - first)) ** 1.5;
    const kept = shaped(out, (sample) => (inside(sample) ? 0 : 1));
    lay(
      kept,
      shaped(deep, (sample) => (inside(sample) ? 1 - come(sample) : 0)),
      0,
      0.8,
    );
    lay(
      kept,
      shaped(nearer, (sample) => (inside(sample) ? come(sample) : 0)),
      0,
      0.8,
    );
    out = kept;
  }
  return out;
}

/** Follows a value at once when it grows, and lets go of it slowly. */
function followed(value: Mono, seconds: number): Mono {
  const [grows, falls] = [1 / count(0.03), 1 / count(seconds)];
  let now = 0;
  return value.map((goal) => {
    now += clamp(goal - now, -falls, grows);
    return now;
  });
}

/** How far each large blow pushes the rest down. */
function blows({ contacts: all = [] }: SoundtrackPlan, long: number): Mono {
  const out = new Float32Array(long);
  for (const contact of all) {
    if (isLarge(contact)) {
      out.fill(1, count(contact.at), Math.min(long, count(contact.at) + count(0.12)));
    }
  }
  return followed(out, 0.7);
}

/** The first and the last sample in which anything is heard. */
function stretchOf([left, right]: Stereo): readonly [first: number, last: number] {
  const isHeard = (value: number, index: number): boolean => value !== 0 || right[index] !== 0;
  return [Math.max(0, left.findIndex(isHeard)), left.findLastIndex(isHeard) + 1];
}

const inside = (stretches: readonly Stretch[], at: Second): boolean =>
  stretches.some(([from, until]) => at >= from && at < until);

function together(tracks: Readonly<Record<Track, Stereo>>, names: readonly Track[]): Stereo {
  const all = silence(tracks.voices[0].length);
  for (const track of names) {
    lay(all, tracks[track], 0);
  }
  return all;
}

/** Bends some tracks together, so that they have the deep and the bright of another sound. */
function bend(tracks: Record<Track, Stereo>, names: readonly Track[], like: Stereo, most: number): void {
  const all = together(tracks, names);
  if (loudest(all) === 0) {
    return;
  }
  const way = towards(all, like, most);
  for (const track of names) {
    tracks[track] = loudest(tracks[track]) === 0 ? tracks[track] : bent(tracks[track], way);
  }
}

/** Makes the sound of a film from its plan. The same plan with the same recordings gives the same samples. */
export function mix(plan: SoundtrackPlan, sounds: Sounds): Mixed {
  const long = count(plan.seconds);
  const desk: Desk = { long, dry: empty(long), rooms: new Map(plan.places.map((place) => [place, empty(long)])) };
  contacts(desk, plan, sounds);
  const talk = followed(voicesAndCues(desk, plan, sounds), 0.25);
  beds(desk, plan, sounds);
  for (const take of plan.takes ?? []) {
    const cries = take.cries === undefined ? undefined : sounds(take.cries.file);
    lay(desk.dry.takes, ownSound(sounds(take.file), take, cries), count(take.at), gainOf(LEVELS.takes));
  }
  lay(desk.dry.tension, tensed(plan, sounds), 0, gainOf(LEVELS.tension));
  if (plan.score !== undefined) {
    const music = held(played(sounds(plan.score.file), plan.score, plan.seconds), plan.score.muffled ?? []);
    lay(desk.dry.score, music, 0, gainOf(LEVELS.score) / Math.max(strength(music), 1e-6));
  }
  for (const [place, sent] of desk.rooms) {
    const echo = echoOf(place);
    for (const track of ["voices", "steps", "hits"] as const) {
      if (loudest(sent[track]) > 0) {
        // Only the part of the film that is in this place.
        const [first, last] = stretchOf(sent[track]);
        const here = part(sent[track], first, last);
        lay(desk.dry[track], [inRoom(here[0], echo[0]), inRoom(here[1], echo[1])], first, 0.9);
      }
    }
  }
  const blow = blows(plan, long);
  const hush = followed(
    new Float32Array(long).map((_, sample) => (inside(plan.silences ?? [], sample / RATE) ? 1 : 0)),
    0.02,
  );
  const course = plan.course ?? [];
  const finished = (track: Track): Stereo =>
    shaped(desk.dry[track], (sample) => {
      const level = course.length === 0 ? 0 : along(course, sample / RATE);
      const quiet = track === "voices" ? 0 : (hush[sample] ?? 0);
      const least = track === "places" || track === "score" || track === "tension" ? 0 : gainOf(HUSH);
      return (
        gainOf(track === "voices" ? level * 0.35 : level) *
        (1 - UNDER_VOICE[track] * (talk[sample] ?? 0)) *
        (1 - UNDER_BLOW[track] * (blow[sample] ?? 0)) *
        (1 - quiet * (1 - least))
      );
    });
  const tracks: Record<Track, Stereo> = {
    voices: finished("voices"),
    takes: finished("takes"),
    steps: finished("steps"),
    hits: finished("hits"),
    places: finished("places"),
    score: finished("score"),
    tension: finished("tension"),
  };
  const like = plan.tone === undefined ? undefined : sounds(plan.tone);
  if (like !== undefined) {
    // First what the separator took from the takes, and then what the rest has added.
    bend(tracks, ["takes"], like, 5);
    bend(tracks, ["takes", "steps", "hits", "places", "score", "tension"], like, 3);
  }
  return { ...tracks, all: together(tracks, TRACKS) };
}
