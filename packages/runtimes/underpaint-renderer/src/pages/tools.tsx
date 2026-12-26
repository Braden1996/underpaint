import { IconButton, type Segment, Segments } from "@underpaint/design";
import type { ReactElement } from "react";

import type { Dress } from "@underpaint/block-in-stage/scene.ts";
import type { Look } from "../machine.ts";
import { useStudio } from "../studio.ts";

const LOOKS: readonly Segment<Look>[] = [
  { value: "orbit", name: "Orbit", icon: "stage", tip: "Walk round the stage" },
  { value: "ride", name: "Ride", icon: "ride", tip: "Go along behind the film camera" },
  { value: "camera", name: "Camera", icon: "camera", tip: "What the film sees" },
];

const DRESSES: readonly Segment<Dress>[] = [
  {
    value: "animatic",
    name: "Animatic",
    icon: "person",
    tip: "The film for people: everybody as they are, with sound",
  },
  { value: "guide", name: "Blobs", icon: "blob", tip: "The guide for the video model: one solid for each person" },
];

/** Whether people are shown as they are, or as the solids that a video model gets. */
export const DressTool = (): ReactElement => {
  const { dress, show } = useStudio();
  return (
    <Segments
      label="Which film"
      of={DRESSES}
      value={dress}
      hotkey="B"
      onChange={(next) => {
        show({ dress: next });
      }}
    />
  );
};

/** How the stage is seen. These stand over every picture of it, on the desk and in every window, and mean the same there. */
export const ViewTools = (): ReactElement => {
  const { look, second, captions, show } = useStudio();
  return (
    <>
      <Segments
        label="View"
        of={LOOKS}
        value={look}
        hotkey="C"
        onChange={(next) => {
          show({ look: next, follows: true });
        }}
      />
      <DressTool />
      <IconButton
        icon="caption"
        label={captions ? "Hide the captions" : "Show the captions"}
        pressed={captions}
        onClick={() => {
          show({ captions: !captions });
        }}
      />
      <IconButton
        icon="float"
        label={second.on ? "Hide the second view" : "Show the second view"}
        hotkey="V"
        pressed={second.on}
        onClick={() => {
          show({ second: { ...second, on: !second.on } });
        }}
      />
    </>
  );
};
