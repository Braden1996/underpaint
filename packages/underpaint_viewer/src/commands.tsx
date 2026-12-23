import { Finder, type Found, Hotkey, Icon, Text } from "@underpaint/design";
import type { ReactElement } from "react";

import { named } from "./desk.ts";
import { describe, sceneMark } from "./marks.tsx";
import type { Place } from "./places.ts";
import { type Studio, useStudio } from "./studio.ts";
import { wear } from "./theme.ts";

const VIEWS = ["stage", "board", "shots", "brief"] as const;

const itemsOf = (studio: Studio): Found[] => {
  const { desk, people, scenes, open, show, load, through, finding } = studio;
  const pages = (group: string, places: readonly Place[]): Found[] =>
    places.map((place, at) => {
      const { name, icon, trail } = describe(studio, place);
      return {
        id: `${place.kind}-${at}`,
        group,
        label: name,
        lead: icon,
        trail: trail === undefined ? undefined : <Text look="time">{trail}</Text>,
        run: () => {
          open(place, finding);
        },
      };
    });
  return [
    ...pages(
      "Pages",
      VIEWS.map((kind) => ({ kind })),
    ),
    ...pages(
      "Shots",
      desk.shots.map(({ id }) => ({ kind: "shot", id })),
    ),
    ...pages(
      "Cast",
      people.map(({ id }) => ({ kind: "person", id })),
    ),
    ...pages(
      "Key frames",
      desk.keys.map((_, at) => ({ kind: "key", at })),
    ),
    ...pages(
      "Takes",
      desk.takes.map(({ name }) => ({ kind: "take", id: name })),
    ),
    ...scenes
      .filter((name) => name !== desk.script)
      .map((name) => ({
        id: `scene-${name}`,
        group: "Scenes",
        label: name,
        lead: sceneMark(name),
        run: () => {
          load(name);
        },
      })),
    {
      id: "camera",
      group: "Desk",
      label: through ? "Look round the stage" : "Look through the camera",
      lead: <Icon name="camera" />,
      trail: <Hotkey>C</Hotkey>,
      run: () => {
        show({ through: !through });
        open({ kind: "stage" });
      },
    },
    ...(["dark", "light"] as const).map((theme) => ({
      id: theme,
      group: "Desk",
      label: `${named(theme)} theme`,
      lead: <Icon name={theme === "dark" ? "moon" : "sun"} />,
      run: () => {
        wear(theme);
      },
    })),
  ];
};

/** Everything on the desk, by its name. */
export const Commands = (): ReactElement => {
  const studio = useStudio();
  const isOpen = studio.finding !== undefined;
  return (
    <Finder
      open={isOpen}
      onOpenChange={(next) => {
        studio.show({ finding: next ? "here" : undefined });
      }}
      hint={studio.finding === "tab" ? "Open in a new tab" : "Go to a shot, a person, a key frame"}
      items={isOpen ? itemsOf(studio) : []}
    />
  );
};
