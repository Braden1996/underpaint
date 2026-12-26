import type { Second } from "@underpaint/overpaint";

import type { Score } from "./plan.ts";
import { count, eachEar, faded, lay, middle, part, shaped, silence, type Stereo } from "./tone.ts";

/** A piece of the film with the piece of the music that is played over it. */
export interface Laid {
  readonly from: Second;
  readonly until: Second;
  /** The second of the recording at which it begins. */
  readonly music: Second;
  /** How much faster the music plays than it was recorded. */
  readonly speed: number;
}

/** What a whole bar, or a half one, is worth against music that is bent less. */
const BAR = [0, 0.04, 0.02, 0.04] as const;

/** The number of beats between two moments that bends the music least, and that ends a bar if it can. */
function beatsIn(seconds: number, tempo: number): number {
  const near = Math.max(1, Math.round((seconds * tempo) / 60));
  const cost = (beats: number): number => Math.abs((beats * 60) / tempo / seconds - 1) + (BAR[beats % 4] ?? 0);
  return [near - 2, near - 1, near, near + 1, near + 2]
    .filter((beats) => beats > 0)
    .reduce((best, beats) => (cost(beats) < cost(best) ? beats : best), near);
}

/** Lays the beats of a score on the moments of a film. */
export function laid({ tempo, first, lands }: Score, seconds: Second): readonly Laid[] {
  const moments = [...new Set(lands)].filter((at) => at > 0 && at < seconds).toSorted((one, two) => one - two);
  const beat = 60 / tempo;
  const [begin = seconds] = moments;
  // The music begins as many beats before the first moment as the film leaves room for, and always at its first beat or later.
  const ahead = Math.ceil(begin / beat / 4) * 4;
  let music = first + ahead * beat;
  const start: Laid = { from: 0, until: begin, music: Math.max(0, music - begin), speed: 1 };
  const rest = moments.map((from, index): Laid => {
    const until = moments[index + 1] ?? seconds;
    const isLast = moments[index + 1] === undefined;
    const long = isLast ? until - from : beatsIn(until - from, tempo) * beat;
    const one = { from, until, music, speed: long / (until - from) };
    music += long;
    return one;
  });
  return [start, ...rest].filter(({ from, until }) => until > from);
}

/** The window that is copied at once, and how far it may be moved to where the waves fit each other. */
const WINDOW = 0.05;
const REACH = 0.012;

/** Plays a sound faster or slower and keeps its pitch, by laying short windows of it over each other where they fit best. */
export function stretched(sound: Stereo, speed: number): Stereo {
  if (Math.abs(speed - 1) < 0.0005) {
    return sound;
  }
  const [wide, reach] = [count(WINDOW), count(REACH)];
  const step = wide / 2;
  const long = Math.floor(sound[0].length / speed);
  const out = silence(long + wide);
  const one = middle(sound);
  let last = 0;
  for (let index = 0; index * step < long; index += 1) {
    const wanted = Math.round(index * step * speed);
    let best = wanted;
    if (index > 0) {
      let most = Number.NEGATIVE_INFINITY;
      for (let off = -reach; off <= reach; off += 4) {
        let like = 0;
        for (let sample = 0; sample < step; sample += 8) {
          like += (one[last + step + sample] ?? 0) * (one[wanted + off + sample] ?? 0);
        }
        if (like > most) {
          [most, best] = [like, wanted + off];
        }
      }
    }
    best = Math.max(0, best);
    const window = shaped(part(sound, best, best + wide), (sample) =>
      index === 0 && sample < step ? 1 : Math.sin((Math.PI * (sample + 0.5)) / wide) ** 2,
    );
    lay(out, window, index * step);
    last = best;
  }
  return eachEar(out, (ear) => ear.slice(0, long));
}

/** Seconds in which one piece of the music goes over into the next. */
const OVER = 0.04;

/** The whole score over the film, bent to its moments. */
export function played(recorded: Stereo, score: Score, seconds: Second): Stereo {
  const out = silence(count(seconds));
  for (const { from, until, music, speed } of laid(score, seconds)) {
    const long = until - from + OVER;
    const piece = stretched(part(recorded, count(music), count(music + long * speed)), speed);
    lay(out, faded(piece, from === 0 ? 0.001 : OVER, OVER), count(from));
  }
  return out;
}
