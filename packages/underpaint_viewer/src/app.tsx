import { Text } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { type Desk, seconds } from "./desk.ts";
import { Notes } from "./notes.ts";
import { addTab, FIRST, frontOf, type Place, standing, visit } from "./places.ts";
import { Player } from "./player.ts";
import { Shell } from "./shell.tsx";
import { find, type Source } from "./source.ts";
import { type Open, peopleOf, type Studio, StudioContext } from "./studio.ts";
import { isNarrow } from "./width.ts";

/** Milliseconds between two looks at the folder. */
const LOOK = 600;

const styles = stylex.create({ wait: { display: "grid", placeItems: "center", height: "100%" } });

const AT_FIRST: Open = {
  tabs: FIRST,
  chosen: undefined,
  through: false,
  beside: true,
  finding: undefined,
  sidebar: !isNarrow(),
  rail: true,
  dock: { picture: true, read: false },
  hidden: new Set(),
};

/** The second that a page is about. */
const secondOf = (desk: Desk, place: Place): number | undefined => {
  if (place.kind === "shot") return desk.shots.find(({ id }) => id === place.id)?.start;
  return place.kind === "key" ? desk.keys[place.at]?.film : undefined;
};

const words = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Finds the scenes, opens one, and opens it again after every change to its script. */
export const App = (): ReactElement => {
  const [source, found] = useState<Source>();
  const [scene, load] = useState<string>();
  const [desk, put] = useState<Desk>();
  const [fault, fail] = useState<string>();
  const [state, turn] = useState("");
  const [open, set] = useState(AT_FIRST);
  const [player] = useState(() => new Player(1));
  const [notes] = useState(() => new Notes());

  useEffect(() => {
    const start = async (): Promise<void> => {
      try {
        const there = await find();
        found(there);
        load(there.first);
      } catch (error) {
        fail(words(error));
      }
    };
    void start();
  }, []);
  useEffect(() => {
    const revision = source?.revision;
    if (!revision) return undefined;
    let last: string | undefined;
    const ask = async (): Promise<void> => {
      try {
        const next = await revision();
        if (last !== undefined && next !== last) turn(next);
        last = next;
      } catch {
        // The command was stopped. What is on the desk stays there.
      }
    };
    void ask();
    const look = setInterval(() => void ask(), LOOK);
    return () => {
      clearInterval(look);
    };
  }, [source]);
  useEffect(() => {
    if (!source || scene === undefined) return undefined;
    let late = false;
    const read = async (): Promise<void> => {
      try {
        const next = await source.desk(scene);
        if (late) return;
        player.load(seconds(next));
        put(next);
        fail(undefined);
      } catch (error) {
        // The last scene that ran stays on the desk.
        if (!late) fail(words(error));
      }
    };
    void read();
    return () => {
      late = true;
    };
  }, [source, scene, state, player]);

  const show = useCallback((change: Partial<Open>) => {
    set((now) => ({ ...now, ...change }));
  }, []);
  const people = useMemo(() => (desk ? peopleOf(desk) : []), [desk]);
  const studio = useMemo((): Studio | undefined => {
    if (!desk || !source) return undefined;
    const seek = (time: number): void => {
      player.pause();
      player.seek(time);
    };
    const turnTo = (place: Place, how: "here" | "tab" = "here"): void => {
      const time = secondOf(desk, place);
      if (time !== undefined) seek(time);
      set((now) => ({
        ...now,
        tabs: how === "tab" ? addTab(now.tabs, place) : visit(now.tabs, place),
        sidebar: now.sidebar && !isNarrow(),
      }));
    };
    return {
      ...open,
      desk,
      player,
      notes,
      people,
      fault,
      scenes: source.scenes,
      live: source.revision !== undefined,
      place: standing(desk, frontOf(open.tabs).place),
      show,
      seek,
      open: turnTo,
      watch: (time) => {
        seek(time);
        turnTo({ kind: "stage" });
      },
      load: (name) => {
        seek(0);
        set((now) => ({ ...now, chosen: undefined, tabs: FIRST }));
        load(name);
      },
    };
  }, [open, desk, player, notes, people, fault, source, show]);
  if (!studio) {
    return <div {...stylex.props(styles.wait)}>{fault === undefined ? undefined : <Text>{fault}</Text>}</div>;
  }
  return (
    <StudioContext value={studio}>
      <Shell />
    </StudioContext>
  );
};
