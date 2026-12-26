import type { Finding, Second } from "@underpaint/overpaint";

import { fitting, STRANGE, strangeness } from "./choose.ts";
import type { Contact } from "./contact.ts";
import { endOfTake, laidContacts } from "./own.ts";
import type { Line, SoundtrackPlan } from "./plan.ts";
import { laid } from "./score.ts";
import { loudnessOf } from "./strike.ts";
import { FASTEST } from "./tension.ts";

export type SoundtrackRule =
  | "bent-music"
  | "broken-line"
  | "deep-music"
  | "flat"
  | "hidden-voice"
  | "no-cause"
  | "no-line"
  | "no-place"
  | "no-quiet"
  | "no-recording"
  | "no-voice"
  | "other-material"
  | "past-end"
  | "same-again"
  | "talk-over"
  | "thin"
  | "too-many"
  | "wrong-tension";

export type SoundtrackFinding = Finding<SoundtrackRule>;

/** What the check has to know about the recordings: how many seconds each file has. */
export type Lengths = (file: string) => Second | undefined;

/** Music that is bent by more than this share sounds like another piece, or like a broken tape. */
const BENT = 0.08;
/** Voices, steps, hits, a place and music are five. More than that at once is mud. */
const MANY = 5;
/** Seconds that count as the same moment. */
const TOGETHER = 0.4;
/** A hit this loud is one that the film is built round. */
const PEAK = 5;

const seconds = (at: Second): string => `${Number(at.toFixed(2))} s`;

const say = (
  rule: SoundtrackRule,
  severity: Finding["severity"],
  who: string,
  at: Second,
  message: string,
  fix: string,
): SoundtrackFinding => ({ rule, severity, who, at, message, fix });

function placesOf({ places }: SoundtrackPlan): readonly SoundtrackFinding[] {
  const [first] = places;
  if (first === undefined || first.from > 0) {
    const message = "the film begins in a place that nobody describes, so nothing in it has an echo";
    return [say("no-place", "error", first?.name ?? "the film", 0, message, "add a place with `from: 0`")];
  }
  return places.slice(1).flatMap(({ name, from }, index) => {
    const before = places[index];
    const message = `it begins before ${before?.name ?? "the place"} does`;
    return before !== undefined && from <= before.from
      ? [say("no-place", "error", name, from, message, "write the places in the order of the film")]
      : [];
  });
}

/** One finding for each pair of materials, and not one for each step. */
function contactsOf(plan: SoundtrackPlan, lengths: Lengths): readonly SoundtrackFinding[] {
  const { recordings = [] } = plan;
  const contacts = laidContacts(plan, lengths);
  const groups = Map.groupBy(contacts, ({ kind, of }) => `${kind} of ${of[0]} on ${of[1]}`);
  return [...groups].flatMap(([name, group]) => {
    const [first] = group;
    if (first === undefined) {
      return [];
    }
    const all = fitting(first, recordings);
    const [best] = all;
    const times = group.length === 1 ? "once" : `${group.length} times`;
    if (best === undefined) {
      const message = `a ${name} is seen ${times}, and nothing is there to be heard`;
      const fix = `add a recording with \`kind: "${first.kind}"\` and \`of: ["${first.of.join('", "')}"]\``;
      return [say("no-recording", "error", first.what, first.at, message, fix)];
    }
    if (strangeness(first, best.recording) >= STRANGE) {
      const message = `a ${name} would sound like ${best.recording.of.join(" on ")}`;
      const fix = `add a recording of ${first.of.join(" on ")}, or of materials of the same kind`;
      return [say("other-material", "warning", first.what, first.at, message, fix)];
    }
    const good = all.filter(({ off }) => off <= best.off + 0.75).length;
    const near = group.find((one, index) => index > 0 && one.at - (group[index - 1]?.at ?? 0) < 1);
    if (good < 3 && near !== undefined && group.length > 3) {
      const message = `a ${name} is heard ${times}, and there ${good === 1 ? "is one sound" : "are two sounds"} for it`;
      const fix =
        "add recordings, or name more `hits` in the one that is there. Four or more do not sound like a machine";
      return [say("same-again", "warning", first.what, near.at, message, fix)];
    }
    return [];
  });
}

