import { begin } from "../lib/begin.ts";
import { isStill, loadFilm, play, sayState, whenNear } from "../lib/films.ts";

function start(loop: HTMLElement): void {
  const video = loop.querySelector("video");
  const toggle = loop.querySelector<HTMLButtonElement>("[data-toggle]");
  const address = video?.dataset["src"];
  if (video === null || toggle === null || address === undefined) {
    return;
  }
  let wanted = !isStill();
  let loaded: Promise<void> | undefined;
  const run = async (): Promise<void> => {
    loaded ??= loadFilm(video, address);
    await loaded;
    if (wanted) {
      play(video);
    }
  };
  for (const event of ["play", "pause"]) {
    video.addEventListener(event, () => {
      sayState(toggle, !video.paused);
    });
  }
  toggle.addEventListener("click", () => {
    wanted = video.paused;
    if (wanted) {
      begin(run());
    } else {
      video.pause();
    }
  });
  whenNear(loop, (near) => {
    if (!near) {
      video.pause();
    } else if (wanted) {
      begin(run());
    }
  });
}

/** Every film of the page plays while it is near the screen. */
export function startLoops(): void {
  for (const loop of document.querySelectorAll<HTMLElement>("[data-loop]")) {
    start(loop);
  }
}
