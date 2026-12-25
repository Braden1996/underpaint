import { useEffect, useRef } from "react";

import type { View } from "./places.ts";
import { stepKey, stepShot } from "./steps.ts";
import type { Look } from "./machine.ts";
import { type Studio, useStudio } from "./studio.ts";

const FRAME = 1 / 24;

const goTo =
  (view: View) =>
  ({ send }: Studio): void => {
    send({ type: "view", view });
  };

const by =
  (frames: number) =>
  ({ player }: Studio): void => {
    player.seek(player.time + frames * FRAME);
  };

const LOOKS: Record<Look, Look> = { orbit: "ride", ride: "camera", camera: "orbit" };

/** Shows the tracks under this view, or puts them away. */
export const turnDock = ({ view, dock, show }: Studio): void => {
  if (view === "stage" || view === "board") show({ dock: { ...dock, [view]: !dock[view] } });
};

/** A key of the desk: what it is called where somebody looks for it, and what it does. */
interface Hotkey {
  key: string;
  shown: string;
  name: string;
  run: (studio: Studio) => void;
}

export const HOTKEYS: readonly Hotkey[] = [
  {
    key: " ",
    shown: "Space",
    name: "Play and pause",
    run: ({ player }) => {
      player.toggle();
    },
  },
  {
    key: "j",
    shown: "J",
    name: "Next shot",
    run: (studio) => {
      stepShot(studio, 1);
    },
  },
  {
    key: "k",
    shown: "K",
    name: "Shot before",
    run: (studio) => {
      stepShot(studio, -1);
    },
  },
  {
    key: "ArrowDown",
    shown: "↓",
    name: "Next key frame",
    run: (studio) => {
      stepKey(studio, 1);
    },
  },
  {
    key: "ArrowUp",
    shown: "↑",
    name: "Key frame before",
    run: (studio) => {
      stepKey(studio, -1);
    },
  },
  { key: "ArrowRight", shown: "→", name: "One picture on", run: by(1) },
  { key: "ArrowLeft", shown: "←", name: "One picture back", run: by(-1) },
  {
    key: "l",
    shown: "L",
    name: "Play round and round",
    run: ({ player }) => {
      player.repeat(!player.loop);
    },
  },
  {
    key: "w",
    shown: "W",
    name: "Watch the whole movie",
    run: ({ isCinema, send }) => {
      send({ type: isCinema ? "close" : "cinema" });
    },
  },
  {
    key: "c",
    shown: "C",
    name: "Orbit, behind the camera, camera",
    run: ({ look, show }) => {
      show({ look: LOOKS[look] });
    },
  },
  {
    key: "f",
    shown: "F",
    name: "Let the view follow again",
    run: ({ show }) => {
      show({ follows: true });
    },
  },
  {
    key: "v",
    shown: "V",
    name: "Second view",
    run: ({ second, show }) => {
      show({ second: { ...second, on: !second.on } });
    },
  },
  {
    key: "b",
    shown: "B",
    name: "Animatic or blobs",
    run: ({ dress, show }) => {
      show({ dress: dress === "guide" ? "animatic" : "guide" });
    },
  },
  {
    key: "m",
    shown: "M",
    name: "Sound",
    run: ({ loud, show }) => {
      show({ loud: !loud });
    },
  },
  { key: "t", shown: "T", name: "Tracks", run: turnDock },
  {
    key: "[",
    shown: "[",
    name: "Sidebar",
    run: ({ sidebar, show }) => {
      show({ sidebar: !sidebar });
    },
  },
  {
    key: "]",
    shown: "]",
    name: "Details",
    run: ({ rail, show }) => {
      show({ rail: !rail });
    },
  },
  { key: "1", shown: "1", name: "Stage", run: goTo("stage") },
  { key: "2", shown: "2", name: "Storyboard", run: goTo("board") },
  { key: "3", shown: "3", name: "Brief", run: goTo("brief") },
  { key: "4", shown: "4", name: "Library", run: goTo("library") },
  {
    key: "Escape",
    shown: "Esc",
    name: "One step out",
    run: ({ send }) => {
      send({ type: "out" });
    },
  },
];

/** On the whole screen there is only the film, so only its own keys do something. */
const FILM: ReadonlySet<string> = new Set([
  " ",
  "j",
  "k",
  "l",
  "m",
  "w",
  "ArrowUp",
  "ArrowDown",
  "ArrowLeft",
  "ArrowRight",
]);

/** Whether this key already means something where it was pressed. */
const isTaken = ({ target, key, defaultPrevented }: KeyboardEvent, isBehind: boolean): boolean => {
  if (defaultPrevented || !(target instanceof HTMLElement)) return defaultPrevented;
  // Escape closes the window in front, and the window sees to that.
  if (key === "Escape" && isBehind) return true;
  // The space bar plays, also after a press on a button. Enter presses a button again.
  return target.closest("input, [role=menu], [role=dialog]:not([data-window]), [role=separator]") !== null;
};

/** The keys of an editing desk. */
export const useHotkeys = (): void => {
  const studio = useStudio();
  const now = useRef(studio);
  useEffect(() => {
    now.current = studio;
  });
  useEffect(() => {
    const press = (event: KeyboardEvent): void => {
      const { current } = now;
      const search = !current.isCinema && (event.metaKey || event.ctrlKey) && event.key === "k";
      const found = HOTKEYS.find(({ key }) => key === event.key);
      if (search) current.send({ type: "find" });
      else if (
        event.metaKey ||
        event.ctrlKey ||
        event.altKey ||
        isTaken(event, current.windows.length > 0 || current.isCinema)
      )
        return;
      else if (current.isCinema && !FILM.has(event.key)) return;
      else if (found) found.run(current);
      else return;
      event.preventDefault();
    };
    addEventListener("keydown", press);
    return () => {
      removeEventListener("keydown", press);
    };
  }, []);
};
