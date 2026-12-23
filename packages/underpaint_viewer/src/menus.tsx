import { Button, Mark, Menu } from "@underpaint/design";
import { type ReactElement, type ReactNode, useSyncExternalStore } from "react";

import { clock, named } from "./desk.ts";
import { sceneMark } from "./marks.tsx";
import type { Place } from "./places.ts";
import { type Studio, turnDock, useStudio } from "./studio.ts";
import { wear, worn } from "./theme.ts";

const copy = async (words: string): Promise<void> => {
  try {
    await navigator.clipboard.writeText(words);
  } catch {
    // A page inside another page may not have the right to copy.
  }
};

/** What an agent needs to find this in the script. */
const nameOf = ({ desk }: Studio, place: Place): string => {
  if (place.kind === "key") {
    const key = desk.keys[place.at];
    return key ? `${desk.script}, shot ${key.shot}, key frame at ${clock(key.film)}: ${key.why}` : desk.script;
  }
  return "id" in place ? `${desk.script}, ${place.kind} ${place.id}` : desk.script;
};

/** The second at which something is first seen. */
const secondOf = ({ desk }: Studio, place: Place): number | undefined => {
  if (place.kind === "shot") return desk.shots.find(({ id }) => id === place.id)?.start;
  if (place.kind === "key") return desk.keys[place.at]?.film;
  return place.kind === "person" ? desk.keys.find(({ people }) => people.includes(place.id))?.film : undefined;
};

/** Everything that can be done with a shot, a key frame, a person or a take, behind the other button of the mouse. */
export const About = ({ place, children }: { place: Place; children: ReactElement }): ReactElement => {
  const studio = useStudio();
  const second = secondOf(studio, place);
  return (
    <Menu.Context
      menu={
        <>
          <Menu.Item
            icon="forward"
            onClick={() => {
              studio.open(place);
            }}
          >
            Open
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
            <Menu.Sub icon="play" label="Watch from here">
              <Menu.Item
                icon="stage"
                onClick={() => {
                  studio.show({ through: false });
                  studio.watch(second);
                }}
              >
                Round the stage
              </Menu.Item>
              <Menu.Item
                icon="camera"
                onClick={() => {
                  studio.show({ through: true });
                  studio.watch(second);
                }}
              >
                Through the camera
              </Menu.Item>
              {studio.desk.takes.map(({ name }) => (
                <Menu.Item
                  key={name}
                  icon="take"
                  onClick={() => {
                    studio.open({ kind: "take", id: name });
                    studio.seek(second);
                  }}
                >
                  {`In ${name}`}
                </Menu.Item>
              ))}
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

/** The scene that is open, the others in its folder, and the desk itself. */
export const SceneMenu = (): ReactElement => {
  const studio = useStudio();
  const { desk, scenes, load, show } = studio;
  const theme = useSyncExternalStore(watchTheme, worn);
  return (
    <Menu.Root>
      <Menu.Trigger
        render={
          <Button look="plain" icon={<Mark size={16} />} opens>
            <Strong>{named(desk.scene.id)}</Strong>
          </Button>
        }
      />
      <Menu.Content>
        <Menu.Title>Scenes in this folder</Menu.Title>
        <Menu.Choices value={desk.script} onChange={load}>
          {scenes.map((name) => (
            <Menu.Choice key={name} value={name} icon={sceneMark(name)}>
              {name}
            </Menu.Choice>
          ))}
        </Menu.Choices>
        <Menu.Separator />
        <Menu.Item
          icon="search"
          hotkey="⌘ K"
          onClick={() => {
            show({ finding: "here" });
          }}
        >
          Go to
        </Menu.Item>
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

/** The keys that no button on the desk already tells about. */
const KEYS: readonly (readonly [string, string, (studio: Studio) => void])[] = [
  ["Space", "Play and pause", ({ player }) => player.toggle()],
  ["→", "One picture on", ({ player, seek }) => seek(player.time + 1 / 24)],
  ["←", "One picture back", ({ player, seek }) => seek(player.time - 1 / 24)],
  ["C", "Stage or camera", ({ through, show }) => show({ through: !through })],
  ["T", "Tracks", turnDock],
  ["[", "Sidebar", ({ sidebar, show }) => show({ sidebar: !sidebar })],
  ["]", "Details", ({ rail, show }) => show({ rail: !rail })],
];
