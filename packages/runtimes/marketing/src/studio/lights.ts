import { begin } from "../lib/begin.ts";
import { whenNear } from "../lib/films.ts";
import { loadPicture } from "../lib/pane.ts";
import { Turning } from "../line/turning.ts";

async function open(box: HTMLElement): Promise<void> {
  const canvas = box.querySelector("canvas");
  const buttons = [...box.querySelectorAll<HTMLButtonElement>("[data-light]")];
  if (canvas === null) {
    return;
  }
  const pictures = await Promise.all(
    buttons.map(async ({ dataset }) => {
      const picture = await loadPicture(dataset["light"] ?? "");
      return picture;
    }),
  );
  const [first] = pictures;
  const turning = first === undefined ? undefined : await Turning.open(canvas, { of: first });
  if (turning === undefined) {
    return;
  }
  for (const [index, button] of buttons.entries()) {
    button.addEventListener("click", () => {
      const picture = pictures[index];
      if (picture !== undefined && button.getAttribute("aria-pressed") !== "true") {
        turning.to({ of: picture });
      }
      for (const other of buttons) {
        other.setAttribute("aria-pressed", String(other === button));
      }
    });
  }
}

/** Lets a visitor change the light of a scene. The pictures come when somebody is near. */
export function startLights(): void {
  const box = document.querySelector<HTMLElement>("[data-lights]");
  if (box !== null) {
    let isOpen = false;
    whenNear(box, (near) => {
      if (near && !isOpen) {
        isOpen = true;
        begin(open(box));
      }
    });
  }
}
