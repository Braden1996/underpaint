import { type Part, Segments, Split } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useState, useSyncExternalStore } from "react";

import { Bar } from "./bar.tsx";
import { Commands } from "./commands.tsx";
import { useHotkeys } from "./hotkeys.ts";
import { Inspector } from "./inspector.tsx";
import { Navigator } from "./navigator.tsx";
import { CAMERA, STAGE, useStudio } from "./studio.ts";
import { Timeline } from "./timeline.tsx";
import { Viewport } from "./viewport.tsx";

const styles = stylex.create({
  shell: { display: "flex", flexDirection: "column", height: "100dvh", overflow: "hidden" },
  desk: { flex: "1", minHeight: 0 },
  narrow: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  picture: { flex: "none", height: "34dvh" },
  under: { flex: "none", height: "250px", borderTop: `1px solid ${color.line}` },
  rest: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0, borderTop: `1px solid ${color.line}` },
  tabs: { flex: "none", padding: space.s8, backgroundColor: color.sheet },
  tab: { flex: "1", minHeight: 0 },
});

const narrow = matchMedia("(max-width: 900px)");
const watchWidth = (tell: () => void): (() => void) => {
  narrow.addEventListener("change", tell);
  return () => {
    narrow.removeEventListener("change", tell);
  };
};

/** The desk: nothing on it scrolls away, and each part has one place. */
export const Shell = (): ReactElement => {
  const isNarrow = useSyncExternalStore(watchWidth, () => narrow.matches);
  useNoteLinks();
  useHotkeys();
  return (
    <div {...stylex.props(styles.shell)}>
      <Bar />
      {isNarrow ? <Narrow /> : <Wide />}
      <Commands />
    </div>
  );
};

const Wide = (): ReactElement => {
  const { people } = useStudio();
  const middle: Part[] = [
    { id: "picture", least: 160, content: <Viewport /> },
    { id: "time", size: 158 + Math.min(4, people.length) * 54, least: 120, content: <Timeline /> },
  ];
  return (
    <main {...stylex.props(styles.desk)}>
      <Split
        parts={[
          { id: "contents", size: 232, least: 180, most: 360, content: <Navigator /> },
          { id: "middle", least: 320, content: <Split upright parts={middle} /> },
          { id: "about", size: 304, least: 240, most: 460, content: <Inspector /> },
        ]}
      />
    </main>
  );
};

const Narrow = (): ReactElement => {
  const { choice } = useStudio();
  const [tab, turn] = useState<"about" | "contents">("about");
  useEffect(() => {
    if (choice) turn("about");
  }, [choice]);
  return (
    <main {...stylex.props(styles.narrow)}>
      <div {...stylex.props(styles.picture)}>
        <Viewport />
      </div>
      <div {...stylex.props(styles.under)}>
        <Timeline />
      </div>
      <div {...stylex.props(styles.rest)}>
        <div {...stylex.props(styles.tabs)}>
          <Segments
            label="Panel"
            value={tab}
            choices={[
              { value: "about", label: "Details", icon: "words" },
              { value: "contents", label: "Scene", icon: "layers" },
            ]}
            onChange={turn}
          />
        </div>
        <div {...stylex.props(styles.tab)}>{tab === "about" ? <Inspector /> : <Navigator />}</div>
      </div>
    </main>
  );
};

/** Notes are the comments of a published page. A click on one brings back its picture and its second. */
const useNoteLinks = (): void => {
  const { notes, player, show } = useStudio();
  useEffect(() => {
    void notes.connect();
  }, [notes]);
  useEffect(() => {
    notes.onReveal = ({ view, time }) => {
      player.pause();
      player.seek(time);
      if (view === STAGE || view === CAMERA) show({ view: "stage", through: view === CAMERA, choice: undefined });
      else show({ view: "stage", take: view, choice: undefined });
    };
    const place = (): void => {
      notes.place(player.time);
    };
    addEventListener("resize", place);
    const stop = player.watch(place);
    return () => {
      stop();
      removeEventListener("resize", place);
    };
  }, [notes, player, show]);
};
