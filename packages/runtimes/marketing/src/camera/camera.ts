import { begin } from "../lib/begin.ts";
import { Monitor } from "./monitor.ts";

async function open(box: HTMLElement, canvas: HTMLCanvasElement): Promise<void> {
  const setups = [...box.querySelectorAll<HTMLButtonElement>("[data-setup]")];
  const reports = [...box.querySelectorAll<HTMLElement>("[data-report]")];
  let shown = 0;
  let isTaken = false;
  const show = (index: number): void => {
    shown = index;
    for (const [at, setup] of setups.entries()) {
      setup.setAttribute("aria-pressed", String(at === index));
      reports[at]?.toggleAttribute("hidden", at !== index);
    }
    monitor?.to(index);
  };
  // It goes from one set-up to the next until somebody picks one, which then plays again and again.
  const monitor = await Monitor.open(canvas, () => {
    show(isTaken ? shown : (shown + 1) % setups.length);
  });
  const take = (index: number): void => {
    isTaken = true;
    show(index);
  };
  for (const [index, setup] of setups.entries()) {
    setup.addEventListener("click", () => {
      take(index);
    });
  }
  show(0);
}

/** Lets a visitor choose which camera films the scene. */
export function startCameras(): void {
  const box = document.querySelector<HTMLElement>("[data-cameras]");
  const canvas = box?.querySelector("canvas") ?? null;
  if (box === null || canvas === null) {
    return;
  }
  const watch = new IntersectionObserver(
    ([entry]) => {
      if (entry?.isIntersecting === true) {
        watch.disconnect();
        begin(open(box, canvas));
      }
    },
    { rootMargin: "700px" },
  );
  watch.observe(box);
}
