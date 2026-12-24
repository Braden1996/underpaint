import { Button, Mark, Menu } from "@underpaint/design";
import { type ReactElement, type ReactNode, useSyncExternalStore } from "react";

import { copy } from "./copy.tsx";
import { clock } from "./desk.ts";
import { sceneOf } from "./find.ts";
import type { Place } from "./places.ts";
import { secondOf } from "./seconds.ts";
import { reach, type Studio, turn, turnDock, useStudio } from "./studio.ts";
import { wear, worn } from "./theme.ts";

/** What an agent needs to find this in the scripts. */
const nameOf = ({ movie }: Studio, place: Place): string => {
  if (place.kind === "person" || place.kind === "prop") {
    const all = place.kind === "person" ? movie.cast : [...movie.props, ...movie.dressing];
    const scripts = all.find(({ id }) => id === place.id)?.scenes.map(({ script }) => script) ?? [];
    return `${place.kind} ${place.id}, in ${scripts.join(", ")}`;
  }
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

/** Everything that can be done with anything that has a page, behind the other button of the mouse. */
export const About = ({ place, children }: { place: Place; children: ReactElement }): ReactElement => {
  const studio = useStudio();
  const second = secondOf(studio.movie, place, -1);
  const watch = (through: boolean) => () => {
    if (second === undefined) return;
    studio.watch(second);
    studio.show({ through, ...(place.kind === "shot" || place.kind === "scene" ? { scope: place.kind } : {}) });
  };
  return (
    <Menu.Context
      menu={
        <>
          {place.kind === "shot" || place.kind === "scene" || place.kind === "key" ? (
            <Menu.Item
              icon="play"
              onClick={() => {
                reach({ ...studio, place: { kind: "stage" } }, place);
              }}
            >
              Watch
            </Menu.Item>
          ) : undefined}
          <Menu.Item
            icon="forward"
            onClick={() => {
              studio.open(place);
            }}
          >
            Open the page
          </Menu.Item>
          <Menu.Item
            icon="plus"
            hotkey="⌘ Click"
            onClick={() => {
              studio.open(place, "tab");
            }}
          >
            Open in a new tab
          </Menu.Item>
          {second === undefined ? undefined : (
            <Menu.Sub icon="stage" label="See on the stage">
              <Menu.Item icon="stage" onClick={watch(false)}>
                From anywhere
              </Menu.Item>
              <Menu.Item icon="camera" onClick={watch(true)}>
                Through the camera
              </Menu.Item>
            </Menu.Sub>
          )}
          <Menu.Separator />
          <Menu.Item
            icon="copy"
            onClick={() => {
              void copy(nameOf(studio, place));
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
            studio.open({ kind: "brief" });
          }}
        >
          Open the brief
        </Menu.Item>
        <Menu.Item
          icon="copy"
          onClick={() => {
            void copy(studio.brief());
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
          {KEYS.map(([keys, name, run]) => (
            <Menu.Item
              key={keys}
              hotkey={keys}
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

/** The keys of the desk, for who looks for them. */
const KEYS: readonly (readonly [string, string, (studio: Studio) => void])[] = [
  ["Space", "Play and pause", ({ player }) => player.toggle()],
  ["→", "One picture on", ({ player, seek }) => seek(player.time + 1 / 24)],
  ["←", "One picture back", ({ player, seek }) => seek(player.time - 1 / 24)],
  ["J", "Next shot or scene", (studio) => turn(studio, 1)],
  ["K", "Shot or scene before", (studio) => turn(studio, -1)],
  ["L", "Play round and round", ({ player }) => player.repeat(!player.loop)],
  ["C", "Orbit or camera", ({ through, show }) => show({ through: !through })],
  ["V", "Second view", ({ second, show }) => show({ second: { ...second, on: !second.on } })],
  ["B", "Animatic or guide", ({ dress, show }) => show({ dress: dress === "guide" ? "animatic" : "guide" })],
  ["M", "Sound", ({ loud, show }) => show({ loud: !loud })],
  ["T", "Tracks", turnDock],
  ["[", "Sidebar", ({ sidebar, show }) => show({ sidebar: !sidebar })],
  ["]", "Details", ({ rail, show }) => show({ rail: !rail })],
];
