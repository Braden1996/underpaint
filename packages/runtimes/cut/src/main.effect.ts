import { parseArgs } from "node:util";

import type { Cut } from "@underpaint/cut";
import { passes, written } from "@underpaint/film-files";

import { rooted, watch, writeCut, writeJoins } from "./cut.effect.ts";

const HELP = `underpaint-cut check <cut.ts> [--json]      watch the takes, and say what does not fit and how to mend it
underpaint-cut joins <cut.ts> <out.png>    look at the pictures beside every join
underpaint-cut render <cut.ts> <out.mp4>   make one film of the takes, in one light and with one sound`;

const isCut = (value: unknown): value is Cut =>
  typeof value === "object" && value !== null && "plan" in value && "clips" in value && Array.isArray(value.clips);

async function run(): Promise<number> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { json: { type: "boolean", default: false } },
  });
  const [verb, file, to] = positionals;
  const isKnown = verb === "check" || ((verb === "joins" || verb === "render") && to !== undefined);
  if (!isKnown || file === undefined) {
    console.error(HELP);
    return 2;
  }
  const value = await written(file);
  if (!isCut(value)) {
    throw new Error(`${file} does not export \`cut(plan, ...clips)\` as its default`);
  }
  const cut = rooted(value, file);
  const { found, film, seconds, cuts } = await watch(cut);
  if (to === undefined || verb === "check") {
    const isGood = passes(found, values.json);
    if (!values.json) {
      console.log(`${seconds.toFixed(2)} s. For the film of an overlay: cuts: [${cuts.join(", ")}]`);
    }
    return isGood ? 0 : 1;
  }
  const isBroken = found.some(({ severity }) => severity === "error");
  if (isBroken || verb === "render") {
    passes(found, false);
  }
  if (isBroken) {
    return 1;
  }
  if (verb === "joins") {
    const count = await writeJoins(cut, film, to);
    console.log(
      count === 0 ? "one clip has no joins" : `${to}: ${count} joins, two pictures before and two after each`,
    );
    return 0;
  }
  await writeCut(cut, film, to);
  console.log(`${to}: ${seconds.toFixed(2)} s, ${film.length} clips`);
  return 0;
}

try {
  process.exitCode = await run();
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exitCode = 1;
}
