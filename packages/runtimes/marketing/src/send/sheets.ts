import { isStill } from "../lib/films.ts";
import { onScroll, through } from "../lib/motion.ts";
import { poseAt } from "./pose.ts";

/** The part of the scroll that somebody who wants less movement sees: the open stack. */
const OPEN = 0.62;

/** The words above and below the stack need this many pixels, and the front sheet stands far taller than a flat one. */
const WORDS = 380;
const TALLER = 1.9;

/** Opens the stack of glass sheets as the page scrolls through it. */
export function startSheets(): void {
  const section = document.querySelector<HTMLElement>("[data-sheets]");
  const deck = section?.querySelector<HTMLElement>("[data-deck]") ?? null;
  if (section === null || deck === null) {
    return;
  }
  const sheets = [...deck.querySelectorAll<HTMLElement>("[data-sheet]")];
  const names = [...section.querySelectorAll<HTMLElement>("[data-name]")];
  const draw = (): void => {
    const small = Math.min(0.55, (innerHeight - WORDS) / (deck.clientHeight * TALLER));
    const { turn, tip, size, apart, dive, named } = poseAt(isStill() ? OPEN : through(section), Math.max(0.25, small));
    const gap = deck.clientWidth * apart;
    deck.style.transform = `scale(${size}) rotateX(${tip}deg) rotateY(${turn}deg)`;
    deck.style.setProperty("--gap", `${gap}px`);
    deck.style.setProperty("--open", String((apart / 0.62) * (1 - dive)));
    for (const [index, sheet] of sheets.entries()) {
      const isFilm = index === sheets.length - 1;
      const near = isFilm ? -gap * (1 - dive) : gap * (1 - index) + dive * deck.clientWidth * 0.9;
      sheet.style.transform = `translateZ(${near}px)`;
      sheet.style.opacity = isFilm ? "1" : String(1 - Math.min(1, dive * 1.6));
      sheet.toggleAttribute("data-past", index < named);
      sheet.toggleAttribute("data-lit", index === named || named === -1);
    }
    for (const [index, name] of names.entries()) {
      name.toggleAttribute("data-seen", index <= named && dive < 0.5);
      name.toggleAttribute("data-lit", index === named);
    }
    section.toggleAttribute("data-through", dive > 0.85);
  };
  onScroll(section, draw);
  new ResizeObserver(draw).observe(deck);
}
