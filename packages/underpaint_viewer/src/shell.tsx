import { Frame, IconButton, Split, Tabs } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useEffect, useState } from "react";

import { Commands } from "./commands.tsx";
import { Contents } from "./contents.tsx";
import { useHotkeys } from "./hotkeys.ts";
import { describe } from "./marks.tsx";
import { Sheet } from "./pages/sheet.tsx";
import { sceneAt } from "./find.ts";
import { closeTab, frontOf, goAhead, goBack, moveTab, standing } from "./places.ts";
import { CAMERA, isPicture, STAGE, usePresent, useStretch, useStudio } from "./studio.ts";
import { Timeline, Transport } from "./timeline.tsx";
import { useNarrow } from "./width.ts";

const styles = stylex.create({
  sheet: { display: "flex", flexDirection: "column", height: "100%" },
  body: { flex: "1", minHeight: 0 },
  dock: { flex: "none", borderTopWidth: "1px", borderTopStyle: "solid", borderTopColor: color.line },
  tabs: { display: "flex", flex: "1", alignItems: "center", gap: space.s2, paddingLeft: space.s8 },
  /** On a phone the contents lie over the page. */
  over: { position: "fixed", inset: 0, zIndex: 30, display: "flex" },
  drawer: { width: "min(300px, 82vw)", backgroundColor: color.frame, boxShadow: color.shadow },
  back: { flex: "1", backgroundColor: "rgb(0 0 0 / 0.4)" },
});

/** The window: the contents, the tabs, one page, and the clock under it. Nothing of it scrolls away. */
export const Shell = (): ReactElement => {
  const { sidebar, show } = useStudio();
  const [width, widen] = useState(244);
  const narrow = useNarrow();
  const fold = (): void => {
    show({ sidebar: false });
  };
  useNoteLinks();
  useHotkeys();
  return (
    <Frame.Root
      side={sidebar && !narrow ? <Contents /> : undefined}
      width={width}
      onWidth={widen}
      onFold={fold}
      strip={<Strip />}
    >
      <Docked>
        <Sheet />
      </Docked>
      {sidebar && narrow ? (
        <div {...stylex.props(styles.over)}>
          <div {...stylex.props(styles.drawer)}>
            <Contents />
          </div>
          <button type="button" aria-label="Close the contents" onClick={fold} {...stylex.props(styles.back)} />
        </div>
      ) : undefined}
      <Commands />
    </Frame.Root>
  );
};

/** Back, forward, and the pages that are open. */
const Strip = (): ReactElement => {
  const studio = useStudio();
  const { tabs, sidebar, show } = studio;
  const front = frontOf(tabs);
  return (
    <>
      <IconButton
        icon="sidebar"
        label={sidebar ? "Fold the sidebar away" : "Show the sidebar"}
        hotkey="["
        onClick={() => {
          show({ sidebar: !sidebar });
        }}
      />
      <IconButton
        icon="back"
        label="Back"
        disabled={front.back.length === 0}
        onClick={() => {
          show({ tabs: goBack(tabs) });
        }}
      />
      <IconButton
        icon="forward"
        label="Forward"
        disabled={front.ahead.length === 0}
        onClick={() => {
          show({ tabs: goAhead(tabs) });
        }}
      />
      <div {...stylex.props(styles.tabs)}>
        <Tabs.Root
          label="Open pages"
          onMove={(from, to) => {
            show({ tabs: moveTab(tabs, from, to) });
          }}
          end={
            <IconButton
              icon="plus"
              label="Open something in a new tab"
              onClick={() => {
                show({ finding: "tab" });
              }}
            />
          }
        >
          {tabs.list.map((tab) => {
            const { name, icon } = describe(studio, standing(studio.movie, tab.place));
            return (
              <Tabs.Tab
                key={tab.id}
                icon={icon}
                current={tab === front}
                onClick={() => {
                  show({ tabs: { ...tabs, front: tab.id } });
                }}
                onClose={
                  tabs.list.length === 1
                    ? undefined
                    : () => {
                        show({ tabs: closeTab(tabs, tab.id) });
                      }
                }
              >
                {name}
              </Tabs.Tab>
            );
          })}
        </Tabs.Root>
      </div>
    </>
  );
};

/** A page with the clock under it, and the tracks when they are wanted. */
const Docked = ({ children }: { children: ReactNode }): ReactElement => {
  const { place, dock } = useStudio();
  const people = usePresent(useStretch());
  const open = isPicture(place) ? dock.picture : dock.read;
  if (open) {
    return (
      <Split
        upright
        parts={[
          { id: "page", least: 160, content: children },
          { id: "time", size: 190 + Math.min(4, people.length) * 38, least: 120, content: <Timeline /> },
        ]}
      />
    );
  }
  return (
    <div {...stylex.props(styles.sheet)}>
      <div {...stylex.props(styles.body)}>{children}</div>
      <div {...stylex.props(styles.dock)}>
        <Transport />
      </div>
    </div>
  );
};

/** Notes are the comments of a published page. A click on one brings back its picture and its second. */
const useNoteLinks = (): void => {
  const { movie, notes, player, show, seek, open } = useStudio();
  useEffect(() => {
    void notes.connect();
  }, [notes]);
  useEffect(() => {
    notes.onReveal = ({ view, time }) => {
      const scene = sceneAt(movie, time);
      const take = scene.takes.find(({ name }) => name === view);
      if (view === STAGE || view === CAMERA) show({ through: view === CAMERA });
      open(take ? { kind: "take", scene: scene.script, id: take.name } : { kind: "stage" });
      seek(time);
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
  }, [movie, notes, player, show, seek, open]);
};
