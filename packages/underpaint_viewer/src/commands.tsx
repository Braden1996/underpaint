import { Finder, type Found, Hotkey, Icon, Text } from "@underpaint/design";
import type { ReactElement } from "react";

import { named } from "./desk.ts";
import { describe } from "./marks.tsx";
import type { Place } from "./places.ts";
import { reach, type Studio, useStudio } from "./studio.ts";
import { wear } from "./theme.ts";

const VIEWS = ["stage", "board", "brief"] as const;

const itemsOf = (studio: Studio): Found[] => {
  const { movie, open, show, through, dress, finding } = studio;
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
          // A shot plays at once. Whoever wants its page asks for a tab.
          if (finding === "here" && (place.kind === "shot" || place.kind === "scene" || place.kind === "key")) {
            reach(studio, place);
          } else open(place, finding);
        },
      };
    });
  const shots = movie.scenes.flatMap(({ script, shots: all }) =>
    all.map(({ id }) => ({ kind: "shot", scene: script, id }) as const),
  );
  const takes = movie.scenes.flatMap(({ script, takes: all }) =>
    all.map(({ name }) => ({ kind: "take", scene: script, id: name }) as const),
  );
  return [
    ...pages(
      "Pages",
      VIEWS.map((kind) => ({ kind })),
    ),
    ...pages(
      "Scenes",
      movie.scenes.map(({ script }) => ({ kind: "scene", scene: script })),
    ),
    ...pages("Shots", shots),
    ...pages(
      "Cast",
      movie.cast.map(({ id }) => ({ kind: "person", id })),
    ),
    ...pages(
      "Props",
      [...movie.props, ...movie.dressing].map(({ id }) => ({ kind: "prop", id })),
    ),
    ...pages(
      "Key frames",
      movie.frames.map(({ scene, at }) => ({ kind: "key", scene: scene.script, at })),
    ),
    ...pages("Takes", takes),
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
    {
      id: "dress",
      group: "Desk",
      label: dress === "guide" ? "Show the animatic" : "Show the guide for the video model",
      lead: <Icon name="blob" />,
      trail: <Hotkey>B</Hotkey>,
      run: () => {
        show({ dress: dress === "guide" ? "animatic" : "guide" });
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
      hint={studio.finding === "tab" ? "Open in a new tab" : "Go to a scene, a shot, a person, a prop"}
      items={isOpen ? itemsOf(studio) : []}
    />
  );
};
