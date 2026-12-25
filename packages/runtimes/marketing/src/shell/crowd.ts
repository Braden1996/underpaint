import { begin } from "../lib/begin.ts";

/** Lets the crowd in when the end of the page is near, so that nobody waits for it at the start. */
export function startCrowd(): void {
  const box = document.querySelector<HTMLElement>("[data-crowd]");
  const canvas = box?.querySelector("canvas") ?? null;
  if (box === null || canvas === null) {
    return;
  }
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(
          import("../stage/crowd.ts").then(({ openCrowd }) => {
            openCrowd(canvas, box);
          }),
        );
      }
    },
    { rootMargin: "900px" },
  );
  watch.observe(box);
}
