import { Avatar, FileIcon, Finder, type Found, Hotkey, Icon, Text } from "@underpaint/design";
import type { ReactElement } from "react";

import { clock, named } from "./desk.ts";
import { type Studio, useStudio } from "./studio.ts";
import { wear } from "./theme.ts";

const itemsOf = ({ desk, people, scenes, go, show, load, through }: Studio): Found[] => [
  ...desk.shots.map((shot) => ({
    id: `shot-${shot.id}`,
    group: "Shots",
    label: named(shot.id),
    lead: <Icon name="camera" />,
    trail: <Text look="time">{clock(shot.start)}</Text>,
    run: () => {
      go(shot.start, { kind: "shot", id: shot.id });
    },
  })),
  ...people.map((person) => ({
    id: `person-${person.id}`,
    group: "Cast",
    label: person.name,
    lead: <Avatar {...person} width={16} />,
    run: () => {
      show({ choice: { kind: "person", id: person.id } });
    },
  })),
  ...desk.keys.map((key, at) => ({
    id: `key-${at}`,
    group: "Key frames",
    label: key.why,
    lead: <Icon name="diamond" />,
    trail: <Text look="time">{clock(key.film)}</Text>,
    run: () => {
      go(key.film, { kind: "key", at });
    },
  })),
  ...desk.takes.map((take) => ({
    id: `take-${take.name}`,
    group: "Takes",
    label: take.name,
    lead: <Icon name="take" />,
    run: () => {
      show({ view: "stage", take: take.name, through: true });
    },
  })),
  ...scenes
    .filter((name) => name !== desk.script)
    .map((name) => ({
      id: `scene-${name}`,
      group: "Scenes",
      label: name,
      lead: <FileIcon name={name} />,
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
      show({ view: "stage", through: !through });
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

/** Everything on the desk, by its name. */
export const Commands = (): ReactElement => {
  const studio = useStudio();
  return (
    <Finder
      open={studio.finding}
      onOpenChange={(finding) => {
        studio.show({ finding });
      }}
      hint="Go to a shot, a person, a key frame"
      items={studio.finding ? itemsOf(studio) : []}
    />
  );
};
