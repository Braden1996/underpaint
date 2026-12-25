import { isStill } from "../lib/films.ts";
import { lookNow, onLook, setLook } from "../lib/look.ts";

/** How much of the way the slider goes in each frame. */
const PACE = 0.085;
/** How much of the first screen has gone when the slider becomes the list of the parts. */
const INSIDE = 0.75;

/** Joins the slider to the pictures of the page. Until somebody takes it, and again after `release`, it goes by itself to what a part of the page is about. */
function startSlider(slider: HTMLElement): () => void {
  const range = slider.querySelector("input");
  const ends = [...slider.querySelectorAll<HTMLButtonElement>("[data-to]")];
  if (range === null) {
    throw new Error("The header has no slider");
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
  return () => {
    isTaken = false;
  };
}

/** Marks the part that somebody is at, and runs the drop of light to it. */
function startParts(nav: HTMLElement): () => void {
  const mark = nav.querySelector<HTMLElement>("[data-mark]");
  const links = [...nav.querySelectorAll("a")];
  const begun = new Set<string>();
  let at = links[0];
  const show = (): void => {
    for (const link of links) {
      if (link === at) {
        link.setAttribute("aria-current", "true");
      } else {
        link.removeAttribute("aria-current");
      }
    }
    if (mark !== null && at !== undefined) {
      mark.style.width = `${at.offsetWidth}px`;
      mark.style.translate = `${at.offsetLeft}px 0`;
      nav.scrollTo({
        left: at.offsetLeft - (nav.clientWidth - at.offsetWidth) / 2,
        behavior: isStill() ? "auto" : "smooth",
      });
    }
  };
  const watch = new IntersectionObserver(
    (parts) => {
      for (const { target, isIntersecting } of parts) {
        begun[isIntersecting ? "add" : "delete"](`#${target.id}`);
      }
      at = links.findLast(({ hash }) => begun.has(hash)) ?? links[0];
      show();
    },
    // A part counts from when it reaches the middle and for as long as it is above, so a jump to the foot of the page counts too.
    { rootMargin: "1000000px 0px -45%" },
  );
  for (const { hash } of links) {
    const part = document.querySelector(hash);
    if (part !== null) {
      watch.observe(part);
    }
  }
  return show;
}

/** Joins the header to the page. In the opening it holds the slider, and further down the list of the parts. */
export function startHeader(): void {
  const middle = document.querySelector<HTMLElement>("[data-middle]");
  const slider = middle?.querySelector<HTMLElement>("[data-slider]") ?? null;
  const nav = middle?.querySelector<HTMLElement>("[data-parts]") ?? null;
  if (middle === null || slider === null || nav === null) {
    return;
  }
  const release = startSlider(slider);
  const show = startParts(nav);
  let isInside: boolean | undefined;
  const fit = (): void => {
    // A narrow screen gives the middle all the room there is.
    const isNarrow = matchMedia("(max-width: 640px)").matches;
    middle.style.width = isNarrow ? "" : `${isInside === true ? nav.scrollWidth : slider.offsetWidth}px`;
    show();
  };
  const turn = (): void => {
    const next = scrollY > innerHeight * INSIDE;
    if (next !== isInside) {
      isInside = next;
      middle.toggleAttribute("data-inside", next);
      if (next) {
        release();
      }
      fit();
    }
  };
  addEventListener("scroll", turn, { passive: true });
  addEventListener("resize", fit);
  document.fonts.addEventListener("loadingdone", fit);
  turn();
}
