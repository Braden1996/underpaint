import finished from "../assets/takes/west.webp?url";
import guides from "../assets/films/guides.mp4?url";
import { begin } from "../lib/begin.ts";
import { isStill, loadFilm, play, whenNear } from "../lib/films.ts";
import { loadPicture } from "../lib/pane.ts";
import { loadSweep, type Side } from "../line/sweep.ts";

/** The film holds four versions of the same seconds, one under the other, so that they never drift apart. */
const ROWS = 4;
/** The second at which everybody stands on their mark, which is the frame that was painted. */
const STANDS = 5.2;
/** How much of the way the line goes in a second. */
const PACE = 0.85;
/** How long each version stays until somebody takes the slider, in milliseconds. */
const STAYS = 3600;

interface Parts {
  readonly dial: HTMLElement;
  readonly pen: CanvasRenderingContext2D;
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
      notes[index]?.toggleAttribute("hidden", index !== chosen);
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

async function open(parts: Parts): Promise<void> {
  const { dial, pen } = parts;
  const video = document.createElement("video");
  video.muted = true;
  video.loop = true;
  video.playsInline = true;
  const [sweep, painted] = await Promise.all([loadSweep(), loadPicture(finished), loadFilm(video, guides)]);
  if (sweep === undefined) {
    return;
  }
  const sides: readonly Side[] = [
    ...Array.from({ length: ROWS }, (_, index): Side => ({ of: video, row: [index, ROWS] })),
    { of: painted },
  ];
  let now = 0;
  let last = 0;
  let isNear = false;
  let next = 0;
  let isHeld = isStill();
  const run = (time: number): void => {
    const passed = Math.min(0.05, (time - last) / 1000);
    last = time;
    const left = chosen.goal() - now;
    const way = Math.min(Math.abs(left), passed * PACE * Math.max(1, Math.abs(left)));
    now = isStill() ? chosen.goal() : now + Math.sign(left) * way;
    const before = Math.min(sides.length - 1, Math.floor(now));
    const [from, to] = [sides[before], sides[Math.min(sides.length - 1, before + 1)]];
    if (video.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA && from !== undefined && to !== undefined) {
      sweep.draw(pen, from, to, now - before);
    }
    next = isNear && (!isStill() || left !== 0) ? requestAnimationFrame(run) : 0;
  };
  const wake = (): void => {
    // One frame of it was painted, so the film waits there for as long as that picture is chosen.
    const isPainted = Math.round(chosen.goal()) === sides.length - 1;
    if (isPainted !== isHeld && !isStill()) {
      isHeld = isPainted;
      if (isPainted) {
        video.pause();
        video.currentTime = STANDS;
      }
    }
    if (isNear && !isHeld) {
      play(video);
    }
    if (isNear && next === 0) {
      last = performance.now();
      next = requestAnimationFrame(run);
    }
  };
  const chosen = choices(parts, wake);
  video.addEventListener("seeked", wake);
  video.currentTime = STANDS;
  whenNear(dial, (near) => {
    isNear = near;
    if (!near) {
      video.pause();
    }
    wake();
  });
}

/** A dial from the detailed picture to the blurred blobs, and to what comes back for them. */
export function startDial(): void {
  const dial = document.querySelector<HTMLElement>("[data-dial]");
  const range = dial?.querySelector("input") ?? null;
  const pen = dial?.querySelector("canvas")?.getContext("2d") ?? null;
  if (dial === null || range === null || pen === null) {
    return;
  }
  // The film is large, so it comes when the dial is near.
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(open({ dial, range, pen }));
      }
    },
    { rootMargin: "900px" },
  );
  watch.observe(dial);
}
