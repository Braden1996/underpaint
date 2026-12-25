import { useEffect } from "react";

import type { Place } from "./places.ts";
import { reach, type Studio, useStudio } from "./studio.ts";

/** Milliseconds between the two presses of a double press, and pixels between them. */
const SOON = 420;
const NEAR = 8;

/** The last press on a scene or a shot. */
interface Press {
  place: Extract<Place, { kind: "scene" | "shot" }>;
  at: number;
  x: number;
  y: number;
}

const last: { press: Press | undefined } = { press: undefined };

type Event = NonNullable<Parameters<typeof reach>[2]> & { clientX: number; clientY: number; timeStamp: number };

/**
 * A press on a shot or a scene. The first one goes to the stage at once, which may take away what was pressed. So nobody
 * waits to see whether a second one comes, and `useTwice` hears that wherever it lands.
 */
export const press = (studio: Pick<Studio, "send">, place: Place, event: Event): void => {
  reach(studio, place, event);
  last.press =
    place.kind === "scene" || place.kind === "shot"
      ? { place, at: event.timeStamp, x: event.clientX, y: event.clientY }
      : undefined;
};

/** Opens the window of a shot or a scene that is pressed twice. */
export const useTwice = (): void => {
  const { send } = useStudio();
  useEffect(() => {
    const hear = (event: MouseEvent): void => {
      const { press: first } = last;
      last.press = undefined;
      if (!first || event.button !== 0) return;
      const isSame = Math.hypot(event.clientX - first.x, event.clientY - first.y) < NEAR;
      if (!isSame || event.timeStamp - first.at > SOON) return;
      event.stopPropagation();
      event.preventDefault();
      send({ type: "open", place: first.place });
    };
    addEventListener("click", hear, { capture: true });
    return () => {
      removeEventListener("click", hear, { capture: true });
    };
  }, [send]);
};
