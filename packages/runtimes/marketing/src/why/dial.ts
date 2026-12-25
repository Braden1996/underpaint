import guides from "../assets/films/guides.mp4?url";
import { begin } from "../lib/begin.ts";
import { isStill, loadFilm, play, whenNear } from "../lib/films.ts";
import { loadWobble, passed } from "../line/edge.ts";
import { Light } from "../line/light.ts";
import { frontAt } from "../line/line.ts";

/** The film holds four versions of the same seconds, one under the other, so that they never drift apart. */
const ROWS = 4;
/** How long the film rests at its end, where everybody stands on their mark as in the painted frame, in milliseconds. */
const RESTS = 1800;
/** How much of the way the line goes in a second. */
const PACE = 0.85;
/** How long each version stays until somebody takes the slider, in milliseconds. */
const STAYS = 3600;

interface Parts {
  readonly dial: HTMLElement;
  /** What holds the versions. */
  readonly box: HTMLElement;
  readonly range: HTMLInputElement;
}

/** The buttons, the slider and the words say the same version. `onChoose` hears of every one that somebody or the clock picks. */
function choices({ dial, range }: Parts, onChoose: () => void): { readonly goal: () => number } {
  const stops = [...dial.querySelectorAll<HTMLButtonElement>("[data-stop]")];
  const notes = [...dial.querySelectorAll<HTMLElement>("[data-note]")];
  let goal = 0;
  let isTaken = isStill();
  let isSeen = false;
  const go = (to: number): void => {
    goal = to;
    range.value = String(to);
    const chosen = Math.round(goal);
    for (const [index, stop] of stops.entries()) {
      stop.setAttribute("aria-pressed", String(index === chosen));
      if (index === chosen) {
        notes[index]?.removeAttribute("aria-hidden");
      } else {
        notes[index]?.setAttribute("aria-hidden", "true");
      }
    }
    range.setAttribute("aria-valuetext", stops[chosen]?.textContent.trim() ?? "");
    onChoose();
  };
  const take = (to: number): void => {
    isTaken = true;
    go(to);
  };
  for (const [index, stop] of stops.entries()) {
    stop.addEventListener("click", () => {
      take(index);
    });
  }
  range.addEventListener("input", () => {
    take(Number(range.value));
  });
  range.addEventListener("change", () => {
    go(Math.round(goal));
  });
  // It tells the story once by itself, from the detailed picture to the finished one.
  const tell = (): void => {
    if (!isTaken && isSeen && goal < stops.length - 1) {
      go(goal + 1);
    }
    if (!isTaken && goal < stops.length - 1) {
      setTimeout(tell, STAYS);
    }
  };
  let isTold = false;
  new IntersectionObserver(
    ([entry]) => {
      isSeen = entry?.isIntersecting === true;
      if (isSeen && !isTold) {
        isTold = true;
        setTimeout(tell, STAYS);
      }
    },
    { threshold: 0.7 },
  ).observe(range);
  return { goal: () => goal };
}

/** One version of the shot: the picture of its first frame, and over it what the film shows now. */
interface Version {
  readonly layer: HTMLElement;
  readonly pen: CanvasRenderingContext2D | undefined;
}

/** Copies the film into the versions that show. Nothing is copied before the browser has a frame to copy. */
class Strip {
  readonly #video: HTMLVideoElement;
  readonly #versions: readonly Version[];
  readonly #waits: () => boolean;
  #isNear = false;
  #hasFrame = false;
  #rests = 0;

