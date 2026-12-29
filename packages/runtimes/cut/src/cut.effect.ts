import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

import {
  checkCut,
  type Cut,
  type CutFinding,
  cutsOf,
  type Graph,
  ownSounds,
  picturesOf,
  placed,
  type Placed,
  type Seen,
  soundOf,
} from "@underpaint/cut";

import { COLOUR, ended, MARKS } from "@underpaint/film-files";

/** The pictures that the check compares. They are so small that faces and grain do not count, and light and places do. */
const SMALL: readonly [number, number] = [48, 27];
/** The loudness of films on the web, in LUFS. */
const LOUDNESS = -14;
/** How loud no sound may ever be: 1 dB under the most that a file holds. */
const CEILING = 0.89;
const FFMPEG = ["ffmpeg", "-y", "-v", "error", "-nostdin"];

/** Everything about a film that was measured. */
export interface Measured {
  readonly found: readonly CutFinding[];
  readonly film: readonly Placed[];
  readonly seconds: number;
  readonly cuts: readonly number[];
}

/** Runs a program, and gives what it writes. */
async function output(command: readonly string[], errors: "ignore" | "inherit" = "inherit"): Promise<Uint8Array> {
  const child = Bun.spawn([...command], { stderr: errors });
  const bytes = new Uint8Array(await new Response(child.stdout).arrayBuffer());
  await ended(command[0] ?? "", child);
  return bytes;
}

const textOf = async (command: readonly string[]): Promise<string> => new TextDecoder().decode(await output(command));

/** The numbers of the meter for one key, ten in a second. */
async function meter(input: readonly string[], key: "I" | "M"): Promise<readonly number[]> {
  const said = await textOf([
    ...FFMPEG,
    ...input,
    "-vn",
    "-af",
    `ebur128=metadata=1,ametadata=mode=print:key=lavfi.r128.${key}:file=-`,
    "-f",
    "null",
    "-",
  ]);
  return [...said.matchAll(/=(-?[\d.]+|-?inf|nan)$/gmu)].map(([, value]) => {
    const loud = Number(value);
    return Number.isFinite(loud) ? loud : Number.NEGATIVE_INFINITY;
  });
}

