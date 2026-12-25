import { Button, Mark, Menu } from "@underpaint/design";
import { type ReactElement, type ReactNode, useSyncExternalStore } from "react";

import { copy } from "./copy.tsx";
import { clock } from "./desk.ts";
import { sceneOf } from "./find.ts";
import { HOTKEYS } from "./hotkeys.ts";
import type { Place, Playable, Windowed } from "./places.ts";
import { type Studio, useStudio } from "./studio.ts";
import { wear, worn } from "./theme.ts";
import { begin } from "./begin.ts";

/** What an agent needs to find this in the scripts. */
const nameOf = ({ movie }: Studio, place: Place): string => {
  if (place.kind === "person" || place.kind === "prop") {
    const all = place.kind === "person" ? movie.cast : [...movie.props, ...movie.dressing];
    const scripts = all.find(({ id }) => id === place.id)?.scenes.map(({ script }) => script) ?? [];
    return `${place.kind} ${place.id}, in ${scripts.join(", ")}`;
  }
  if (place.kind === "entry") return `${place.id}, in the library of the movie`;
  if (!("scene" in place)) return movie.title;
  const scene = sceneOf(movie, place.scene);
  if (place.kind === "key") {
    const key = scene?.keys.at(place.at);
    return key && scene
      ? `${scene.script}, shot ${key.shot}, key frame at ${clock(key.film - scene.start)}: ${key.why}`
      : place.scene;
  }
  return "id" in place ? `${place.scene}, ${place.kind} ${place.id}` : place.scene;
};

/** A key frame has no window of its own. Its shot has. */
const shotAround = ({ movie }: Studio, { scene, at }: Extract<Playable, { kind: "key" }>): Windowed => ({
  kind: "shot",
  scene,
  id: sceneOf(movie, scene)?.keys.at(at)?.shot ?? "",
});

/** Everything that can be done with anything that has a window, behind the other button of the mouse. */
export const About = ({ place, children }: { place: Playable | Windowed; children: ReactElement }): ReactElement => {
  const studio = useStudio();
  const film = place.kind === "key" ? shotAround(studio, place) : place;
  return (
    <Menu.Context
      menu={
        <>
          {place.kind === "shot" || place.kind === "scene" || place.kind === "key" ? (
            <Menu.Item
              icon="stage"
              onClick={() => {
                studio.send({ type: "go", place });
              }}
            >
              Go to it on the stage
            </Menu.Item>
          ) : undefined}
          <Menu.Item
            icon="fit"
            hotkey="⌘ Click"
            onClick={() => {
              studio.send({ type: "open", place: film });
            }}
          >
            Open it in a window
          </Menu.Item>
          <Menu.Separator />
          <Menu.Item
            icon="copy"
            onClick={() => {
              begin(copy(nameOf(studio, place)));
            }}
          >
            Copy name for an agent
          </Menu.Item>
        </>
      }
    >
      {children}
    </Menu.Context>
  );
};

const watchTheme = (tell: () => void): (() => void) => {
  const look = new MutationObserver(tell);
  look.observe(document.documentElement, { attributeFilter: ["class"] });
  return () => {
    look.disconnect();
  };
};

/** The movie, and the desk itself. */
export const MovieMenu = (): ReactElement => {
  const studio = useStudio();
  const theme = useSyncExternalStore(watchTheme, worn);
  return (
    <Menu.Root>
      <Menu.Trigger
        render={
          <Button look="plain" icon={<Mark size={16} />} opens>
            <Strong>{studio.movie.title}</Strong>
          </Button>
        }
      />
      <Menu.Content>
        <Menu.Item
          icon="brief"
          onClick={() => {
            studio.send({ type: "view", view: "brief" });
          }}
        >
          Open the brief
        </Menu.Item>
        <Menu.Item
          icon="copy"
          onClick={() => {
            begin(copy(studio.brief()));
          }}
        >
          Copy the brief
        </Menu.Item>
        <Menu.Separator />
        <Menu.Sub icon="theme" label="Theme">
          <Menu.Choices
            value={theme}
            onChange={(next) => {
              wear(next === "light" ? "light" : "dark");
            }}
          >
            <Menu.Choice value="dark" icon="moon">
              Dark
            </Menu.Choice>
            <Menu.Choice value="light" icon="sun">
              Light
            </Menu.Choice>
          </Menu.Choices>
        </Menu.Sub>
        <Menu.Sub icon="keyboard" label="Keys">
          {HOTKEYS.map(({ key, shown, name, run }) => (
            <Menu.Item
              key={key}
              hotkey={shown}
              onClick={() => {
                run(studio);
              }}
            >
              {name}
            </Menu.Item>
          ))}
        </Menu.Sub>
      </Menu.Content>
    </Menu.Root>
  );
};

const Strong = ({ children }: { children: ReactNode }): ReactElement => <strong>{children}</strong>;
