import { begin } from "../lib/begin.ts";

/** Lets the word and the crowd in when the end of the page is near, so that nobody waits for them at the start. */
export function startFooter(): void {
  const section = document.querySelector<HTMLElement>("[data-end]");
  const word = section?.querySelector<HTMLCanvasElement>("[data-word]") ?? null;
  const people = section?.querySelector<HTMLCanvasElement>("[data-people]") ?? null;
  const box = people?.parentElement ?? null;
  if (section === null || word === null || people === null || box === null) {
    return;
  }
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(
          import("./word.ts")
            .then(async ({ openWord }) => {
              await openWord(section, word);
            })
            .catch(reportError)
            .then(async () => {
              const { openCrowd } = await import("./crowd.ts");
              // Under the clay there is nobody to see yet.
              await openCrowd(people, box, () => section.style.getPropertyValue("--through") !== "0");
            }),
        );
      }
    },
    { rootMargin: "250%" },
  );
  watch.observe(section);
}
