import { Finder, type Found, Hotkey, Icon, Text } from "@underpaint/design";
import type { ReactElement } from "react";

import { named } from "./desk.ts";
import { describe } from "./marks.tsx";
import { type Place, VIEWS } from "./places.ts";
import { reach, type Studio, useStudio } from "./studio.ts";
import { wear } from "./theme.ts";

const itemsOf = (studio: Studio): Found[] => {
  const { movie, show, dress } = studio;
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
          reach(studio, place);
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
      "Views",
      VIEWS.flatMap((kind) => (kind === "problems" ? [] : [{ kind }])),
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
      "Library",
      (movie.library?.items ?? []).flatMap(({ id, known }) => (known ? [{ kind: "entry", id }] : [])),
    ),
    ...pages(
      "Key frames",
      movie.frames.map(({ scene, at }) => ({ kind: "key", scene: scene.script, at })),
    ),
    ...pages("Takes", takes),
    {
      id: "cinema",
      group: "Desk",
      label: "Watch the whole movie",
      lead: <Icon name="play" />,
      trail: <Hotkey>W</Hotkey>,
      run: () => {
        studio.send({ type: "cinema" });
      },
    },
    ...(
      [
        ["orbit", "Walk round the stage", "stage"],
        ["ride", "Go along behind the camera", "ride"],
        ["camera", "Look through the camera", "camera"],
      ] as const
    ).map(([look, label, icon]) => ({
      id: look,
      group: "Desk",
      label,
      lead: <Icon name={icon} />,
      run: () => {
        show({ look });
        if (studio.windows.length === 0) studio.send({ type: "view", view: "stage" });
      },
    })),
    {
      id: "dress",
      group: "Desk",
      label: dress === "guide" ? "Show the animatic" : "Show the blobs for the video model",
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
  const isOpen = studio.finding;
  return (
    <Finder
      open={isOpen}
      onOpenChange={(next) => {
        studio.send({ type: next ? "find" : "found" });
      }}
      hint="Go to a scene, a shot, a person, a prop"
      items={isOpen ? itemsOf(studio) : []}
    />
  );
};
