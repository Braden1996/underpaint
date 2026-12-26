import { parseArgs } from "node:util";

import { passes, written } from "@underpaint/film-files";
import {
  checkSoundtrack,
  judge,
  type Lengths,
  mix,
  RATE,
  type SoundtrackPlan,
  spokenIn,
  type Stereo,
} from "@underpaint/soundtrack";

import { filesOf, measured, rooted, samplesOf, writeMix } from "./files.effect.ts";

const HELP = `underpaint-soundtrack check <sound.ts> [--json]                    say what is wrong with the sound of a film, before anything is mixed
underpaint-soundtrack render <sound.ts> <out.wav> [--tracks <dir>]  mix it, listen to it as far as numbers can, and write each track too`;

const isPlan = (value: unknown): value is SoundtrackPlan =>
  typeof value === "object" && value !== null && "idea" in value && "places" in value && Array.isArray(value.places);

async function run(): Promise<number> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { json: { type: "boolean", default: false }, tracks: { type: "string" } },
  });
  const [verb, file, to] = positionals;
  if (file === undefined || !(verb === "check" || (verb === "render" && to !== undefined))) {
    console.error(HELP);
    return 2;
  }
  const value = await written(file);
  if (!isPlan(value)) {
    throw new Error(`${file} does not export \`soundtrack({ ... })\` as its default`);
  }
  const plan = rooted(value, file);
  const read = await Promise.all(filesOf(plan).map(async (one) => [one, await samplesOf(one)] as const));
  const sounds = new Map<string, Stereo | undefined>(read);
  const missing = read.flatMap(([one, samples]) => (samples === undefined ? [one] : []));
  const absent = missing.map((who) => ({
    rule: "not-there",
    severity: "error" as const,
    who,
    at: 0,
    message: "it cannot be read",
    fix: "save the recording under this name",
  }));
  const long =
    (of: (samples: Stereo) => number): Lengths =>
    (one) => {
      const samples = sounds.get(one);
      return samples === undefined ? undefined : of(samples);
    };
  const found = checkSoundtrack(
    plan,
    long((samples) => samples[0].length / RATE),
    long(spokenIn),
  );
  const isGood = passes([...absent, ...found], values.json);
  if (to === undefined || !isGood) {
    return isGood ? 0 : 1;
  }
  const mixed = mix(plan, (one) => {
    const samples = sounds.get(one);
    if (samples === undefined) {
      throw new Error(`${one} was not read`);
    }
    return samples;
  });
  passes(judge(plan, mixed, await measured(mixed.all)), values.json);
  await writeMix(mixed, to, values.tracks);
  if (!values.json) {
    console.log(`${to}: ${plan.seconds.toFixed(2)} s. For the cut: sound: "${to}", without \`under\``);
  }
  return 0;
}

try {
  process.exitCode = await run();
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exitCode = 1;
}
