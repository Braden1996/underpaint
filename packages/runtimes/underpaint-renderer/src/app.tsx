import { Mark, Ring, Text } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { useMachine } from "@xstate/react";
import { type ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { sceneAt } from "./find.ts";
import { type Cue, desk, type Happening, type Likes } from "./machine.ts";
import type { Movie } from "./movie.ts";
import { isThere } from "./places.ts";
import { Player } from "./player.ts";
import { Reels } from "./reels.ts";
import { useMovie } from "./script.ts";
import { secondOf } from "./seconds.ts";
import { Shell } from "./shell.tsx";
import { scopeIn, stretch, type Studio, StudioContext } from "./studio.ts";
import { isNarrow } from "./width.ts";
import { begin } from "./begin.ts";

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

const AT_FIRST: Likes = {
  look: "orbit",
  dress: "animatic",
  second: { on: true, corner: "top-right", width: isNarrow() ? 168 : 300 },
  captions: true,
  follows: true,
  loud: true,
  beside: true,
  sidebar: !isNarrow(),
  rail: true,
  dock: { stage: true, board: false },
  hidden: new Set(),
  folded: new Set(["extra", "prop", "sounds"]),
  layouts: { board: "gallery", shots: "list", seen: "gallery" },
  least: isNarrow() ? 150 : 190,
};

/** Brings the clock to something that comes into sight. */
const cue = (player: Player, movie: Movie, { place, fresh, runs }: Cue): void => {
  const time = place?.kind === "movie" ? 0 : place && secondOf(movie, place, player.time, fresh);
  if (time !== undefined) player.seek(time);
  if (runs && !player.playing) player.toggle();
  else if (!runs && place?.kind === "key") player.pause();
};

/** Finds the movie and opens it. After every change to one of its scripts it is there again, as it was left. */
export const App = (): ReactElement => {
  const { movie, source, faults, read, first, fault } = useMovie();
  const [player] = useState(() => new Player());
  const [state, send] = useMachine(
    desk.provide({
      actions: {
        cue: (_, of) => {
          if (movie) cue(player, movie, of);
        },
        rest: () => {
          player.pause();
        },
      },
    }),
    { input: AT_FIRST },
  );
  const reels = useMemo(() => new Reels(async (script) => (await source?.tracks(script)) ?? []), [source]);

  useEffect(() => {
    if (!movie) return;
    player.load(movie.seconds);
    if (first !== undefined && player.time === 0)
      player.seek(movie.scenes.find((one) => one.script === first)?.start ?? 0);
  }, [movie, player, first]);
  useEffect(() => {
    if (movie) send({ type: "changed", isThere: (place) => isThere(movie, place) });
  }, [movie, send]);
  const { context, value } = state;
  // What stands in a window over the desk plays alone.
  const front = context.windows.at(-1);
  const scope = front ? scopeIn(front) : context.scope;
  useEffect(() => {
    if (!movie) return undefined;
    player.span = (time) => stretch(movie, scope, time);
    // The clock waits for a scene that is still on its way, so that nobody misses its first second.
    player.waits = (next) => {
      const coming = sceneAt(movie, next);
      if (reels.of(coming)) return false;
      begin(reels.want(coming));
      return true;
    };
    // The scene that shows, and the one after it, so that no cut has to wait.
    const fetch = (): void => {
      const scene = sceneAt(movie, player.time);
      const next = movie.scenes.at(scene.number);
      begin(reels.want(scene));
      if (next && player.playing && scene.end - player.time < 6) begin(reels.want(next));
    };
    fetch();
    return player.watch(fetch);
  }, [movie, player, reels, scope]);

  const show = useCallback(
    (change: Partial<Likes>) => {
      send({ type: "like", change });
    },
    [send],
  );
  const studio = useMemo((): Studio | undefined => {
    if (!movie || !source || movie.scenes.length === 0) return undefined;
    return {
      ...context,
      scope,
      movie,
      player,
      reels,
      faults,
      brief: source.brief,
      sheet: source.sheet,
      live: source.revision !== undefined,
      view: value.view,
      finding: value.search === "open",
      isCinema: value.over === "cinema",
      level: 0,
      send: (what: Happening) => {
        send(what);
      },
      show,
      seek: (time) => {
        player.pause();
        player.seek(time);
      },
    };
  }, [context, value, scope, movie, player, reels, faults, source, show, send]);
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
