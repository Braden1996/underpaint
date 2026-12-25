import { begin } from "../lib/begin.ts";
import { isStill, whenNear } from "../lib/films.ts";
import { Reel } from "../lib/reel.ts";
import { Cut } from "../line/cut.ts";

/** Which of some buttons is on. */
function press(buttons: Iterable<Element>, chosen: Element | undefined): void {
  for (const button of buttons) {
    button.setAttribute("aria-pressed", String(button === chosen));
  }
}

/** Fills the bars that the film has played, and lets somebody hear it. */
function startSound(layer: HTMLElement, listen: HTMLButtonElement): { readonly mute: () => void } {
  const video = layer.querySelector("video");
  const bars = [...layer.querySelectorAll(".wave rect")];
  const say = (isLoud: boolean): void => {
    listen.setAttribute("aria-pressed", String(isLoud));
    listen.textContent = isLoud ? "Mute" : "Listen";
    if (video !== null) {
      video.muted = !isLoud;
    }
  };
  listen.addEventListener("click", () => {
    say(video?.muted === true);
  });
  video?.addEventListener("timeupdate", () => {
    const played = (video.currentTime / video.duration) * bars.length;
    for (const [index, bar] of bars.entries()) {
      bar.toggleAttribute("data-on", index < played);
    }
  });
  return {
    mute: () => {
      say(false);
    },
  };
}

/** One screen for every department: a tab changes what works on the street, and its buttons change how. */
export function startStudio(): void {
  const box = document.querySelector<HTMLElement>("[data-studio]");
  const stage = box?.querySelector<HTMLElement>("[data-stage]") ?? null;
  const layers = new Map(
    [...(stage?.querySelectorAll<HTMLElement>("[data-layer]") ?? [])].map((layer) => [layer.dataset["layer"], layer]),
  );
  const [first] = layers.values();
  const listen = box?.querySelector<HTMLButtonElement>("[data-listen]") ?? null;
  const heard = layers.get("sound-0");
  if (box === null || stage === null || first === undefined || listen === null || heard === undefined) {
    return;
  }
  const cut = new Cut(stage, first);
  const sound = startSound(heard, listen);
  const tabs = [...box.querySelectorAll<HTMLElement>("[data-department]")];
  const desks = [...box.querySelectorAll<HTMLElement>("[data-desk]")];
  const takes = [...box.querySelectorAll<HTMLElement>("[data-take]")];
  const cameras = takes.filter(({ dataset }) => dataset["take"]?.startsWith("camera") === true);
  const state = { isTaken: isStill(), isNear: false };

  const reels = new Map<HTMLElement, Reel>();
  for (const layer of layers.values()) {
    const video = layer.querySelector("video");
    if (video !== null) {
      reels.set(
        layer,
        new Reel(video, () => {
          if (cut.goal === layer) {
            next();
          }
        }),
      );
    }
  }

  const show = (id: string): void => {
    const [layer, last] = [layers.get(id), cut.goal];
    if (layer === undefined) {
      return;
    }
    const button = takes.find(({ dataset }) => dataset["take"] === id);
    if (button !== undefined) {
      press(button.parentElement?.children ?? [], button);
    }
    if (layer !== heard) {
      sound.mute();
    }
    if (state.isNear) {
      begin(reels.get(layer)?.start() ?? Promise.resolve());
    }
    if (layer !== last) {
      begin(
        cut.to(layer).then(() => {
          for (const [other, reel] of reels) {
            if (other !== cut.goal) {
              reel.rewind();
            }
          }
        }),
      );
    }
  };
  // The cameras follow each other until somebody picks one, which then plays again and again.
  const next = (): void => {
    const at = cameras.findIndex(({ dataset }) => layers.get(dataset["take"]) === cut.goal);
    const following = cameras[state.isTaken ? at : (at + 1) % cameras.length];
    if (at !== -1 && following !== undefined) {
      show(following.dataset["take"] ?? "");
    }
  };

  for (const take of takes) {
    take.addEventListener("click", () => {
      state.isTaken = true;
      show(take.dataset["take"] ?? "");
    });
  }
  for (const tab of tabs) {
    tab.addEventListener("click", () => {
      state.isTaken = true;
      const id = tab.dataset["department"] ?? "";
      press(tabs, tab);
      for (const desk of desks) {
        desk.inert = desk.dataset["desk"] !== id;
      }
      const chosen = desks
        .find((desk) => desk.dataset["desk"] === id)
        ?.querySelector<HTMLElement>('[data-take][aria-pressed="true"]');
      show(chosen?.dataset["take"] ?? `${id}-0`);
    });
  }
  whenNear(stage, (near) => {
    state.isNear = near;
    const reel = reels.get(cut.goal);
    if (near) {
      begin(
        reel?.load().then(() => {
          if (state.isNear) {
            reel.resume();
          }
        }) ?? Promise.resolve(),
      );
    } else {
      sound.mute();
      reel?.pause();
    }
  });
}
