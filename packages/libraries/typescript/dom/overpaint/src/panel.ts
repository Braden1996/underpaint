import type { Pane, Wave } from "./glass.ts";
import { paint, plain } from "./paint.ts";
import { arrive, mix, settle, share, stepAt } from "./time.ts";
import { Words } from "./words.ts";

type Tone = "error" | "good" | "quiet";

/** The code that stands in the panel from a second on. */
interface CodeStep {
  readonly at: number;
  readonly lines: readonly string[];
}

/** What the foot says from a second on. */
interface FootStep {
  readonly at: number;
  readonly tone: Tone;
  readonly says: string;
  /** Stands at the other end of the foot. */
  readonly count?: string;
  /** More about it, in a second line. The foot opens for it. */
  readonly more?: string;
  /** The letters that it is about: which line of the panel, from which column, and how many. The colour starts there. */
  readonly about?: readonly [line: number, column: number, letters: number];
}

export interface PanelPlan {
  readonly name: string;
  /** The number of the first line. */
  readonly first: number;
  readonly width: number;
  readonly code: readonly CodeStep[];
  readonly foot: readonly FootStep[];
  /** Where its upper left corner is at a second, in pixels of the film. */
  readonly place: (time: number) => readonly [left: number, top: number];
  /** The second at which it has gone. */
  readonly gone: number;
}

const BAR = 66;
const ROW = 44;
const AIR = 20;
const FOOT = 62;
const MORE = 48;
const CORNER = 32;
/** Seconds that the panel takes to come and to go. */
const COMES = 0.7;

const TINTS = { error: [1, 0.2, 0.13], good: [0.12, 0.95, 0.5] } as const;

function part(name: string, ...children: readonly (Node | string)[]): HTMLDivElement {
  const element = document.createElement("div");
  element.className = name;
  element.append(...children);
  return element;
}

/** A glass panel with one file in it, and a foot in which the check answers. */
export class Panel {
  readonly element: HTMLElement;
  readonly width: number;
  readonly height: number;
  readonly #plan: PanelPlan;
  readonly #words: readonly Words[];
  readonly #marks: readonly (readonly [FootStep, HTMLElement])[];
  readonly #washes: Readonly<Record<"error" | "good", HTMLElement>>;
  readonly #codeHeight: number;
  readonly #code: HTMLElement;

  constructor(plan: PanelPlan) {
    this.#plan = plan;
    const rows = Math.max(...plan.code.map(({ lines }) => lines.length));
    this.#codeHeight = BAR + 2 * AIR + rows * ROW;
    this.width = plan.width;
    this.height = this.#codeHeight + FOOT + MORE;
    const [code, numbers, says, more, count] = [
      part("code"),
      part("numbers"),
      part("says"),
      part("more"),
      part("count"),
    ];
    this.#code = code;
    const start = plan.code[0]?.at ?? 0;
    const most = Math.max(...plan.foot.map((step) => step.count?.length ?? 0));
    count.style.width = `${most}ch`;
    this.#words = [
      new Words(
        code,
        plan.code.map(({ at, lines }) => ({ at, lines: lines.map(paint) })),
      ),
      new Words(numbers, [
        { at: start, lines: Array.from({ length: rows }, (_, row) => plain(String(plan.first + row), "quiet")) },
      ]),
      new Words(
        says,
        plan.foot.map((step) => ({ at: step.at, lines: [plain(step.says, step.tone)] })),
      ),
      new Words(
        more,
        // The foot has to be open before the second line comes into it.
        plan.foot.map((step) => ({
          at: step.at + (step.more === undefined ? 0 : 0.28),
          lines: [plain(step.more ?? "", "text")],
        })),
      ),
      new Words(
        count,
        plan.foot.map((step) => ({ at: step.at, lines: [plain((step.count ?? "").padStart(most), step.tone)] })),
      ),
    ];
    this.#marks = plan.foot.flatMap((step): (readonly [FootStep, HTMLElement])[] => {
      if (step.tone !== "error" || step.about === undefined) {
        return [];
      }
      const [line, column, letters] = step.about;
      const mark = part("mark");
      mark.style.top = `calc(${line + 1} * var(--row) - 9px)`;
      mark.style.left = `${column}ch`;
      mark.style.width = `${letters}ch`;
      return [[step, mark]];
    });
    this.#washes = { error: part("wash error"), good: part("wash good") };
    const icon = part("icon", "TS");
    const foot = part("foot", this.#washes.error, this.#washes.good, says, count, more);
    foot.style.top = `${this.#codeHeight}px`;
    const body = part("body", numbers, code, part("marks", ...this.#marks.map(([, mark]) => mark)));
    this.element = part("overpaint-panel", part("bar", part("tab", icon, plan.name)), body, foot);
    this.element.style.width = `${this.width}px`;
    this.element.style.height = `${this.height}px`;
  }

  /** Writes the panel as it is at a second, and says where its glass is. */
  draw(time: number): Pane {
    const { code, foot, gone, place } = this.#plan;
    for (const words of this.#words) {
      words.draw(time);
    }
    const [now, before] = stepAt(foot, time);
    const [turned, open] = [time - (now?.at ?? 0), (step?: FootStep): number => (step?.more === undefined ? 0 : 1)];
    const opened = mix(open(before), open(now), arrive(share(turned, now?.more === undefined ? 0.22 : 0, 0.75)));
    for (const tone of ["error", "good"] as const) {
      const [was, is] = [before?.tone === tone ? 1 : 0, now?.tone === tone ? 1 : 0];
      // The colour comes in from the side where the answer starts.
      const wash = this.#washes[tone].style;
      wash.opacity = String(mix(was, is, is > was ? 1 : settle(share(turned, 0, 0.4))));
      wash.setProperty("--to", `${is > was ? mix(-30, 130, settle(share(turned, 0, 0.9))) : 130}%`);
    }
    for (const [step, mark] of this.#marks) {
      // It goes as soon as the code is changed, before the check has answered.
      const next = code.find(({ at }) => at > step.at)?.at ?? gone;
      mark.style.opacity = String(1 - share(time, next, 0.15));
      mark.style.clipPath = `inset(0 ${(100 * (1 - arrive(share(time, step.at, 0.5)))).toFixed(1)}% 0 0)`;
    }
    const start = (code[0]?.at ?? 0) - COMES * 0.7;
    const seen = settle(share(time, start, COMES)) * (1 - settle(share(time, gone - COMES, COMES)));
    const [left, top] = place(time);
    const height = this.#codeHeight + FOOT + MORE * opened;
    return {
      left,
      top: top + 26 * (1 - arrive(share(time, start, COMES * 1.4))),
      width: this.width,
      height,
      corner: CORNER,
      seen,
      waves: this.#waves(time, height),
    };
  }

  #waves(time: number, height: number): readonly Wave[] {
    const letter = this.#code.querySelector<HTMLElement>(".letter")?.getBoundingClientRect().width ?? 0;
    return this.#plan.foot
      .flatMap(({ at, tone, about }): readonly Wave[] => {
        if (tone === "quiet" || at > time) {
          return [];
        }
        const [line, column, letters] = about ?? [0, 0, 0];
        const x = this.#code.offsetLeft + (column + letters / 2) * letter;
        const y = BAR + AIR + (line + 0.5) * ROW;
        return [{ from: [x - this.width / 2, y - height / 2], since: time - at, tint: TINTS[tone] }];
      })
      .slice(-2);
  }
}
