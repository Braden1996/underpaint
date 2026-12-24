import { Button, IconButton, type IconName, Menu, Text } from "@underpaint/design";
import { color, media, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, named } from "./desk.ts";
import { sceneAt, shotAt } from "./find.ts";
import { TrackOptions } from "./options.tsx";
import { useLoop, useMoment, usePlaying } from "./player.ts";
import { isPicture, type Scope, step, turnDock, useStretch, useStudio } from "./studio.ts";
import { useNarrow } from "./width.ts";

const styles = stylex.create({
  bar: {
    display: "flex",
    alignItems: "center",
    gap: space.s12,
    flex: "none",
    height: "44px",
    paddingInline: space.s8,
  },
  /** What shows gives way first, and the buttons never. So nothing can lie over anything else. */
  mark: {
    display: "flex",
    alignItems: "baseline",
    gap: space.s8,
    flex: "1 1 0",
    overflow: "hidden",
    paddingLeft: space.s8,
  },
  now: {
    flex: "none",
    whiteSpace: "nowrap",
    fontSize: size.text,
    fontWeight: 500,
    fontVariantNumeric: "tabular-nums",
    color: color.ink,
  },
  all: { fontWeight: 400, color: color.faint, display: { default: "inline", [media.phone]: "none" } },
  play: { display: "flex", alignItems: "center", gap: space.s6, flex: "none" },
  end: { display: "flex", alignItems: "center", justifyContent: "flex-end", gap: space.s6, flex: "1 0 auto" },
});

/** Goes from key frame to key frame, plays and stops. */
export const Plays = (): ReactElement => {
  const studio = useStudio();
  const { player } = studio;
  const playing = usePlaying(player);
  const loop = useLoop(player);
  return (
    <div {...stylex.props(styles.play)}>
      <IconButton
        icon="previous"
        label="Key frame before"
        hotkey="↑"
        onClick={() => {
          step(studio, -1);
        }}
      />
      <IconButton
        icon={playing ? "pause" : "play"}
        label={playing ? "Pause" : "Play"}
        hotkey="Space"
        look="pill"
        pressed={playing}
        onClick={() => {
          player.toggle();
        }}
      />
      <IconButton
        icon="next"
        label="Next key frame"
        hotkey="↓"
        onClick={() => {
          step(studio, 1);
        }}
      />
      <IconButton
        icon="loop"
        label={loop ? "Stop at the end" : "Play round and round"}
        hotkey="L"
        pressed={loop}
        onClick={() => {
          player.repeat(!loop);
        }}
      />
      <Volume />
    </div>
  );
};

/** Turns the sound off and on. It is not there in a movie that is silent. */
const Volume = (): ReactElement | undefined => {
  const { movie, loud, show } = useStudio();
  if (movie.scenes.every(({ sound }) => sound === undefined)) return undefined;
  const mute = movie.scenes.find((scene) => scene.mute !== undefined)?.mute;
  const turn = loud ? "Turn the sound off" : "Turn the sound on";
  return (
    <IconButton
      icon={loud ? "sound" : "mute"}
      label={mute === undefined ? turn : `${turn}. Some lines have no voice yet: ${mute}`}
      hotkey="M"
      pressed={!loud}
      onClick={() => {
        show({ loud: !loud });
      }}
    />
  );
};

/** Where the clock stands, and how long all of it is. A shot that plays alone has a clock of its own. */
export const Clock = (): ReactElement => {
  const { player } = useStudio();
  const [from, to] = useStretch();
  const now = useMoment(player, (time) => clock(Math.max(0, time - from)));
  return (
    <span {...stylex.props(styles.now)}>
      {now}
      <span {...stylex.props(styles.all)}>{` / ${clock(to - from)}`}</span>
    </span>
  );
};

const SCOPES: Record<Scope, { icon: IconName; name: string; means: string }> = {
  movie: { icon: "take", name: "Movie", means: "The whole movie" },
  scene: { icon: "scene", name: "Scene", means: "Only this scene" },
  shot: { icon: "camera", name: "Shot", means: "Only this shot" },
};

/** How much of the movie plays, and how much of it the tracks show. */
const ScopeMenu = (): ReactElement => {
  const { scope, show } = useStudio();
  return (
    <Menu.Root>
      <Menu.Trigger
        render={
          <Button icon={SCOPES[scope].icon} detail={SCOPES[scope].name} opens>
            Play
          </Button>
        }
      />
      <Menu.Content align="end">
        <Menu.Choices
          value={scope}
          onChange={(next) => {
            show({ scope: next === "scene" || next === "shot" ? next : "movie" });
          }}
        >
          {(["movie", "scene", "shot"] as const).map((one) => (
            <Menu.Choice key={one} value={one} icon={SCOPES[one].icon}>
              {SCOPES[one].means}
            </Menu.Choice>
          ))}
        </Menu.Choices>
      </Menu.Content>
    </Menu.Root>
  );
};

interface TransportProps {
  /** Whether the film is wider than the window. */
  zoomed?: boolean;
  /** Shows all of it again. */
  fit?: () => void;
}

/** Plays, stops, and goes from key to key. It is there on every page. */
export const Transport = ({ zoomed = false, fit }: TransportProps): ReactElement => {
  const studio = useStudio();
  const { movie, player, place, dock } = studio;
  const narrow = useNarrow();
  const scene = useMoment(player, (time) => sceneAt(movie, time));
  const shot = useMoment(player, (time) => shotAt(scene, time).id);
  const isOpen = isPicture(place) ? dock.picture : dock.read;
  return (
    <div {...stylex.props(styles.bar)}>
      <div {...stylex.props(styles.mark)}>
        <Clock />
        {narrow ? undefined : (
          <>
            <Text as="span" look="strong" cut>
              {named(shot)}
            </Text>
            <Text as="span" look="note" cut>
              {`${scene.number}. ${scene.name}`}
            </Text>
          </>
        )}
      </div>
      <Plays />
      <div {...stylex.props(styles.end)}>
        {zoomed && fit ? <IconButton icon="fit" label="Show all of it" onClick={fit} /> : undefined}
        {narrow ? undefined : <ScopeMenu />}
        {isOpen && !narrow ? <TrackOptions /> : undefined}
        <IconButton
          icon="dock"
          label={isOpen ? "Put the tracks away" : "Show the tracks"}
          hotkey="T"
          pressed={isOpen}
          onClick={() => {
            turnDock(studio);
          }}
        />
      </div>
    </div>
  );
};
