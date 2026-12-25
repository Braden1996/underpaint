import { isStill, whenNear } from "../lib/films.ts";
import { showReel } from "../why/reel.ts";

const SVG = "http://www.w3.org/2000/svg";
/** How long the old picture blurs before the new one is there, in milliseconds. */
const BLURS = 220;

/** Draws a line from each thing that goes in to the film that comes out. */
function wire(rig: HTMLElement, wires: SVGSVGElement, screen: HTMLElement): void {
  const box = rig.getBoundingClientRect();
  const to = screen.getBoundingClientRect();
  const [endX, endY] = [to.left - box.left, to.top + to.height / 2 - box.top];
  const lines = [...rig.querySelectorAll("[data-in]")].flatMap((card) => {
    const from = card.getBoundingClientRect();
    const [x, y] = [from.right - box.left, from.top + from.height / 2 - box.top];
    const bend = (endX - x) * 0.55;
    return ["line", "run"].map((kind) => {
      const path = document.createElementNS(SVG, "path");
      path.setAttribute("class", kind);
      path.setAttribute("pathLength", "400");
      path.setAttribute("d", `M${x} ${y}C${x + bend} ${y} ${endX - bend} ${endY} ${endX} ${endY}`);
      return path;
    });
  });
  wires.replaceChildren(...lines);
}

/** Joins the three things that go to the model with the film that comes back, for whichever film is chosen. */
export function startRig(): void {
  const rig = document.querySelector<HTMLElement>("[data-rig]");
  const wires = rig?.querySelector<SVGSVGElement>("svg[data-wires]") ?? null;
  const screen = rig?.querySelector<HTMLElement>("[data-screen]") ?? null;
  const context = rig?.querySelector("canvas")?.getContext("2d") ?? null;
  if (rig === null || wires === null || screen === null || context === null) {
    return;
  }
  const buttons = [...rig.querySelectorAll<HTMLButtonElement>("[data-choose]")];
  const parts = [...rig.querySelectorAll<HTMLElement>("[data-of]")];
  for (const button of buttons) {
    button.addEventListener("click", () => {
      for (const other of buttons) {
        other.setAttribute("aria-pressed", String(other === button));
      }
      screen.dataset["swaps"] = "";
      setTimeout(
        () => {
          for (const part of parts) {
            part.hidden = part.dataset["of"] !== button.dataset["choose"];
          }
          delete screen.dataset["swaps"];
        },
        isStill() ? 0 : BLURS,
      );
    });
  }
  whenNear(rig, (near) => {
    showReel(near, drawGuide);
  });
  function drawGuide(paint: Parameters<Parameters<typeof showReel>[1]>[0]): void {
    if (context !== null) {
      paint("blurred", context);
    }
  }
  new ResizeObserver(() => {
    wire(rig, wires, screen);
  }).observe(rig);
}
