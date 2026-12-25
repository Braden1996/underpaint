import { isStill } from "../lib/films.ts";
import { lookNow, onLook, setLook } from "../lib/look.ts";

/** How much of the way the slider goes in each frame. */
const PACE = 0.085;
/** How far somebody scrolls before the links go away or come back, in pixels. */
const STEP = 6;

/** Joins the slider to the pictures of the page. Until somebody takes it, it goes by itself to what a part of the page is about. */
function startSlider(slider: HTMLElement): void {
  const range = slider.querySelector("input");
  const ends = [...slider.querySelectorAll<HTMLButtonElement>("[data-to]")];
  if (range === null) {
    return;
  }
  let goal: number | undefined;
  let isTaken = false;
  const glide = (): void => {
    if (goal === undefined) {
      return;
    }
    const now = lookNow();
    const isThere = isStill() || Math.abs(goal - now) < 0.003;
    setLook(isThere ? goal : now + (goal - now) * PACE, isTaken);
    if (isThere) {
      goal = undefined;
    } else {
      requestAnimationFrame(glide);
    }
  };
  const go = (to: number): void => {
    const isAway = goal === undefined;
    goal = to;
    if (isAway) {
      glide();
    }
  };
  onLook((look) => {
    range.value = String(look);
    range.setAttribute("aria-valuetext", `${Math.round(look * 100)}% detailed`);
    for (const end of ends) {
      end.toggleAttribute("data-on", Math.abs(Number(end.dataset["to"]) - look) < 0.5);
    }
  });
  range.addEventListener("input", () => {
    isTaken = true;
    goal = undefined;
    setLook(Number(range.value), true);
  });
  slider.addEventListener("click", ({ target }) => {
    const to = target instanceof HTMLButtonElement ? target.dataset["to"] : undefined;
    if (to !== undefined) {
      isTaken = true;
      go(Number(to));
    }
  });
  const watch = new IntersectionObserver(
    (parts) => {
      const part = parts.find(({ isIntersecting }) => isIntersecting)?.target;
      if (!isTaken && part instanceof HTMLElement) {
        go(Number(part.dataset["look"]));
      }
    },
    { rootMargin: "-45% 0px" },
  );
  for (const part of document.querySelectorAll("[data-look]")) {
    watch.observe(part);
  }
  setLook(0, false);
}

export function startHeader(): void {
  const header = document.querySelector<HTMLElement>("[data-header]");
  const slider = header?.querySelector<HTMLElement>("[data-slider]") ?? null;
  if (header === null || slider === null) {
    return;
  }
  startSlider(slider);
  let last = scrollY;
  addEventListener(
    "scroll",
    () => {
      if (Math.abs(scrollY - last) > STEP) {
        header.toggleAttribute("data-reads", scrollY > last && scrollY > innerHeight / 2);
        last = scrollY;
      }
    },
    { passive: true },
  );
}
