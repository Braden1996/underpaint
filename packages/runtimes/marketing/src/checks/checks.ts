import { begin } from "../lib/begin.ts";
import { isStill, whenNear } from "../lib/films.ts";
import { loadPicture } from "../lib/pane.ts";
import { Turning } from "../line/turning.ts";

/** How long a fault stays before the line repairs it, and how long the repaired frame stays, in milliseconds. */
const BROKEN = 2600;
const GOOD = 3000;

async function open(box: HTMLElement): Promise<void> {
  const canvas = box.querySelector("canvas");
  const rows = [...box.querySelectorAll<HTMLElement>("[data-fault]")];
  const marks = [...box.querySelectorAll<SVGElement>("[data-mark-of]")];
  if (canvas === null) {
    return;
  }
  const pairs = await Promise.all(
    rows.map(async ({ dataset }) => {
      const pair = await Promise.all([loadPicture(dataset["broken"] ?? ""), loadPicture(dataset["repaired"] ?? "")]);
      return pair;
    }),
  );
  const [first] = pairs;
  const turning = first === undefined ? undefined : await Turning.open(canvas, { of: first[0] });
  if (turning === undefined) {
    return;
  }
  let shown = 0;
  let isGood = false;
  let isTaken = isStill();
  let isNear = false;
  let waits = 0;
  const show = (index: number, good: boolean): void => {
    const pair = pairs[index];
    if (pair === undefined) {
      return;
    }
    [shown, isGood] = [index, good];
    turning.to({ of: pair[good ? 1 : 0] });
    for (const [at, row] of rows.entries()) {
      row.toggleAttribute("data-open", at === index);
      row.toggleAttribute("data-good", at === index && good);
      row.querySelector("button")?.setAttribute("aria-expanded", String(at === index));
      marks[at]?.toggleAttribute("data-on", at === index && !good);
    }
    plan();
  };
  /** The fault, its repair, and then the next one. A fault that somebody picked stays, and only repairs itself. */
  function plan(): void {
    clearTimeout(waits);
    if (!isNear || (isTaken && isGood)) {
      return;
    }
    waits = window.setTimeout(
      () => {
        if (isGood) {
          show((shown + 1) % rows.length, false);
        } else {
          show(shown, true);
        }
      },
      isGood ? GOOD : BROKEN,
    );
  }
  const take = (index: number): void => {
    isTaken = true;
    show(index, index === shown && !isGood);
  };
  for (const [index, row] of rows.entries()) {
    row.querySelector("button")?.addEventListener("click", () => {
      take(index);
    });
  }
  whenNear(canvas, (near) => {
    isNear = near;
    plan();
  });
  marks[0]?.toggleAttribute("data-on", true);
}

/** Goes through the faults of a broken scene, each with its repair. */
export function startChecks(): void {
  const box = document.querySelector<HTMLElement>("[data-checks]");
  if (box === null) {
    return;
  }
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(open(box));
      }
    },
    { rootMargin: "500px" },
  );
  watch.observe(box);
}
