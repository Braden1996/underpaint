/** Whether the visitor asked their computer for less movement. */
export const isStill = (): boolean => matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Loads a film whole and plays it from memory, because Safari plays and jumps only where a server can send a part of a file. */
export async function loadFilm(video: HTMLVideoElement, address: string): Promise<void> {
  const answer = await fetch(address);
  if (!answer.ok) {
    throw new Error(`${address} answered ${answer.status}`);
  }
  video.src = URL.createObjectURL(await answer.blob());
}

/** Plays a film. A browser may refuse, for example to save power, and then it stays on its first picture. */
export function play(video: HTMLVideoElement): void {
  video.play().catch(() => {
    video.pause();
  });
}

/** Calls back whenever a part of the page comes near the screen or leaves it. */
export function whenNear(element: Element, call: (near: boolean) => void): void {
  new IntersectionObserver(
    ([entry]) => {
      call(entry?.isIntersecting ?? false);
    },
    { rootMargin: "200px" },
  ).observe(element);
}

/** Makes a button say what pressing it does. */
export function sayState(button: HTMLButtonElement, playing: boolean): void {
  button.dataset["playing"] = String(playing);
  button.setAttribute("aria-label", playing ? "Pause the film" : "Play the film");
}
