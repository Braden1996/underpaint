import { begin } from "../lib/begin.ts";
import { isStill, whenNear } from "../lib/films.ts";
import { Reel } from "../lib/reel.ts";
import { Cut } from "../line/cut.ts";

/** How long the film stands at the fault, and how long the repaired one stays after its end, in milliseconds. */
const HOLDS = 2300;
const STAYS = 1300;

/** One segment: it plays up to the fault, stops there, and the line of light brings the film without it. */
class Segment {
  readonly #row: HTMLElement;
  readonly #cut: Cut;
  readonly #layers: Readonly<Record<"broken" | "good", HTMLElement>>;
  readonly #broken: Reel;
  readonly #good: Reel;
  readonly #onEnd: () => void;
  #waits = 0;
  #isOpen = false;

  constructor(row: HTMLElement, onEnd: () => void) {
    const layer = (name: string): readonly [HTMLElement, HTMLVideoElement] => {
      const found = row.querySelector<HTMLElement>(`[data-layer="${name}"]`);
      const video = found?.querySelector("video") ?? null;
      if (found === null || video === null) {
        throw new Error(`A fault has no film of ${name}`);
      }
      return [found, video];
    };
    const [[broken, brokenFilm], [good, goodFilm]] = [layer("broken"), layer("good")];
    this.#row = row;
    this.#onEnd = onEnd;
    this.#layers = { broken, good };
    this.#cut = new Cut(broken.parentElement ?? row, broken);
    this.#broken = new Reel(brokenFilm, () => {
      this.#hold();
    });
    this.#good = new Reel(goodFilm, () => {
      this.#waits = window.setTimeout(this.#onEnd, STAYS);
    });
  }

  load(): void {
    begin(Promise.all([this.#broken.load(), this.#good.load()]));
  }

  open(): void {
    this.#isOpen = true;
    clearTimeout(this.#waits);
    this.#row.toggleAttribute("data-open", true);
    this.#row.querySelector("button")?.setAttribute("aria-expanded", "true");
    this.#row.toggleAttribute("data-good", false);
    this.#row.toggleAttribute("data-held", false);
    if (isStill()) {
      // Without the film, the picture says what is wrong, and then the one without the fault takes its place.
      begin(this.#cut.to(this.#layers.broken));
      this.#hold();
    } else if (this.#cut.goal === this.#layers.broken) {
      begin(this.#broken.start());
    } else {
      this.#broken.rewind();
      begin(
        this.#cut.to(this.#layers.broken).then(async () => {
          this.#good.rewind();
          await (this.#isOpen ? this.#broken.start() : undefined);
        }),
      );
    }
  }

  shut(): void {
    this.#isOpen = false;
    clearTimeout(this.#waits);
    for (const name of ["data-open", "data-held", "data-good"]) {
      this.#row.toggleAttribute(name, false);
    }
    this.#row.querySelector("button")?.setAttribute("aria-expanded", "false");
    this.#broken.pause();
    this.#good.pause();
  }

  /** Stops while nobody looks, and goes on afterwards. */
  see(isSeen: boolean): void {
    if (this.#isOpen) {
      const reel = this.#cut.goal === this.#layers.good ? this.#good : this.#broken;
      if (isSeen) {
        reel.resume();
      } else {
        reel.pause();
      }
    }
  }

  #hold(): void {
    if (!this.#isOpen) {
      return;
    }
    this.#row.toggleAttribute("data-held", true);
    this.#waits = window.setTimeout(() => {
      this.#row.toggleAttribute("data-held", false);
      this.#row.toggleAttribute("data-good", true);
      begin(this.#good.start());
      begin(this.#cut.to(this.#layers.good));
    }, HOLDS);
  }
}

/** Goes through the faults of a broken scene, each with its repair, until somebody opens one. */
export function startChecks(): void {
  const box = document.querySelector<HTMLElement>("[data-checks]");
  if (box === null) {
    return;
  }
  let shown = 0;
  let isTaken = isStill();
  let isStarted = false;
  const show = (index: number): void => {
    segments[shown]?.shut();
    shown = index;
    segments[shown]?.open();
    segments[(index + 1) % segments.length]?.load();
  };
  const rows = [...box.querySelectorAll<HTMLElement>("[data-fault]")];
  const segments = rows.map(
    (row, index) =>
      new Segment(row, () => {
        if (!isTaken && shown === index) {
          show((index + 1) % rows.length);
        }
      }),
  );
  const take = (index: number): void => {
    isTaken = true;
    show(index);
  };
  for (const [index, row] of rows.entries()) {
    row.querySelector("button")?.addEventListener("click", () => {
      take(index);
    });
  }
  whenNear(box, (near) => {
    if (near && !isStarted) {
      segments[0]?.load();
    }
  });
  new IntersectionObserver(
    ([entry]) => {
      const isSeen = entry?.isIntersecting === true;
      if (isSeen && !isStarted) {
        isStarted = true;
        show(0);
      } else if (isStarted) {
        segments[shown]?.see(isSeen);
      }
    },
    { threshold: 0.5 },
  ).observe(box);
}