const endOf = (line: Line, lengths: Lengths): Second =>
  line.at + (line.file === undefined ? line.words.length / 15 : (lengths(line.file) ?? 0));

function linesOf(plan: SoundtrackPlan, lengths: Lengths): readonly SoundtrackFinding[] {
  const lines = (plan.lines ?? []).toSorted((one, two) => one.at - two.at);
  return lines.flatMap((line, index) => {
    const found: SoundtrackFinding[] = [];
    const { who, words, at } = line;
    const ends = endOf(line, lengths);
    if (plan.voices?.[who] === undefined) {
      const message = `"${words}" is spoken, and nobody has chosen a voice for ${who}`;
      found.push(say("no-voice", "error", who, at, message, `add ${who} to \`voices\``));
    }
    if (line.file === undefined) {
      const message = `"${words}" has no recording`;
      found.push(say("no-line", "error", who, at, message, "have it spoken, and give the `file`. Say the price first"));
    }
    if (ends > plan.seconds) {
      const message = `"${words}" ends at ${seconds(ends)}, and the film at ${seconds(plan.seconds)}`;
      found.push(say("broken-line", "error", who, at, message, `begin at ${seconds(plan.seconds - (ends - at))}`));
    }
    const quiet = (plan.silences ?? []).find(([from, until]) => at < until && ends > from + 0.15);
    if (quiet !== undefined) {
      const message = `"${words}" goes on into the silence at ${seconds(quiet[0])}`;
      const fix = `begin ${seconds(ends - quiet[0])} earlier, or begin the silence at ${seconds(ends)}`;
      found.push(say("talk-over", "warning", who, at, message, fix));
    }
    const next = lines[index + 1];
    if (next !== undefined && next.at < ends - 0.1) {
      const message = `"${words}" is still spoken when ${next.who} says "${next.words}"`;
      found.push(say("talk-over", "warning", who, next.at, message, `begin the second line at ${seconds(ends)}`));
    }
    return found;
  });
}

function takesOf(plan: SoundtrackPlan, lengths: Lengths): readonly SoundtrackFinding[] {
  const takes = (plan.takes ?? []).toSorted((one, two) => one.at - two.at);
  return takes.flatMap((take, index) => {
    const long = lengths(take.file);
    const has = long === undefined ? Number.POSITIVE_INFINITY : take.at + long - (take.from ?? 0);
    const ends = endOfTake(take, long);
    const next = takes[index + 1];
    const found: SoundtrackFinding[] = [];
    if (take.at >= plan.seconds || take.at >= has || ends > has + 0.1) {
      const message = `it is heard from ${seconds(take.at)} to ${seconds(ends)}, and its sound or the film ends before that`;
      found.push(
        say("past-end", "error", take.file, take.at, message, "set its `at`, `from` and `until` as in the cut"),
      );
    }
    const voiced = take.cries === undefined ? undefined : lengths(take.cries.file);
    const heard = Math.min(ends, voiced === undefined ? ends : take.at + voiced - (take.from ?? 0));
    const lost = take.cries?.during.find(([from, until]) => from < take.at || until > heard + 0.1 || until <= from);
    if (lost !== undefined) {
      const message = `a cry is asked for from ${seconds(lost[0])} to ${seconds(lost[1])}, and the take and its voices are there from ${seconds(take.at)} to ${seconds(heard)}`;
      const fix = "give `during` in seconds of the film, inside those of the take";
      found.push(say("past-end", "error", take.cries?.file ?? take.file, lost[0], message, fix));
    }
    if (next !== undefined && ends > next.at + 0.2) {
      const message = `it goes on until ${seconds(ends)}, and ${next.file} begins at ${seconds(next.at)}: two rooms at once`;
      found.push(say("too-many", "warning", take.file, next.at, message, `end it with \`until: ${next.at}\``));
    }
    return found;
  });
}

