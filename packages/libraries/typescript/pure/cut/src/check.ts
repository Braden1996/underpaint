import type { Finding, Second } from "@underpaint/overpaint";

import type { Cut } from "./cut.ts";
import { apart, brightness, lightOf, type Look, meanOf, relit, type Shown, shownIn, towards, warmth } from "./light.ts";
import { type Placed, placed } from "./place.ts";

export type CutRule =
  | "cut-word"
  | "leap"
  | "loud-jump"
  | "not-there"
  | "other-light"
  | "own-sounds"
  | "past-end"
  | "shown-twice"
  | "small";

export type CutFinding = Finding<CutRule>;

/** Seconds by which a cut may reach into a word. Nobody hears so little. */
const GRAZE = 0.04;
/** The step in brightness between two pictures that a leap has at least, and how much more it is than the movement before it. */
const LEAP = { least: 8, times: 3 };
/** Two pictures nearer than this are the same one, stored twice. */
const SAME = 1.2;
/** The share by which a light may change in the middle of a movement, and at a cut. The second is a guess: we have no film to set it on. */
const LIGHT = { join: 0.04, cut: 0.15 };
/** The jump in LUFS that people hear. */
const LOUD = 6;
/** Softer than this is silence. */
const SILENCE = -50;
/** Seconds beside a cut in which its sound is measured. */
const BESIDE = 2;

const seconds = (time: Second): string => `${Number(time.toFixed(2))} s`;

/** Two clips that follow each other, and what the film shows of them. */
interface Join {
  readonly before: Placed;
  readonly after: Placed;
  readonly ends: readonly Shown[];
  readonly begins: readonly Shown[];
  readonly at: Second;
}

const doubt = (rule: CutRule, { after, at }: Join, message: string, fix: string): CutFinding => ({
  rule,
  severity: "warning",
  who: after.name,
  at,
  message,
  fix,
});

/** Whether every file is there, and has what the film takes from it. */
function filesOf(
  { clip, name, start, first, count }: Placed,
  { plan: { rate, size } }: Cut,
  look: Look,
): readonly CutFinding[] {
  const at = start / rate;
  const wrong = (rule: CutRule, message: string, fix: string): CutFinding => ({
    rule,
    severity: "error",
    who: name,
    at,
    message,
    fix,
  });
  const found: CutFinding[] = [];
  const parts = [
    { file: clip.file, from: clip.from, until: clip.until },
    ...clip.mends.map(({ file, from, at: begins, until }) => ({ file, from, until: from + until - begins })),
  ];
  for (const { file, from, until } of parts) {
    const seen = look(file);
    if (seen === undefined) {
      found.push(wrong("not-there", `${file} cannot be read`, "save the take under this name"));
      continue;
    }
    const long = seen.pictures.length / rate;
    if (from < 0) {
      const message = `the film wants ${file} from ${seconds(from)}, and it begins at 0 s`;
      found.push(wrong("past-end", message, "begin at 0 s or later, with `from` in seconds of the take"));
    } else if ((until ?? 0) > long + 0.5 / rate || from >= long) {
      const message = `${file} is ${seconds(long)} long, and the film wants it from ${seconds(from)} to ${seconds(until ?? long)}`;
      found.push(wrong("past-end", message, `take a piece that ends at ${seconds(long)} or before`));
    }
    const [width, height] = seen.size;
    const grown = Math.max(size[0] / width, size[1] / height);
    if (grown > 1.5) {
      const message = `${file} is ${width} by ${height}, and grows ${grown.toFixed(1)} times`;
      found.push({
        ...wrong("small", message, "render a smaller film, or enlarge the take with an upscaler"),
        severity: "warning",
      });
    }
  }
  if (found.some(({ severity }) => severity === "error")) {
    return found;
  }
  if (count === 0) {
    const message = `nothing of it is left between ${seconds(clip.from)} and ${seconds(clip.until ?? clip.from)}`;
    found.push(wrong("past-end", message, "end it after it begins, with `until` in seconds of the take"));
    return found;
  }
  // The seconds of the take that the film shows, also when nobody has said where it ends.
  const [from, until] = [clip.from, (first + count + 0.5) / rate];
  let free = from;
  for (const { at: begins, until: ends, file } of clip.mends.toSorted((one, two) => one.at - two.at)) {
    if (ends <= begins || begins < from || ends > until) {
      const message = `${file} mends ${seconds(begins)} to ${seconds(ends)}, and the film does not show that piece`;
      found.push(
        wrong("past-end", message, "give the seconds of the take, from the first to the last that it replaces"),
      );
    } else if (begins < free) {
      const message = `${file} mends ${seconds(begins)} to ${seconds(ends)}, and another file mends a part of that`;
      found.push(wrong("past-end", message, `begin it at ${seconds(free)}, or shorten the other one`));
    }
    free = Math.max(free, ends);
  }
  return found;
}

