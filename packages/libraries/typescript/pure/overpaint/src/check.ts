import { type Part, partsOf } from "./area.ts";
import { type Area, type Film, safeArea, type Second } from "./film.ts";
import type { Captions, Layer, Letter, OwnLayer, Panel } from "./layers.ts";
import type { Overlay } from "./overlay.ts";
import { stepOf, whereIs, widthFor } from "./panel.ts";
import { lettersOf, MOST_LETTERS, pagesOf, plainOf, type Word } from "./voice.ts";

export type Rule =
  | "about-nothing"
  | "after-film"
  | "covers"
  | "cut-word"
  | "doubtful-word"
  | "flash"
  | "never-up"
  | "not-said"
  | "out-of-order"
  | "out-of-picture"
  | "too-fast"
  | "too-long";

/** What a rule reports. It has the fields of a finding of `underpaint check`, so one program can read both. */
export interface Finding<Name extends string = Rule> {
  readonly rule: Name;
  readonly severity: "error" | "warning";
  readonly who: string;
  readonly at: Second;
  readonly message: string;
  readonly fix: string;
}

/** Letters that people read in a second. */
const READS = 20;
/** Seconds that somebody needs to see that there is something to read. */
const SEES = 0.5;
/** Seconds by which a cut may reach into a word. Nobody hears so little. */
const GRAZE = 0.04;
/** A layer that comes or goes nearer to a cut than this looks like a mistake. */
const FLASH = 0.25;

const seconds = (time: Second): string => `${Number(time.toFixed(2))} s`;

type Report = Omit<Finding, "severity" | "who">;
const wrong = (who: string, report: Report): Finding => ({ ...report, severity: "error", who });
const doubt = (who: string, report: Report): Finding => ({ ...report, severity: "warning", who });

function timesOf({ name, at, until, letters }: Part, film: Film): readonly Finding[] {
  if (until <= at) {
    return [
      wrong(name, {
        rule: "never-up",
        at,
        message: `it ends at ${seconds(until)}, before it starts`,
        fix: `end it after ${seconds(at + 1)}`,
      }),
    ];
  }
  const found: Finding[] = [];
  if (until > film.seconds + 0.01) {
    const message = `it is up until ${seconds(until)}, and the film ends at ${seconds(film.seconds)}`;
    found.push(
      wrong(name, {
        rule: "after-film",
        at,
        message,
        fix: `start it ${seconds(until - film.seconds)} earlier, or make it shorter`,
      }),
    );
  }
  const needs = SEES + letters / READS;
  if (letters > 0 && until - at < needs) {
    const message = `${letters} letters are up for ${seconds(until - at)}, and people need ${seconds(needs)}`;
    found.push(
      doubt(name, {
        rule: "too-fast",
        at,
        message,
        fix: `keep it until ${seconds(at + needs)}, or say it in fewer words`,
      }),
    );
  }
  for (const cut of film.cuts ?? []) {
    const [after, before] = [cut - at, until - cut];
    if ((after > GRAZE && after < FLASH) || (before > GRAZE && before < FLASH)) {
      const [verb, fix] = after < FLASH ? ["comes", "start"] : ["goes", "end"];
      const message = `it ${verb} ${seconds(Math.min(after, before))} from the cut at ${seconds(cut)}, which looks like a flash`;
      found.push(doubt(name, { rule: "flash", at: cut, message, fix: `${fix} it on the cut` }));
    }
  }
  return found;
}

function* moments({ at, until }: Part): Generator<Second> {
  for (let time = at; time < until; time += 0.25) {
    yield time;
  }
}

/** Whether a part of an area is out of the room that it has. */
const outside = ({ left, top, width: long, height: high }: Area, room: Area): boolean =>
  left < room.left - 1 ||
  top < room.top - 1 ||
  left + long > room.left + room.width + 1 ||
  top + high > room.top + room.height + 1;

/** Whether two areas have a piece in common. */
const meet = (one: Area, two: Area): boolean =>
  one.left < two.left + two.width &&
  two.left < one.left + one.width &&
  one.top < two.top + two.height &&
  two.top < one.top + one.height;

function placeOf(part: Part, film: Film): readonly Finding[] {
  const safe = safeArea(film);
  const [width, height] = film.size;
  for (const time of moments(part)) {
    const area = part.area(time);
    // What fills the picture, or is drawn by the project, has no edges to keep in.
    if (area.width === 0 || area.width === width) {
      return [];
    }
    if (outside(area, { left: 0, top: 0, width, height })) {
      return [
        wrong(part.name, {
          rule: "out-of-picture",
          at: time,
          message: "a part of it is outside the picture",
          fix: 'give it a place in words, such as "bottom left"',
        }),
      ];
    }
    if (outside(area, safe)) {
      const message = "it stands so near the edge that a player or a phone can cover it";
      const fix = `keep it between ${Math.round(safe.left)} and ${Math.round(safe.left + safe.width)} across, and ${Math.round(safe.top)} and ${Math.round(safe.top + safe.height)} down`;
      return [doubt(part.name, { rule: "out-of-picture", at: time, message, fix })];
    }
  }
  return [];
}

function covered(parts: readonly Part[]): readonly Finding[] {
  return parts.flatMap((part, index) =>
    parts.slice(index + 1).flatMap((over): readonly Finding[] => {
      const at = [...moments(over)].find(
        (time) => time >= part.at && time < part.until && meet(part.area(time), over.area(time)),
      );
      if (at === undefined) {
        return [];
      }
      return [
        doubt(over.name, {
          rule: "covers",
          at,
          message: `it covers ${part.name}`,
          fix: `start it after ${seconds(part.until)}, or give it another place`,
        }),
      ];
    }),
  );
}