function scoreOf(plan: SoundtrackPlan, lengths: Lengths): readonly SoundtrackFinding[] {
  const { score } = plan;
  if (score === undefined) {
    return [];
  }
  const all = laid(score, plan.seconds);
  const found = all.flatMap(({ from, until, speed }) => {
    if (Math.abs(speed - 1) <= BENT) {
      return [];
    }
    const message = `the music plays ${Math.round(Math.abs(speed - 1) * 100)} % ${speed > 1 ? "faster" : "slower"} from ${seconds(from)} to ${seconds(until)}`;
    const beats = Math.max(1, Math.round(((until - from) * score.tempo) / 60));
    const at = from + (beats * 60) / score.tempo;
    const fix = `leave out ${seconds(until)} from \`lands\`, or move that moment to ${seconds(at)}`;
    return [say("bent-music", "warning", score.file, from, message, fix)];
  });
  const last = all.at(-1);
  const has = lengths(score.file);
  const wants = last === undefined ? 0 : last.music + (last.until - last.from) * last.speed;
  if (has !== undefined && wants > has + 0.5) {
    const message = `the film wants ${seconds(wants)} of it, and it has ${seconds(has)}`;
    const fix = "take a longer piece, or end the last stretch in a silence";
    found.push(say("past-end", "warning", score.file, plan.seconds - (wants - has), message, fix));
  }
  return found;
}

const wrong = (at: Second, message: string, fix: string): SoundtrackFinding =>
  say("wrong-tension", "error", "tension", at, message, fix);

/** A curve, beats and rises that can be played, and a recording for each of them. */
function tensionOf({ tension, seconds: whole }: SoundtrackPlan): readonly SoundtrackFinding[] {
  if (tension === undefined) {
    return [];
  }
  const { danger, drone, drum = [], chases = [], riser, rises = [] } = tension;
  const found: SoundtrackFinding[] = [];
  const odd = danger.find(([at, near], index) => near < 0 || near > 1 || at <= (danger[index - 1]?.[0] ?? -1));
  if (danger.length === 0 || odd !== undefined) {
    const message = "`danger` is no curve from 0 to 1 in the order of the film, so nothing knows how near it is";
    found.push(wrong(odd?.[0] ?? 0, message, "write pairs such as `[[0, 0.2], [9.9, 0.9], [10, 0]]`"));
  }
  if (drone === undefined && chases.length === 0 && rises.length === 0) {
    found.push(wrong(0, "it has a curve and nothing that plays it", "add a `drone`, or a `drum` with its `chases`"));
  }
  const [chase] = chases;
  if (chase !== undefined && drum.length === 0) {
    found.push(wrong(chase.from, "a chase has no drum", "add a recording of one blow to `drum`"));
  }
  const [rise] = rises;
  if (rise !== undefined && riser === undefined) {
    found.push(wrong(rise[0], "something rises and there is no sound for it", "add a recording as `riser`"));
  }
  const stretches = [...rises, ...chases.map(({ from, until }) => [from, until] as const)];
  for (const [from, until] of stretches) {
    if (until <= from || until > whole + 0.05) {
      const message = `it goes from ${seconds(from)} to ${seconds(until)}, and the film ends at ${seconds(whole)}`;
      found.push(wrong(from, message, "give the seconds of the film, the earlier one first"));
    }
  }
  for (const { from, every } of chases) {
    if (every !== undefined && Math.min(...every) < FASTEST) {
      const message = `beats every ${seconds(Math.min(...every))} are a buzz and no drum`;
      found.push(wrong(from, message, `wait ${FASTEST} s or more in \`every\``));
    }
  }
  return found;
}