/** Measures the pictures and the sound of a file. A file that is not a film gives nothing. */
async function measure(file: string, rate: number): Promise<Seen | undefined> {
  if (!(await Bun.file(file).exists())) {
    return undefined;
  }
  const probe = ["ffprobe", "-v", "error", "-show_entries", "stream=codec_type,width,height", "-of", "csv=p=0", file];
  const streams = (await textOf(probe)).split("\n").map((line) => line.split(","));
  const video = streams.find(([kind]) => kind === "video");
  if (video === undefined) {
    return undefined;
  }
  const [, width = "1", height = "1"] = video;
  const [across, down] = SMALL;
  const small = `fps=${rate},scale=${across}:${down}:flags=area`;
  const [pixels, loud] = await Promise.all([
    output([...FFMPEG, "-i", file, "-an", "-vf", small, "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]),
    streams.some(([kind]) => kind === "audio") ? meter(["-i", file], "M") : [],
  ]);
  const size = across * down * 3;
  const pictures = Array.from({ length: Math.floor(pixels.length / size) }, (_, index) =>
    pixels.subarray(index * size, (index + 1) * size),
  );
  return { size: [Number(width), Number(height)], pictures, loud };
}

/** The same film with whole paths, so that it does not matter where the program runs. */
export function rooted({ plan, clips }: Cut, file: string): Cut {
  const whole = (path: string): string => resolve(dirname(file), path);
  const { sound, look } = plan;
  return {
    plan: {
      ...plan,
      sound: sound === undefined ? undefined : whole(sound),
      look: { ...look, table: look?.table === undefined ? undefined : whole(look.table) },
    },
    clips: clips.map((clip) =>
      Object.assign({}, clip, {
        file: whole(clip.file),
        mends: clip.mends.map((mend) => Object.assign({}, mend, { file: whole(mend.file) })),
      }),
    ),
  };
}

/** Watches every take, and says what is wrong with the film that they make. */
export async function watch(cut: Cut): Promise<Measured> {
  const { rate, sound } = cut.plan;
  const files = [...new Set(cut.clips.flatMap(({ file, mends }) => [file, ...mends.map((mend) => mend.file)]))];
  const seen = new Map(await Promise.all(files.map(async (file) => [file, await measure(file, rate)] as const)));
  const look = (file: string): Seen | undefined => seen.get(file);
  const found = [...ownSounds(cut, look), ...checkCut(cut, look)];
  if (sound !== undefined && !(await Bun.file(sound).exists())) {
    const fix = "save the recording under this name";
    found.unshift({ rule: "not-there", severity: "error", who: sound, at: 0, message: "it cannot be read", fix });
  }
  const film = placed(cut, (file) => seen.get(file)?.pictures.length ?? 0);
  const seconds = film.reduce((sum, { count }) => sum + count, 0) / rate;
  return { found, film, seconds, cuts: cutsOf(film, rate) };
}

const inputsOf = ({ inputs }: Graph): readonly string[] => inputs.flatMap((file) => ["-i", file]);

/** Writes the sound of the film into a file, as loud as it should be. */
async function writeSound({ plan }: Cut, graph: Graph, to: string): Promise<void> {
  const raw = `${to}.raw.wav`;
  await output([
    ...FFMPEG,
    ...inputsOf(graph),
    "-filter_complex",
    graph.filter,
    "-map",
    "[a]",
    "-c:a",
    "pcm_f32le",
    raw,
  ]);
  const now = (await meter(["-i", raw], "I")).at(-1) ?? Number.NEGATIVE_INFINITY;
  // The meter says -70 for silence, and nothing makes a film of silence.
  const gain = now <= -70 ? 0 : (plan.loudness ?? LOUDNESS) - now;
  const level = `volume=${gain.toFixed(2)}dB,alimiter=limit=${CEILING}:level=false`;
  await output([...FFMPEG, "-i", raw, "-af", level, "-c:a", "pcm_s24le", to]);
}

/** Makes one film of the takes: joined, mended, in one light and one look, with one sound. */
export async function writeCut(cut: Cut, film: readonly Placed[], to: string): Promise<void> {
  const folder = await mkdtemp(join(tmpdir(), "underpaint-cut-"));
  try {
    const sound = join(folder, "sound.wav");
    const heard = new Map(await Promise.all(cut.clips.map(async ({ file }) => [file, await soundIn(file)] as const)));
    await writeSound(
      cut,
      soundOf(cut, film, (file) => heard.get(file) === true),
      sound,
    );
    const graph = picturesOf(cut, film);
    const { length } = graph.inputs;
    await output([
      ...FFMPEG,
      ...inputsOf(graph),
      "-i",
      sound,
      "-filter_complex",
      `${graph.filter};[v]${COLOUR}[out]`,
      "-map",
      "[out]",
      "-map",
      `${length}:a`,
      "-r",
      String(cut.plan.rate),
      ...MARKS,
      "-c:v",
      "libx264",
      "-crf",
      "14",
      "-preset",
      "slow",
      "-c:a",
      "aac",
      "-b:a",
      "256k",
      "-movflags",
      "+faststart",
      to,
    ]);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

const soundIn = async (file: string): Promise<boolean> =>
  (
    await textOf([
      "ffprobe",
      "-v",
      "error",
      "-select_streams",
      "a",
      "-show_entries",
      "stream=index",
      "-of",
      "csv=p=0",
      file,
    ])
  ).trim() !== "";

/** Draws the two last pictures before every join and the two first after it, one row for each join. */
export async function writeJoins(cut: Cut, film: readonly Placed[], to: string): Promise<number> {
  const joins = film.slice(1).map(({ start }) => start);
  const wanted = joins.flatMap((start) => [start - 2, start - 1, start, start + 1]);
  if (wanted.length === 0) {
    return 0;
  }
  const graph = picturesOf(cut, film);
  const picked = `select='${wanted.map((picture) => `eq(n,${picture})`).join("+")}',scale=480:-2,tile=4x${joins.length}:padding=6`;
  const filter = `${graph.filter};[v]${picked}[out]`;
  await output([
    ...FFMPEG,
    ...inputsOf(graph),
    "-filter_complex",
    filter,
    "-map",
    "[out]",
    "-frames:v",
    "1",
    "-update",
    "1",
    to,
  ]);
  return joins.length;
}