const median = (values: readonly number[]): number =>
  values.toSorted((one, two) => one - two).at(Math.floor(values.length / 2)) ?? 0;

/** How much the picture moves from one to the next. */
const movement = (shown: readonly Shown[]): number =>
  median(shown.slice(1).flatMap((one, index) => apart(shown[index] ?? one, one)));

/** Whether the pictures leap where the film goes on without a cut. */
function leaps(before: readonly Shown[], after: readonly Shown[]): boolean {
  const [last, first] = [before.at(-1), after.at(0)];
  if (last === undefined || first === undefined) {
    return false;
  }
  const usual = Math.max(movement(before.slice(-12)), movement(after.slice(0, 12)));
  return apart(last, first) > Math.max(LEAP.least, usual * LEAP.times);
}

const share = (one: number, two: number): number => Math.abs(one - two) / Math.max(1, two);

/** A take that goes on has the light of the picture that it goes on from. */
function goingOn(join: Join): readonly CutFinding[] {
  const [last, first] = [join.ends.at(-1), join.begins.at(0)];
  if (last === undefined || first === undefined) {
    return [];
  }
  const [then, now] = [meanOf(last), meanOf(first)];
  // Another light alone is no other picture.
  if (
    leaps(
      join.ends,
      join.begins.map((one) => relit(one, now, then)),
    )
  ) {
    const message = "it goes on from the take before, and its first picture is another one";
    return [
      doubt(
        "leap",
        join,
        message,
        "make it from the last picture of the take before, or cut to it with `goesOn: false`",
      ),
    ];
  }
  const jump = Math.max(...then.map((value, index) => share(now[index] ?? 0, value)));
  if (jump <= LIGHT.join) {
    return [];
  }
  const message = `its colours change by ${Math.round(jump * 100)} % in the middle of a movement`;
  return [doubt("other-light", join, message, `give the clip \`${towards(now, then, join.after.clip.light)}\``)];
}

/** A cut shows another picture. The same one again looks like a film that hangs. */
function cutting(join: Join): readonly CutFinding[] {
  const [last, first] = [join.ends.at(-1), join.begins.at(0)];
  if (last === undefined || first === undefined || apart(last, first) > SAME) {
    return [];
  }
  const message = "it begins with the last picture of the clip before, so the film hangs for a moment";
  return [doubt("shown-twice", join, message, "give the clip `goesOn: true`")];
}

/** One clip between two that look alike, and it does not. */
function between(one: Join, two: Join): readonly CutFinding[] {
  if (one.after.clip.goesOn || two.after.clip.goesOn) {
    return [];
  }
  const [before, now, after] = [lightOf(one.ends), lightOf(one.begins), lightOf(two.begins)];
  const middle = lightOf([...one.ends, ...two.begins]);
  const measures = [
    { of: brightness, more: "brighter", less: "darker" },
    { of: warmth, more: "warmer", less: "colder" },
  ];
  const told = measures.flatMap(({ of, more, less }) => {
    const [left, here, right, wanted] = [of(before), of(now), of(after), of(middle)];
    const off = (here - wanted) / Math.max(wanted, 0.01);
    const isAlone =
      Math.abs(here - left) > Math.abs(left - right) * 2 && Math.abs(here - right) > Math.abs(left - right) * 2;
    return isAlone && Math.abs(off) > LIGHT.cut
      ? [`${Math.round(Math.abs(off) * 100)} % ${off > 0 ? more : less}`]
      : [];
  });
  if (told.length === 0) {
    return [];
  }
  const message = `it is ${told.join(" and ")} than the clips on both sides, which look alike`;
  const fix = `when all three are in one place, give it \`${towards(now, middle, one.after.clip.light)}\``;
  return [doubt("other-light", one, message, fix)];
}

/** How loud a piece is, without its silence. */
function loudness(loud: readonly number[], from: Second, until: Second): number | undefined {
  const heard = loud.slice(Math.floor(from * 10), Math.ceil(until * 10)).filter((value) => value > SILENCE);
  const power = heard.reduce((sum, value) => sum + 10 ** (value / 10), 0) / heard.length;
  return heard.length < 3 ? undefined : 10 * Math.log10(power);
}

