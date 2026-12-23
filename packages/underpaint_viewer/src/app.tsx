import { Text } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { type Desk, seconds } from "./desk.ts";
import { Notes } from "./notes.ts";
import { Player } from "./player.ts";
import { Shell } from "./shell.tsx";
import { find, type Source } from "./source.ts";
import { type Open, peopleOf, type Studio, StudioContext } from "./studio.ts";

/** Milliseconds between two looks at the folder. */
const LOOK = 600;

const styles = stylex.create({ wait: { display: "grid", placeItems: "center", height: "100%" } });

const AT_FIRST: Open = { view: "stage", choice: undefined, through: false, take: undefined, finding: false };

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
    const ask = async (): Promise<void> => {
      try {
        turn(await revision());
      } catch {
        // The command was stopped. What is on the desk stays there.
      }
    };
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
    return {
      ...open,
      desk,
      player,
      notes,
      people,
      fault,
      scenes: source.scenes,
      show,
      load: (name) => {
        player.pause();
        player.seek(0);
        set((now) => ({ ...now, choice: undefined, take: undefined }));
        load(name);
      },
      go: (time, choice) => {
        player.pause();
        player.seek(time);
        set((now) => ({ ...now, choice }));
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
