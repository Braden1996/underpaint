import { isStill, whenNear } from "../lib/films.ts";
import { onLook } from "../lib/look.ts";
import { showReel, type Version } from "./reel.ts";

/** How much of the way the wipe goes in each frame. */
const PACE = 0.09;
/** How long the version with arms stays before the arms go, in milliseconds. */
const WAITS = 3200;
const VERSIONS: readonly Version[] = ["detailed", "arms", "blobs", "blurred"];
const BLOBS = 2;

/** A dial from the detailed picture to the blurred blobs. The first time that somebody sees it, it takes the arms away by itself. */
export function startDial(): void {
  const dial = document.querySelector<HTMLElement>("[data-dial]");
  const canvas = dial?.querySelector("canvas") ?? null;
  const range = dial?.querySelector("input") ?? null;
  const edge = dial?.querySelector<HTMLElement>("[data-edge]") ?? null;
  const context = canvas?.getContext("2d") ?? null;
  if (dial === null || canvas === null || range === null || edge === null || context === null) {
    return;
  }
  const stops = [...dial.querySelectorAll<HTMLButtonElement>("[data-stop]")];
  const notes = [...dial.querySelectorAll<HTMLElement>("[data-note]")];
  let goal = Number(range.value);
  let now = goal;
  let isUsed = false;

  const say = (): void => {
    const chosen = Math.round(goal);
    for (const [index, stop] of stops.entries()) {
      stop.setAttribute("aria-pressed", String(index === chosen));
      notes[index]?.toggleAttribute("hidden", index !== chosen);
    }
    range.setAttribute("aria-valuetext", stops[chosen]?.textContent.trim() ?? "");
  };
  const go = (to: number): void => {
    goal = to;
    range.value = String(to);
    say();
  };
  const choose = (to: number): void => {
    isUsed = true;
    go(to);
  };
  for (const [index, stop] of stops.entries()) {
    stop.addEventListener("click", () => {
      choose(index);
    });
  }
  // Somebody who moves the slider of the whole page means this picture as well.
  onLook((look, isTaken) => {
    const to = look < 0.5 ? BLOBS : 0;
    if (isTaken && (look === 0 || look === 1) && to !== goal) {
      choose(to);
    }
  });
  range.addEventListener("input", () => {
    isUsed = true;
    goal = Number(range.value);
    say();
  });
  range.addEventListener("change", () => {
    go(Math.round(goal));
  });

  const draw: Parameters<typeof showReel>[1] = (paint) => {
    now = isStill() || Math.abs(goal - now) < 0.002 ? goal : now + (goal - now) * PACE;
    const before = Math.min(VERSIONS.length - 1, Math.floor(now));
    const share = now - before;
    paint(VERSIONS[before] ?? "blobs", context);
    const next = VERSIONS[before + 1];
    const from = canvas.width * (1 - share);
    if (share > 0 && next !== undefined) {
      context.save();
      context.beginPath();
      context.rect(from, 0, canvas.width, canvas.height);
      context.clip();
      paint(next, context);
      context.restore();
    }
    edge.style.left = `${100 * (1 - share)}%`;
    edge.style.opacity = share > 0 ? "1" : "0";
  };
  whenNear(dial, (near) => {
    showReel(near, draw);
  });
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        setTimeout(() => {
          if (!isUsed) {
            go(BLOBS);
          }
        }, WAITS);
      }
    },
    { threshold: 0.7 },
  );
  watch.observe(canvas);
  say();
}
