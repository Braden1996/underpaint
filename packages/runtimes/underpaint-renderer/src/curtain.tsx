import { type ReactElement, useEffect, useState } from "react";

import { useReady } from "./outline.ts";
import { useTracks } from "./reels.ts";
import { useScene, useStudio } from "./studio.ts";
import { Waiting } from "./waiting.tsx";

/** Milliseconds after which the desk shows, whatever is still missing. */
const LONGEST = 4000;

/** Holds the outline over the desk until the stage has the scene that it begins with. So nobody sees another one first. */
export const Curtain = (): ReactElement | undefined => {
  const { view, reels } = useStudio();
  const tracks = useTracks(reels, useScene());
  const [open, raise] = useState(false);
  const ready = open || view !== "stage" || tracks !== undefined;
  useEffect(() => {
    const wait = setTimeout(() => {
      raise(true);
    }, LONGEST);
    return () => {
      clearTimeout(wait);
    };
  }, []);
  useEffect(() => {
    // Later scenes come and go without it.
    if (ready) raise(true);
  }, [ready]);
  useReady(ready);
  return ready ? undefined : <Waiting share={1}>Setting the stage</Waiting>;
};