/** Two takes come with sounds that nobody has held against each other. */
function sounds(join: Join, rate: number, look: Look): readonly CutFinding[] {
  const beside = ({ clip, first, count }: Placed, isEnd: boolean): number | undefined => {
    const [from, until] = [first / rate, (first + count) / rate];
    // The meter hears the last 0.4 s, so the first of them belong to what came before.
    const [begins, ends] = isEnd
      ? [Math.max(from + 0.4, until - BESIDE), until]
      : [from + 0.4, Math.min(until, from + 0.4 + BESIDE)];
    const loud = loudness(look(clip.file)?.loud ?? [], begins, ends);
    return loud === undefined ? undefined : loud + clip.louder;
  };
  const [then, now] = [beside(join.before, true), beside(join.after, false)];
  if (then === undefined || now === undefined || Math.abs(now - then) <= LOUD) {
    return [];
  }
  const message = `its sound is ${Math.abs(now - then).toFixed(0)} dB ${now > then ? "louder" : "softer"} than that of the clip before`;
  const louder = Number((join.after.clip.louder + then - now).toFixed(1));
  return [doubt("loud-jump", join, message, `when it is not meant so, give the clip \`louder: ${louder}\``)];
}

/** A join that falls on a word. It breaks the word when every take brings its own sound. */
function word(join: Join, { plan: { voice = [], sound } }: Cut): readonly CutFinding[] {
  const broken = voice.find(({ start, end }) => join.at - start > GRAZE && end - join.at > GRAZE);
  if (broken === undefined || (sound !== undefined && join.after.clip.goesOn)) {
    return [];
  }
  const near = join.at - broken.start < broken.end - join.at ? broken.start : broken.end;
  const message = `the cut falls on "${broken.word}"${sound === undefined ? ", and breaks it" : ""}`;
  const by = near - join.at;
  const fix = `end the clip before it ${seconds(Math.abs(by))} ${by < 0 ? "earlier" : "later"}`;
  const finding = doubt("cut-word", join, message, fix);
  return [sound === undefined ? { ...finding, severity: "error" } : finding];
}

/** Whether a better piece fits the take on both sides. */
function mended({ clip, name, start, pieces }: Placed, rate: number, look: Look): readonly CutFinding[] {
  let now = start;
  return pieces.slice(1).flatMap((piece, index) => {
    const before = pieces[index];
    now += before?.count ?? 0;
    const parts = [before === undefined ? [] : [before], [piece]].map((some) => shownIn({ pieces: some }, look));
    const [left = [], right = []] = parts;
    if (!leaps(left, right)) {
      return [];
    }
    const better = piece.file === clip.file ? (before?.file ?? "") : piece.file;
    return [
      {
        rule: "leap",
        severity: "warning",
        who: name,
        at: now / rate,
        message: `the picture leaps where ${better} ${piece.file === clip.file ? "ends" : "begins"}`,
        fix: "move `at` or `until` to a second at which both have the same picture",
      },
    ];
  });
}

/** Finds what is wrong with a film made of takes, in the order in which it happens. */
export function checkCut(cut: Cut, look: Look): readonly CutFinding[] {
  const { rate, sound, under } = cut.plan;
  const film = placed(cut, (file) => look(file)?.pictures.length ?? 0);
  const files = film.flatMap((one) => filesOf(one, cut, look));
  const shown = film.map((one) => shownIn(one, look));
  const joins = film.slice(1).flatMap((after, index): readonly Join[] => {
    const before = film[index];
    const [ends = [], begins = []] = [shown[index], shown[index + 1]];
    return before === undefined ? [] : [{ before, after, ends, begins, at: after.start / rate }];
  });
  const isHeard = sound === undefined || under !== undefined;
  const rules = [
    ...joins.flatMap((join) => (join.after.clip.goesOn ? goingOn(join) : cutting(join))),
    ...joins.slice(1).flatMap((join, index) => between(joins[index] ?? join, join)),
    ...(isHeard ? joins.flatMap((join) => sounds(join, rate, look)) : []),
    ...joins.flatMap((join) => word(join, cut)),
  ];
  return [...files, ...rules, ...film.flatMap((one) => mended(one, rate, look))].toSorted(
    (one, two) => one.at - two.at,
  );
}

/** Every take plays its own sound. A model gives each of them other music, another room and other steps, also when it is told not to. */
export function ownSounds({ plan, clips }: Cut, look: Look): readonly CutFinding[] {
  const heard = new Set(
    clips.map(({ file }) => file).filter((file) => (look(file)?.loud ?? []).some((loud) => loud > SILENCE)),
  );
  const isMixed = plan.sound !== undefined && plan.under === undefined;
  if (heard.size < 2 || isMixed) {
    return [];
  }
  const message = `${heard.size} takes bring sounds of their own, each with other music and another room`;
  const fix =
    "make one sound for the whole film with `underpaint-soundtrack`, and give it as `sound` without `under`. Its `takes` keep their steps and hits, parted from their music";
  return [{ rule: "own-sounds", severity: "warning", who: "the film", at: 0, message, fix }];
}