const isPeak = (contact: Contact): boolean => contact.kind !== "step" && loudnessOf(contact) >= PEAK;

/** A loud moment is loud because of the quiet before it. */
function quietOf(plan: SoundtrackPlan): readonly SoundtrackFinding[] {
  const peaks = (plan.contacts ?? []).filter(isPeak).toSorted((one, two) => loudnessOf(two) - loudnessOf(one));
  const [top] = peaks;
  const isSetUp = peaks.some(({ at }) =>
    (plan.silences ?? []).some(([from, until]) => until <= at + 0.05 && at - from < 2),
  );
  if (top === undefined || isSetUp) {
    return [];
  }
  const message = "it is the largest hit of the film, and nothing is quiet before it or before any other";
  const from = Math.max(0, top.at - 0.4);
  const fix = `add \`silences: [[${from.toFixed(2)}, ${Math.max(0, top.at - 0.02).toFixed(2)}]]\``;
  return [say("no-quiet", "warning", top.what, top.at, message, fix)];
}

/** How many kinds of sound are heard at once. Ears hold about five. */
function crowdOf(plan: SoundtrackPlan, lengths: Lengths): readonly SoundtrackFinding[] {
  const always =
    Number(plan.score !== undefined || plan.tension !== undefined) +
    Number(plan.places.some(({ bed }) => bed !== undefined));
  const events = [
    ...laidContacts(plan, lengths).map(({ at, what, kind }) => ({
      from: at,
      until: at + TOGETHER,
      // Two people who run are one sound to an ear.
      what: kind === "step" ? "steps" : `${kind} of ${what}`,
    })),
    ...(plan.lines ?? []).map((line) => ({ from: line.at, until: endOf(line, lengths), what: line.who })),
    ...(plan.cues ?? []).map(({ at, until, why }) => ({ from: at, until: until ?? at + 1, what: why })),
  ];
  let free = Number.NEGATIVE_INFINITY;
  return events
    .toSorted((one, two) => one.from - two.from)
    .flatMap(({ from }) => {
      const now = new Set(events.flatMap((one) => (one.from <= from && one.until > from ? [one.what] : [])));
      if (now.size + always <= MANY || from < free) {
        return [];
      }
      free = from + 2;
      const message = `${now.size + always} kinds of sound at once: ${[...now].join(", ")}${always > 0 ? ", over the place and the music" : ""}`;
      const fix = "keep the two that tell the story here, and leave out or soften the rest";
      return [say("too-many", "warning", [...now].at(-1) ?? "", from, message, fix)];
    });
}

function cuesOf({ cues = [], seconds: whole }: SoundtrackPlan): readonly SoundtrackFinding[] {
  return cues.flatMap(({ file, at, why }) => [
    ...(why.trim() === ""
      ? [
          say(
            "no-cause",
            "error",
            file,
            at,
            "nothing in the picture makes this sound",
            "say in `why` what is seen, or leave it out",
          ),
        ]
      : []),
    ...(at >= whole
      ? [say("past-end", "error", file, at, `the film ends at ${seconds(whole)}`, "begin it earlier")]
      : []),
  ]);
}

/** Finds what is wrong with the plan of a soundtrack, in the order in which it is heard. No sound is made for it.
 * `spoken` has the seconds of a line without the silence before it. */
export const checkSoundtrack = (
  plan: SoundtrackPlan,
  lengths: Lengths,
  spoken: Lengths = lengths,
): readonly SoundtrackFinding[] =>
  [
    ...placesOf(plan),
    ...takesOf(plan, lengths),
    ...contactsOf(plan, lengths),
    ...linesOf(plan, spoken),
    ...cuesOf(plan),
    ...scoreOf(plan, lengths),
    ...tensionOf(plan),
    ...quietOf(plan),
    ...crowdOf(plan, spoken),
  ].toSorted((one, two) => one.at - two.at);
