import { isStill } from "../lib/films.ts";
import { onScroll, through } from "../lib/motion.ts";
import { clamp, smooth } from "../lib/share.ts";

/** Where in the time of one fault the repair starts, and how long it takes. */
const REPAIRS = 0.5;
const TAKES = 0.26;

/** Goes through the faults as the page scrolls. */
export function startTour(): void {
  const tour = document.querySelector<HTMLElement>("[data-tour]");
  const beam = tour?.querySelector<HTMLElement>("[data-beam]") ?? null;
  if (tour === null || beam === null) {
    return;
  }
  const faults = [...tour.querySelectorAll<HTMLElement>("[data-fault]")];
  const ticks = [...tour.querySelectorAll<HTMLElement>("[data-tick]")];
  const severities = faults.map((fault) => fault.querySelector("[data-state]")?.textContent ?? "");
  let shown = -1;

  const open = (chosen: number): void => {
    shown = chosen;
    for (const [index, fault] of faults.entries()) {
      fault.hidden = index !== chosen;
      fault.toggleAttribute("data-hit", index === chosen);
    }
  };
  const draw = (): void => {
    const place = through(tour) * faults.length;
    const chosen = Math.min(faults.length - 1, Math.floor(place));
    const share = clamp(place - chosen);
    if (chosen !== shown) {
      open(chosen);
    }
    const isLate = share > REPAIRS + TAKES / 2;
    const wipe = isStill() ? Number(isLate) : smooth(clamp((share - REPAIRS) / TAKES));
    const fault = faults[chosen];
    const wrong = fault?.querySelector<HTMLElement>("[data-wrong]");
    const state = fault?.querySelector("[data-state]");
    if (wrong !== null && wrong !== undefined) {
      wrong.style.clipPath = `inset(0 0 0 ${100 * wipe}%)`;
    }
    if (state !== null && state !== undefined) {
      state.textContent = isLate ? "Repaired" : (severities[chosen] ?? "");
    }
    fault?.toggleAttribute("data-repaired", isLate);
    fault?.querySelector("[data-before]")?.toggleAttribute("hidden", isLate);
    fault?.querySelector("[data-after]")?.toggleAttribute("hidden", !isLate);
    beam.style.left = `${100 * wipe}%`;
    beam.style.opacity = wipe > 0 && wipe < 1 ? "1" : "0";
    for (const [index, tick] of ticks.entries()) {
      const done = index < chosen ? 1 : clamp(share / (REPAIRS + TAKES));
      tick.style.setProperty("--done", index > chosen ? "0%" : `${100 * done}%`);
      tick.toggleAttribute("data-repaired", index < chosen || (index === chosen && isLate));
    }
  };
  onScroll(tour, draw);
}
