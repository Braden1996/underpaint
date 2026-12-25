import { Button, Frame, IconButton, Split, Switcher, Tip } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useState } from "react";

import { Watch } from "./cinema.tsx";
import { Commands } from "./commands.tsx";
import { Contents } from "./contents.tsx";
import { useHotkeys } from "./hotkeys.ts";
import { things } from "./kinds.ts";
import { Safe } from "./safe.tsx";
import { Sheet } from "./pages/sheet.tsx";
import { Windows } from "./pages/windows.tsx";
import { VIEWS } from "./places.ts";
import { usePresent, useStretch, useStudio } from "./studio.ts";
import { Speakers } from "./speakers.tsx";
import { Timeline } from "./timeline.tsx";
import { Transport } from "./transport.tsx";
import { useTwice } from "./twice.ts";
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

/** The desk: the contents, the ways to see the movie, one of them, and the clock under it. Nothing of it scrolls away. */
export const Shell = (): ReactElement => {
  const { sidebar, show, view, finding, windows, isCinema } = useStudio();
  const [width, widen] = useState(Frame.WIDTH);
  const narrow = useNarrow();
  const fold = (): void => {
    show({ sidebar: false });
  };
  const contents = (
    <Safe name="The sidebar">
      <Contents />
    </Safe>
  );
  useHotkeys();
  useTwice();
  return (
    <Frame.Root
      side={sidebar && !narrow ? contents : undefined}
      width={width}
      onWidth={widen}
      onFold={fold}
      fold={<Fold />}
      strip={<Strip />}
    >
      <Docked>
        <Safe key={view} name="This page">
          <Sheet />
        </Safe>
      </Docked>
      {sidebar && narrow ? (
        <div {...stylex.props(styles.over)}>
          <div {...stylex.props(styles.drawer)}>{contents}</div>
          <button type="button" aria-label="Close the contents" onClick={fold} {...stylex.props(styles.back)} />
        </div>
      ) : undefined}
      {/* None of these is needed to go on, and each comes back with the next change. */}
      <Safe key={String(finding)} name="The search" instead={null}>
        <Commands />
      </Safe>
      <Safe key={windows.length} name="A window" instead={null}>
        <Windows />
      </Safe>
      <Safe key={String(isCinema)} name="The film" instead={null}>
        <Watch />
      </Safe>
      <Safe name="The sound" instead={null}>
        <Speakers />
      </Safe>
    </Frame.Root>
  );
};

const Fold = (): ReactElement => {
  const { sidebar, show } = useStudio();
  return (
    <IconButton
      icon="sidebar"
      label={sidebar ? "Fold the sidebar away" : "Show the sidebar"}
      hotkey="["
      onClick={() => {
        show({ sidebar: !sidebar });
      }}
    />
  );
};

const counted = (count: number, what: string): string => `${count} ${what}${count === 1 ? "" : "s"}`;

/** The ways to see the movie. They are always here, and nothing else opens beside them. */
const Strip = (): ReactElement => {
  const { movie, faults, view, send } = useStudio();
  const found = movie.scenes.flatMap(({ findings }) => findings);
  const ideas = found.filter(({ severity }) => severity === "suggestion").length;
  const problems = faults.size + (movie.library?.faults.length ?? 0) + found.length - ideas;
  const views = VIEWS.filter((one) => one !== "problems" || problems + ideas > 0 || view === "problems");
  const count = problems === 0 && ideas > 0 ? counted(ideas, "suggestion") : counted(problems, "problem");
  return (
    <>
      <div {...stylex.props(styles.tabs)}>
        <Switcher
          label="Ways to see the movie"
          of={views.map((one) => ({
            value: one,
            name: one === "problems" ? count : things[one].name,
            icon: things[one].icon,
          }))}
          value={view}
          onChange={(next) => {
            send({ type: "view", view: next });
          }}
        />
      </div>
      <Tip label="The whole movie on the whole screen, with voices and sounds" hotkey="W">
        <Button
          icon="play"
          small
          onClick={() => {
            send({ type: "cinema" });
          }}
        >
          Watch
        </Button>
      </Tip>
    </>
  );
};

/** A view with the clock under it, and the tracks when they are wanted. What has no picture has no clock. */
const Docked = ({ children }: { children: ReactNode }): ReactElement => {
  const { view, dock } = useStudio();
  const groups = usePresent(useStretch());
  if (view !== "stage" && view !== "board") return <div {...stylex.props(styles.sheet)}>{children}</div>;
  if (dock[view]) {
    return (
      <Split
        upright
        parts={[
          { id: "page", least: 160, content: children },
          {
            id: "time",
            size: Math.min(250 + groups.length * 31, innerHeight * 0.42),
            least: 120,
            content: (
              <Safe name="The timeline">
                <Timeline />
              </Safe>
            ),
          },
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