/** The pause between two words that is nearest to a second. */
function pauseNear(words: readonly Word[], cut: Second): Second {
  const pauses = words.flatMap((word, index) => {
    const next = words.at(index + 1)?.start ?? Number.POSITIVE_INFINITY;
    return index + 1 === words.length || next - word.end >= 0.06 ? [Math.min(Math.max(cut, word.end), next)] : [];
  });
  return (
    [words.at(0)?.start ?? cut, ...pauses].toSorted((one, two) => Math.abs(one - cut) - Math.abs(two - cut)).at(0) ??
    cut
  );
}

function voiceOf({ words, feelings }: Captions, film: Film): readonly Finding[] {
  const cut = (film.cuts ?? []).flatMap((time): readonly Finding[] => {
    const word = words.find(({ start, end }) => start + GRAZE < time && time < end - GRAZE);
    if (word === undefined) {
      return [];
    }
    const message = `the cut falls on "${word.word}", from ${seconds(word.start)} to ${seconds(word.end)}`;
    return [
      wrong("the voice", { rule: "cut-word", at: time, message, fix: `cut at ${seconds(pauseNear(words, time))}` }),
    ];
  });
  const doubtful = words.flatMap((word) =>
    word.doubtful === true
      ? [
          doubt("the voice", {
            rule: "doubtful-word",
            at: word.start,
            message: `"${word.word}" may have the wrong time`,
            fix: "listen to it, and correct its seconds",
          }),
        ]
      : [],
  );
  const long = pagesOf(words, film).flatMap((page): readonly Finding[] => {
    const [letters, most] = [lettersOf(page.words), MOST_LETTERS[film.size[0] >= film.size[1] ? "wide" : "tall"]];
    return letters > most
      ? [
          wrong("the captions", {
            rule: "too-long",
            at: page.at,
            message: `a word has ${letters} letters, and ${most} fit`,
            fix: "write it shorter",
          }),
        ]
      : [];
  });
  const lost = Object.keys(feelings).flatMap((name) =>
    words.some(({ word }) => plainOf(word) === plainOf(name))
      ? []
      : [
          wrong("the captions", {
            rule: "not-said",
            at: words.at(0)?.start ?? 0,
            message: `"${name}" has a feeling, and nobody says it`,
            fix: "write it as in the recording",
          }),
        ],
  );
  return [...cut, ...doubtful, ...long, ...lost];
}

function codeOf(panel: Panel): readonly Finding[] {
  const { name, code, foot, width } = panel;
  const found: Finding[] = [];
  for (const steps of [code, foot]) {
    const late = steps.find(({ at }, index) => at <= (steps.at(index - 1)?.at ?? 0) && index > 0);
    if (late !== undefined) {
      found.push(
        wrong(name, {
          rule: "out-of-order",
          at: late.at,
          message: `a step at ${seconds(late.at)} stands after a later one`,
          fix: "write the steps in the order in which they happen",
        }),
      );
    }
  }
  for (const { at, lines } of code) {
    const line = lines.find((one) => widthFor(one) > width);
    if (line !== undefined) {
      found.push(
        wrong(name, {
          rule: "too-long",
          at,
          message: `"${line}" is wider than the panel`,
          fix: `make the panel ${Math.ceil(widthFor(line) / 10) * 10} wide, or break the line`,
        }),
      );
    }
  }
  for (const step of foot) {
    if (step.about !== undefined && whereIs(panel, step) === undefined) {
      const lines = stepOf(code, step.at)?.lines.length ?? 0;
      found.push(
        wrong(name, {
          rule: "about-nothing",
          at: step.at,
          message: `none of its ${lines} lines has "${step.about}" at that second`,
          fix: "copy a piece of the code that stands there then",
        }),
      );
    }
  }
  return found;
}

function pageOf({ at, ending, through, paragraphs }: Letter): readonly Finding[] {
  const says = paragraphs.flat().some(({ word }) => plainOf(word) === plainOf(through ?? ""));
  if (ending !== "dive" || says) {
    return [];
  }
  const message =
    through === undefined
      ? "the camera flies through a word, and none is named"
      : `the letter does not say "${through}"`;
  return [wrong("the letter", { rule: "not-said", at, message, fix: "name a word of the letter in `through`" })];
}

function rulesOf(layer: Layer | OwnLayer, film: Film): readonly Finding[] {
  switch (layer.kind) {
    case "captions":
      return voiceOf(layer, film);
    case "letter":
      return pageOf(layer);
    case "panel":
      return codeOf(layer);
    case "note":
    case "own":
    case "title":
      return [];
    default:
      throw new Error("Unknown layer");
  }
}

/** Finds what is wrong with an overlay, in the order in which it happens. It draws nothing and needs no film. */
export function check({ film, layers }: Overlay): readonly Finding[] {
  const parts = layers.map((layer) => partsOf(layer, film));
  // The pages of one layer never stand there together.
  const all = parts.flat();
  const found = [
    ...layers.flatMap((layer) => rulesOf(layer, film)),
    ...all.flatMap((part) => [...timesOf(part, film), ...placeOf(part, film)]),
    ...covered(all),
  ];
  return found.toSorted((one, two) => one.at - two.at);
}
