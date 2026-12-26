import crossing from "../data/crossing.json?url";
import { begin } from "../lib/begin.ts";
import { isStill } from "../lib/films.ts";
import { typeset } from "../lib/typeset.ts";
import { changeCode, movePill } from "./change.ts";
import type { Crossing, Walk } from "./walk.ts";

interface Written extends Crossing {
  /** What the check says for each lane that the slider stops at. */
  readonly lanes: readonly {
    readonly lane: number;
    readonly found: readonly {
      readonly rule: string;
      readonly at: number;
      readonly message: string;
      readonly fix: string;
    }[];
  }[];
}

/** Where the two buttons put her: through the box, and round it. */
const BROKEN = 0;
const GOOD = 1.4;
/** How long she takes to go from one lane to another, in milliseconds. */
const MOVES = 700;

function need<Kind extends Element>(root: ParentNode, selector: string, kind: new () => Kind): Kind {
  const found = root.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new TypeError(`The editor has no ${selector}`);
  }
  return found;
}

/** The file is a part of this build, so this only tells it from some other file. */
const isWritten = (value: unknown): value is Written =>
  typeof value === "object" && value !== null && "set" in value && "moments" in value && "lanes" in value;

/** Answers with what opens a file by its place among the tabs. */
function startTabs(editor: HTMLElement): (index: number) => void {
  const pill = need(editor, "[data-pill]", HTMLElement);
  const tabs = [...editor.querySelectorAll<HTMLButtonElement>("[data-tab]")];
  const codes = [...editor.querySelectorAll<HTMLElement>("[data-code]")];
  let current = 0;
  const show = (index: number): void => {
    const [from, to, tab] = [codes[current], codes[index], tabs[index]];
    if (index === current || from === undefined || to === undefined || tab === undefined) {
      return;
    }
    current = index;
    for (const other of tabs) {
      other.setAttribute("aria-pressed", String(other === tab));
    }
    delete from.dataset["open"];
    to.dataset["open"] = "";
    movePill(pill, tab);
    changeCode(from, to);
  };
  for (const [index, tab] of tabs.entries()) {
    tab.addEventListener("click", () => {
      show(index);
    });
  }
  return show;
}

/** Joins the slider, the number in the code, the walk and what the check says. */
function startLane(editor: HTMLElement, written: Written, walk: Walk, onUse: () => void): void {
  const range = need(editor, "[data-lane]", HTMLInputElement);
  const value = need(editor, "[data-value]", HTMLElement);
  const said = need(editor, "[data-said]", HTMLElement);
  const fix = need(editor, "[data-fix]", HTMLElement);
  const count = need(editor, "[data-count]", HTMLElement);
  const swap = need(editor, "[data-swap]", HTMLButtonElement);
  let isBroken: boolean | undefined;
  let frame = 0;

  const show = (): void => {
    const lane = Number(range.value);
    const [found] = written.lanes.find((one) => Math.abs(one.lane - lane) < 0.05)?.found ?? [];
    value.textContent = String(lane);
    range.setAttribute("aria-valuetext", `${lane} metres`);
    walk.put(lane, found?.at);
    if (isBroken === (found !== undefined)) {
      return;
    }
    isBroken = found !== undefined;
    editor.toggleAttribute("data-broken", isBroken);
    count.textContent = isBroken ? "1 error" : "0 errors";
    said.textContent =
      found === undefined
        ? "Ruth has a clear walk to her mark."
        : `${typeset(found.message)}, ${found.at.toFixed(1)} s in.`;
    fix.textContent = found === undefined ? "Every shot in the scene is good to film." : `${typeset(found.fix)}.`;
    swap.textContent = isBroken ? "Repair it" : "Break it";
  };
  const goTo = (lane: number): void => {
    cancelAnimationFrame(frame);
    const [from, start] = [Number(range.value), performance.now()];
    const step = (now: number): void => {
      const share = isStill() ? 1 : Math.min(1, Math.max(0, (now - start) / MOVES));
      const eased = 1 - (1 - share) ** 3;
      range.value = String(from + (lane - from) * eased);
      show();
      if (share < 1) {
        frame = requestAnimationFrame(step);
      }
    };
    step(start);
  };
  range.addEventListener("input", () => {
    cancelAnimationFrame(frame);
    onUse();
    show();
  });
  swap.addEventListener("click", () => {
    onUse();
    goTo(isBroken === true ? GOOD : BROKEN);
  });
  range.disabled = false;
  swap.disabled = false;
  show();
}

async function open(editor: HTMLElement, showFile: (index: number) => void): Promise<void> {
  const [answer, { Walk: Walking }] = await Promise.all([fetch(crossing), import("./walk.ts")]);
  if (!answer.ok) {
    throw new Error(`${crossing} answered ${answer.status}`);
  }
  const written: unknown = await answer.json();
  if (!isWritten(written)) {
    throw new Error(`${crossing} is not what scripts/crossing.sh writes`);
  }
  const stage = need(editor, "[data-stage]", HTMLElement);
  const walk = new Walking(need(stage, "canvas", HTMLCanvasElement), written, (isStopped) => {
    stage.toggleAttribute("data-hit", isStopped);
  });
  startLane(editor, written, walk, () => {
    // The number that changes is in the first file.
    showFile(0);
  });
  await walk.warm();
  stage.dataset["ready"] = "";
}

/** The tabs work at once. The set, and what draws it, come when somebody is near. */
export function startEditor(): void {
  const editor = document.querySelector<HTMLElement>("[data-editor]");
  if (editor === null) {
    return;
  }
  const showFile = startTabs(editor);
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(open(editor, showFile));
      }
    },
    { rootMargin: "700px" },
  );
  watch.observe(editor);
}
