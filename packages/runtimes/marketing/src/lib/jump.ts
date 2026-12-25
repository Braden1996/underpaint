import { isStill } from "./films.ts";

const GOES = 130;
const COMES = 380;

/** Goes to a part of the page without running past everything in between: the page fades, and is there. */
export function jumpTo(id: string): void {
  const to = document.querySelector<HTMLElement>(`#${CSS.escape(id)}`);
  const page = document.querySelector<HTMLElement>("main");
  if (to === null || page === null) {
    return;
  }
  const arrive = (): void => {
    history.pushState(null, "", `#${id}`);
    to.scrollIntoView({ behavior: "instant" });
    // Whoever uses the keyboard goes on from there.
    to.tabIndex = -1;
    to.focus({ preventScroll: true });
  };
  if (isStill()) {
    arrive();
    return;
  }
  const away = page.animate({ opacity: [1, 0] }, { duration: GOES, easing: "ease-in", fill: "forwards" });
  // By the clock, because the end of an animation waits for the next frame, and a busy page takes its time over that.
  setTimeout(() => {
    arrive();
    away.cancel();
    page.animate({ opacity: [0, 1] }, { duration: COMES, easing: "ease-out" });
  }, GOES);
}

/** Where a link leads. Whoever is at the top already gets the part that comes after it. */
const aimOf = ({ hash }: HTMLAnchorElement): string =>
  hash === "#top" && scrollY < innerHeight / 2 ? "why" : hash.slice(1);

/** Makes every link to a part of this page go there in that way. */
export function startJumps(): void {
  document.addEventListener("click", (event) => {
    const link = event.target instanceof Element ? event.target.closest<HTMLAnchorElement>('a[href^="#"]') : null;
    const isPlain = event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey;
    if (link !== null && isPlain && link.hash.length > 1 && !link.classList.contains("skip")) {
      event.preventDefault();
      jumpTo(aimOf(link));
    }
  });
}
