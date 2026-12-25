import { begin } from "../lib/begin.ts";
import { whenNear } from "../lib/films.ts";
import { Reel } from "../lib/reel.ts";
import { Cut } from "../line/cut.ts";
import { openDesk } from "./desk.ts";

interface Take {
  readonly layer: HTMLElement;
  readonly button: HTMLElement;
  readonly reel: Reel;
}

/** The recordings follow each other until somebody picks one, or opens the desk itself. */
export function startScreening(): void {
  const box = document.querySelector<HTMLElement>("[data-screening]");
  const stage = box?.querySelector<HTMLElement>("[data-stage]") ?? null;
  const use = box?.querySelector<HTMLButtonElement>("[data-use]") ?? null;
  if (box === null || stage === null || use === null) {
    return;
  }
  const isTall = matchMedia("(max-width: 860px)").matches;
  const state = { isPicked: false, isNear: false, isLive: false };
  const takes = [...stage.querySelectorAll<HTMLElement>("[data-layer]")].flatMap((layer): Take[] => {
    const video = layer.querySelector("video");
    const button = box.querySelector<HTMLElement>(`[data-pick="${layer.dataset["layer"] ?? ""}"]`);
    if (video === null || button === null) {
      return [];
    }
    if (isTall) {
      video.dataset["film"] = video.dataset["tall"] ?? "";
    }
    const reel = new Reel(video, () => {
      if (cut?.goal === layer) {
        show(state.isPicked ? layer : following(layer));
      }
    });
    return [{ layer, button, reel }];
  });
  const [first] = takes;
  const cut = first === undefined ? undefined : new Cut(stage, first.layer);
  const following = (layer: HTMLElement): HTMLElement => {
    const at = takes.findIndex((take) => take.layer === layer);
    return takes[(at + 1) % takes.length]?.layer ?? layer;
  };
  const show = (layer: HTMLElement): void => {
    for (const take of takes) {
      take.button.setAttribute("aria-pressed", String(take.layer === layer));
    }
    if (state.isNear && !state.isLive) {
      begin(takes.find((take) => take.layer === layer)?.reel.start() ?? Promise.resolve());
    }
    if (cut !== undefined && cut.goal !== layer) {
      begin(
        cut.to(layer).then(() => {
          for (const take of takes) {
            if (take.layer !== cut.goal) {
              take.reel.rewind();
            }
          }
        }),
      );
    }
  };
  for (const { layer, button } of takes) {
    button.addEventListener("click", () => {
      state.isPicked = true;
      show(layer);
    });
  }
  whenNear(stage, (near) => {
    state.isNear = near;
    const reel = takes.find((take) => take.layer === cut?.goal)?.reel;
    if (!near || state.isLive) {
      reel?.pause();
      return;
    }
    begin(
      reel?.load().then(() => {
        if (state.isNear && !state.isLive) {
          reel.resume();
        }
      }) ?? Promise.resolve(),
    );
  });
  use.addEventListener(
    "click",
    () => {
      use.dataset["waits"] = "";
      use.textContent = "Setting the stage";
      begin(
        openDesk(stage, use.dataset["use"] ?? "").then(() => {
          state.isLive = true;
          for (const { reel } of takes) {
            reel.pause();
          }
          use.parentElement?.toggleAttribute("inert", true);
        }),
      );
    },
    { once: true },
  );
}
