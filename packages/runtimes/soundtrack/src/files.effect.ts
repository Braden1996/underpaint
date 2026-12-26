import { mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

import { ended } from "@underpaint/film-files";
import {
  type Mixed,
  RATE,
  type SoundtrackPlan,
  type Stereo,
  type TakeSound,
  type Tension,
  TRACKS,
} from "@underpaint/soundtrack";

/** How loud the film is, in LUFS. The web plays up to -14, but there the limiter presses every hit flat. */
const LOUDNESS = -16;
/** How loud no sample may ever be: 1 dB under the most that a file holds. */
const CEILING = 0.89;
const FFMPEG = ["ffmpeg", "-y", "-v", "error", "-nostdin"];

/** A recording as samples for two ears. A file that cannot be read gives nothing. */
export async function samplesOf(file: string): Promise<Stereo | undefined> {
  if (!(await Bun.file(file).exists())) {
    return undefined;
  }
  const child = Bun.spawn([...FFMPEG, "-i", file, "-vn", "-ac", "2", "-ar", String(RATE), "-f", "f32le", "-"], {
    stderr: "ignore",
  });
  const both = new Float32Array(await new Response(child.stdout).arrayBuffer());
  if ((await child.exited) !== 0 || both.length < 2) {
    return undefined;
  }
  const ear = (first: 0 | 1): Float32Array =>
    Float32Array.from({ length: Math.floor(both.length / 2) }, (_, index) => both[index * 2 + first] ?? 0);
  return [ear(0), ear(1)];
}

type Rooted = (path: string) => string;

const takeFrom = (take: TakeSound, whole: Rooted): TakeSound => {
  const file = whole(take.file);
  return take.cries === undefined
    ? { ...take, file }
    : { ...take, file, cries: { ...take.cries, file: whole(take.cries.file) } };
};

const tensionFrom = (tension: Tension, whole: Rooted): Tension => ({
  ...tension,
  drone: tension.drone === undefined ? undefined : whole(tension.drone),
  drum: tension.drum?.map(whole),
  riser: tension.riser === undefined ? undefined : whole(tension.riser),
});

/** The same plan with whole paths, so that it does not matter where the program runs. */
export function rooted(plan: SoundtrackPlan, file: string): SoundtrackPlan {
  const whole = (path: string): string => resolve(dirname(file), path);
  const filed = <One extends { readonly file?: string }>(one: One): One =>
    one.file === undefined ? one : { ...one, file: whole(one.file) };
  return {
    ...plan,
    places: plan.places.map((place) => (place.bed === undefined ? place : { ...place, bed: whole(place.bed) })),
    takes: (plan.takes ?? []).map((take) => takeFrom(take, whole)),
    recordings: (plan.recordings ?? []).map(filed),
    lines: (plan.lines ?? []).map(filed),
    cues: (plan.cues ?? []).map(filed),
    score: plan.score === undefined ? undefined : filed(plan.score),
    tone: plan.tone === undefined ? undefined : whole(plan.tone),
    tension: plan.tension === undefined ? undefined : tensionFrom(plan.tension, whole),
  };
}

/** Every file that a plan names. */
export const filesOf = ({
  places,
  takes,
  recordings,
  lines,
  cues,
  score,
  tension,
  tone,
}: SoundtrackPlan): readonly string[] => [
  ...new Set(
    [
      ...places.map(({ bed }) => bed),
      ...[...(takes ?? []), ...(recordings ?? []), ...(lines ?? []), ...(cues ?? [])].map(({ file }) => file),
      ...(takes ?? []).map(({ cries }) => cries?.file),
      score?.file,
      tone,
      tension?.drone,
      tension?.riser,
      ...(tension?.drum ?? []),
    ].filter((file) => file !== undefined),
  ),
];

/** Hands samples to ffmpeg, and gives what it says. */
async function through([left, right]: Stereo, words: readonly string[]): Promise<string> {
  const both = new Float32Array(left.length * 2);
  for (const [index, value] of left.entries()) {
    both[index * 2] = value;
    both[index * 2 + 1] = right[index] ?? 0;
  }
  const input = ["-f", "f32le", "-ar", String(RATE), "-ac", "2", "-i", "-"];
  const child = Bun.spawn(["ffmpeg", "-y", "-hide_banner", "-nostats", ...input, ...words], {
    stdin: new Blob([both]),
    stderr: "pipe",
  });
  const said = await new Response(child.stderr).text();
  await ended("ffmpeg", child);
  return said;
}

/** How loud a sound is, and how far its quiet and its loud parts are apart. */
export async function measured(sound: Stereo): Promise<{ readonly loudness: number; readonly range: number }> {
  const said = await through(sound, ["-af", "ebur128", "-f", "null", "-"]);
  const summary = said.slice(said.lastIndexOf("Summary:"));
  const value = (name: string): number => Number(new RegExp(`${name}:\\s+(-?[\\d.]+)`, "u").exec(summary)?.[1] ?? 0);
  return { loudness: value("I"), range: value("LRA") };
}

/** Writes the mix, as loud as the web plays films, and each track by itself when somebody wants to mix by hand. */
export async function writeMix(mixed: Mixed, to: string, tracks: string | undefined): Promise<void> {
  const { loudness } = await measured(mixed.all);
  // The meter says -70 for silence.
  const gain = `volume=${(loudness <= -70 ? 0 : LOUDNESS - loudness).toFixed(2)}dB`;
  const level = `${gain},alimiter=limit=${CEILING}:level=false:attack=4:release=90`;
  await through(mixed.all, ["-af", level, "-ar", String(RATE), "-c:a", "pcm_s24le", to]);
  if (tracks !== undefined) {
    await mkdir(tracks, { recursive: true });
    // Floating point keeps what lies above the top, so the tracks add up to the mix before its limiter.
    const words = (track: string): readonly string[] => [
      "-af",
      gain,
      "-c:a",
      "pcm_f32le",
      join(tracks, `${track}.wav`),
    ];
    await Promise.all(
      TRACKS.map(async (track) => {
        await through(mixed[track], words(track));
      }),
    );
  }
}
