import { begin } from "../lib/begin.ts";

/** Loads the stage after the words are there. A browser without WebGL keeps the still picture behind them. */
export function startHero(): void {
  const hero = document.querySelector<HTMLElement>("[data-hero]");
  if (hero !== null) {
    begin(
      import("./hero.ts").then(({ openHero }) => {
        openHero(hero);
        hero.dataset["ready"] = "";
      }),
    );
  }
}
