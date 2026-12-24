import { Mark, Ring, Text } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { addTab, FIRST, frontOf, type Place, standing, visit } from "./places.ts";
import { Player } from "./player.ts";
import { Reels } from "./reels.ts";
import { secondOf } from "./seconds.ts";
import { Shell } from "./shell.tsx";
import { sceneAt } from "./find.ts";
import { type Open, type Scope, stretch, type Studio, StudioContext } from "./studio.ts";
import { useMovie } from "./script.ts";
import { isNarrow } from "./width.ts";

const styles = stylex.create({
  wait: {
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    justifyContent: "center",
    gap: space.s12,
    height: "100%",
    padding: space.s24,
  },
  line: { display: "flex", alignItems: "center", gap: space.s8 },
});

const AT_FIRST: Open = {
  tabs: FIRST,
  chosen: undefined,
  through: false,
  dress: "animatic",
  second: { on: true, corner: "top-right", width: isNarrow() ? 168 : 300 },
  captions: true,
  follows: true,
  loud: true,
  beside: true,
  finding: undefined,
  sidebar: !isNarrow(),
  rail: true,
  dock: { picture: true, read: false },
  hidden: new Set(),
  scope: "movie",
  cinema: undefined,
  order: "time",
  folded: new Set(["extra", "prop", "sounds"]),
  layouts: { board: "gallery", shots: "list", seen: "gallery" },
  least: isNarrow() ? 150 : 190,
};

/** On the page of a shot that shot plays alone, and on the page of a scene that scene. */
const SCOPES: Partial<Record<Place["kind"], Scope>> = { shot: "shot", key: "shot", scene: "scene", take: "scene" };

const scopeOf = ({ kind }: Place): Scope => SCOPES[kind] ?? "movie";

/** Finds the movie and opens it. After every change to one of its scripts it is there again, as it was left. */
export const App = (): ReactElement => {
  const { movie, source, faults, read, first, fault } = useMovie();
  const [open, set] = useState(AT_FIRST);
  const [player] = useState(() => new Player());
  const reels = useMemo(() => new Reels(async (script) => (await source?.tracks(script)) ?? []), [source]);

  useEffect(() => {
    if (!movie) return;
    player.load(movie.seconds);
    if (first !== undefined && player.time === 0)
      player.seek(movie.scenes.find((one) => one.script === first)?.start ?? 0);
  }, [movie, player, first]);
  // What plays in the window over the desk plays alone.
  const scope = open.cinema?.place.kind ?? open.scope;
  useEffect(() => {
    if (!movie) return undefined;
    player.span = (time) => stretch(movie, scope, time);
    // The clock waits for a scene that is still on its way, so that nobody misses its first second.
    player.waits = (next) => {
      const coming = sceneAt(movie, next);
      if (reels.of(coming)) return false;
      void reels.want(coming);
      return true;
    };
    // The scene that shows, and the one after it, so that no cut has to wait.
    const fetch = (): void => {
      const scene = sceneAt(movie, player.time);
      const next = movie.scenes.at(scene.number);
      void reels.want(scene);
      if (next && player.playing && scene.end - player.time < 6) void reels.want(next);
    };
    fetch();
    return player.watch(fetch);
  }, [movie, player, reels, scope]);

  const show = useCallback((change: Partial<Open>) => {
    set((now) => ({ ...now, ...change }));
  }, []);
  const studio = useMemo((): Studio | undefined => {
    if (!movie || !source || movie.scenes.length === 0) return undefined;
    const seek = (time: number): void => {
      player.pause();
      player.seek(time);
    };
    const turnTo = (place: Place, how: "here" | "tab" = "here"): void => {
      const time = secondOf(movie, place, player.time);
      if (time !== undefined) seek(time);
      set((now) => ({
        ...now,
        tabs: how === "tab" ? addTab(now.tabs, place) : visit(now.tabs, place),
        scope: scopeOf(place),
        cinema: undefined,
        sidebar: now.sidebar && !isNarrow(),
      }));
    };
    return {
      ...open,
      movie,
      player,
      reels,
      faults,
      brief: source.brief,
      sheet: source.sheet,
      isAbove: false,
      live: source.revision !== undefined,
      place: standing(movie, frontOf(open.tabs).place),
      show,
      seek,
      open: turnTo,
      watch: (time) => {
        turnTo({ kind: "stage" });
        seek(time);
      },
    };
  }, [open, movie, player, reels, faults, source, show]);
  if (!studio) {
    const wrong =
      fault ?? (movie ? [...faults].map(([script, words]) => `${script}\n${words}`).join("\n\n") : undefined);
    return (
      <div {...stylex.props(styles.wait)}>
        <Mark size={28} />
        {wrong === undefined ? (
          <span {...stylex.props(styles.line)}>
            <Ring share={read.of === 0 ? 0 : read.done / read.of} />
            <Text look="note">{read.of === 0 ? "Opening the movie" : `Reading scene ${read.done} of ${read.of}`}</Text>
          </span>
        ) : (
          <Text>{wrong}</Text>
        )}
      </div>
    );
  }
  return (
    <StudioContext value={studio}>
      <Shell />
    </StudioContext>
  );
};