  constructor(video: HTMLVideoElement, versions: readonly Version[], waits: () => boolean) {
    this.#video = video;
    this.#versions = versions;
    this.#waits = waits;
    video.addEventListener("ended", () => {
      this.#rests = window.setTimeout(() => {
        this.again();
      }, RESTS);
    });
    video.requestVideoFrameCallback(this.#frame);
  }

  readonly #frame = (): void => {
    this.#hasFrame = true;
    this.copy();
    this.#video.requestVideoFrameCallback(this.#frame);
  };

  copy(): void {
    if (!this.#hasFrame) {
      return;
    }
    const [wide, high] = [this.#video.videoWidth, this.#video.videoHeight / ROWS];
    for (const [row, { layer, pen }] of this.#versions.entries()) {
      if (pen !== undefined && (layer.dataset["shown"] === "" || layer.dataset["next"] === "")) {
        const { canvas } = pen;
        pen.drawImage(this.#video, 0, row * high, wide, high, 0, 0, canvas.width, canvas.height);
        canvas.dataset["seen"] = "";
      }
    }
  }

  /** Plays again from the start, but not while the painted frame is chosen, which is the last one. */
  again(): void {
    if (this.#isNear && this.#video.ended && !this.#waits()) {
      this.#video.currentTime = 0;
      play(this.#video);
    }
  }

  see(isNear: boolean): void {
    this.#isNear = isNear;
    clearTimeout(this.#rests);
    if (!isNear) {
      this.#video.pause();
    } else if (this.#video.ended) {
      this.again();
    } else {
      play(this.#video);
    }
  }
}

async function open({ dial, box, range }: Parts): Promise<void> {
  const versions = [...box.querySelectorAll<HTMLElement>("[data-layer]")].map((layer): Version => ({
    layer,
    pen: layer.querySelector("canvas")?.getContext("2d") ?? undefined,
  }));
  const light = Light.over(box);
  const video = document.createElement("video");
  video.muted = true;
  video.playsInline = true;
  const [wobble] = await Promise.all([loadWobble(), light?.load()]);
  const last = versions.length - 1;
  let now = 0;
  let before = 0;
  let next = 0;

  /** Lays the versions on each side of the line over each other. */
  const lay = (share: number, time: number): void => {
    for (const [index, { layer }] of versions.entries()) {
      layer.toggleAttribute("data-shown", index === before);
      const isNext = index === before + 1 && share > 0;
      layer.toggleAttribute("data-next", isNext);
      layer.style.clipPath = isNext ? passed(wobble, frontAt(share), time) : "";
    }
    light?.draw(share, time);
  };
  let then = 0;
  const run = (time: number): void => {
    const gone = Math.min(0.05, (time - then) / 1000);
    then = time;
    const left = chosen.goal() - now;
    const way = Math.min(Math.abs(left), gone * PACE * Math.max(1, Math.abs(left)));
    now = isStill() ? chosen.goal() : now + Math.sign(left) * way;
    const at = Math.min(last, Math.floor(now));
    const isOther = at !== before;
    before = at;
    lay(now - before, (time / 1000) % 1000);
    if (isOther) {
      strip.copy();
    }
    // The line keeps moving while it stands in the picture.
    next = now !== chosen.goal() || now !== before ? requestAnimationFrame(run) : 0;
  };
  const wake = (): void => {
    if (next === 0) {
      then = performance.now();
      next = requestAnimationFrame(run);
    }
    strip.again();
  };
  const strip = new Strip(video, versions, () => Math.round(now) === last);
  const chosen = choices({ dial, box, range }, wake);
  if (!isStill()) {
    await loadFilm(video, guides);
    whenNear(dial, (near) => {
      strip.see(near);
    });
  }
}

/** A dial from the detailed picture to the blurred blobs, and to what comes back for them. */
export function startDial(): void {
  const dial = document.querySelector<HTMLElement>("[data-dial]");
  const range = dial?.querySelector("input") ?? null;
  const box = dial?.querySelector<HTMLElement>("[data-versions]") ?? null;
  if (dial === null || range === null || box === null) {
    return;
  }
  // The film is large, so it comes when the dial is near.
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(open({ dial, range, box }));
      }
    },
    { rootMargin: "900px" },
  );
  watch.observe(dial);
}
