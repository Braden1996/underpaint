import { IconButton, Page } from "@underpaint/design";
import type { ReactElement, ReactNode } from "react";

import { named } from "../desk.ts";
import { sceneAt, shotAt } from "../find.ts";
import { useMoment } from "../player.ts";
import type { View } from "../places.ts";
import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { Board, BoardTools } from "./board.tsx";
import { Brief, BriefRail } from "./brief.tsx";
import { Library, LibraryRail } from "./library.tsx";
import { Problems } from "./problems.tsx";
import { ViewTools } from "./tools.tsx";
import { StageRail, Viewport } from "./viewport.tsx";

interface Parts {
  page: ReactNode;
  /** The cards at its right. */
  rail?: ReactNode;
  /** How to look at it. */
  tools?: ReactNode;
}

const PARTS: Record<View, Parts> = {
  stage: { page: <Viewport />, rail: <StageRail />, tools: <ViewTools /> },
  board: { page: <Board />, tools: <BoardTools /> },
  brief: { page: <Brief />, rail: <BriefRail /> },
  library: { page: <Library />, rail: <LibraryRail /> },
  problems: { page: <Problems /> },
};

/** What plays: the movie, one scene of it, or one shot. Each name leads one step out. */
const Playing = (): ReactElement => {
  const { movie, player, scope, view, send } = useStudio();
  const scene = useMoment(player, (time) => sceneAt(movie, time));
  const shot = useMoment(player, (time) => shotAt(scene, time).id);
  const inScene = (view === "stage" || view === "board") && scope !== "movie";
  const name = `${scene.number}. ${scene.name}`;
  return (
    <>
      <Page.Crumb
        {...(inScene
          ? {
              onClick: () => {
                send({ type: "scope", scope: "movie" });
              },
            }
          : {})}
      >
        {movie.title}
      </Page.Crumb>
      {inScene ? (
        <Page.Crumb
          {...(scope === "shot"
            ? {
                onClick: () => {
                  send({ type: "scope", scope: "scene" });
                },
              }
            : {})}
        >
          {name}
        </Page.Crumb>
      ) : undefined}
      {inScene && scope === "shot" ? <Page.Crumb>{named(shot)}</Page.Crumb> : undefined}
    </>
  );
};

/** The view in front: what plays, how to look at it, itself, and the cards about it. */
export const Sheet = (): ReactElement => {
  const { rail, view, show } = useStudio();
  const narrow = useNarrow();
  const { page, rail: cards, tools } = PARTS[view];
  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <Page.Bar
        end={
          narrow ? undefined : (
            <>
              {tools}
              {cards !== undefined && cards !== null && cards !== false ? (
                <IconButton
                  icon="rail"
                  label={rail ? "Fold the details away" : "Show the details"}
                  hotkey="]"
                  pressed={rail}
                  onClick={() => {
                    show({ rail: !rail });
                  }}
                />
              ) : undefined}
            </>
          )
        }
      >
        <Playing />
      </Page.Bar>
      {Boolean(tools) && narrow ? <Page.Tools>{tools}</Page.Tools> : undefined}
      <Page.Body tooled={tools !== undefined && narrow} rail={rail && !narrow ? cards : undefined}>
        {page}
      </Page.Body>
    </div>
  );
};
