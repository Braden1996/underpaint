import { IconButton, Page, Steps } from "@underpaint/design";
import type { ReactElement, ReactNode } from "react";

import { named } from "../desk.ts";
import { things } from "../kinds.ts";
import { describe } from "../marks.tsx";
import { sceneOf, shotOf } from "../find.ts";
import { alike, isSame, type Place } from "../places.ts";
import { isPicture, type Studio, turn, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { Board, BoardTools } from "./board.tsx";
import { Brief, BriefRail } from "./brief.tsx";
import { KeyPage, KeyRail } from "./key.tsx";
import { Problems } from "./problems.tsx";
import { ScenePage, SceneRail } from "./scene.tsx";
import { ShotPage, ShotRail } from "./shot.tsx";
import { SubjectPage, SubjectRail } from "./subject.tsx";
import { StageRail, StageTools, TakeTools, Viewport } from "./viewport.tsx";

interface Parts {
  page?: ReactNode;
  /** The cards at its right. */
  rail?: ReactNode;
  /** The line of tools under its name. */
  tools?: ReactNode;
}

const partsOf = ({ movie }: Studio, place: Place): Parts => {
  const scene = "scene" in place ? sceneOf(movie, place.scene) : undefined;
  switch (place.kind) {
    case "stage":
      return { page: <Viewport />, rail: <StageRail />, tools: <StageTools /> };
    case "take":
      return { page: <Viewport />, tools: <TakeTools /> };
    case "board":
      return { page: <Board />, tools: <BoardTools /> };
    case "brief":
      return { page: <Brief />, rail: <BriefRail /> };
    case "problems":
      return { page: <Problems /> };
    case "scene":
      return { page: <ScenePage key={place.scene} script={place.scene} />, rail: <SceneRail script={place.scene} /> };
    case "shot": {
      const shot = shotOf(scene, place.id);
      if (!scene || !shot) return {};
      return {
        page: <ShotPage key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} />,
        rail: <ShotRail scene={scene} shot={shot} />,
      };
    }
    case "key":
      return scene
        ? { page: <KeyPage scene={scene} at={place.at} />, rail: <KeyRail scene={scene} at={place.at} /> }
        : {};
    default: {
      const all = place.kind === "person" ? movie.cast : [...movie.props, ...movie.dressing];
      const of = all.find(({ id }) => id === place.id);
      return of ? { page: <SubjectPage key={of.id} of={of} />, rail: <SubjectRail of={of} /> } : {};
    }
  }
};

/** The way from the movie down to this page. */
const above = ({ movie }: Studio, place: Place): { name: string; place: Place }[] => {
  const scene = "scene" in place ? sceneOf(movie, place.scene) : undefined;
  if (!scene || place.kind === "scene") return [];
  const way = [{ name: `${scene.number}. ${scene.name}`, place: { kind: "scene", scene: scene.script } as const }];
  const shot = place.kind === "key" ? scene.keys.at(place.at)?.shot : undefined;
  return shot === undefined
    ? way
    : [...way, { name: named(shot), place: { kind: "shot", scene: scene.script, id: shot } }];
};

/** The page in front: where it is, what can be done with it, itself, and the cards about it. */
export const Sheet = (): ReactElement => {
  const studio = useStudio();
  const { movie, place, rail, show, open } = studio;
  const narrow = useNarrow();
  const { name, icon } = describe(studio, place);
  const parts = partsOf(studio, place);
  const row = alike(movie, place);
  const at = row.findIndex((one) => isSame(one, place));
  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <Page.Bar
        end={
          <>
            {at < 0 ? undefined : (
              <Steps
                of={things[place.kind].name}
                at={at + 1}
                count={row.length}
                hotkeys={["K", "J"]}
                onStep={(way) => {
                  turn(studio, way);
                }}
              />
            )}
            {parts.rail && !narrow ? (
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
        }
      >
        <Page.Crumb
          onClick={() => {
            open({ kind: "board" });
          }}
        >
          {movie.title}
        </Page.Crumb>
        {above(studio, place).map((step) => (
          <Page.Crumb
            key={step.name}
            onClick={() => {
              open(step.place);
            }}
          >
            {step.name}
          </Page.Crumb>
        ))}
        <Page.Crumb icon={icon}>{name}</Page.Crumb>
      </Page.Bar>
      {parts.tools}
      <Page.Body flush={isPicture(place)} rail={rail && !narrow ? parts.rail : undefined}>
        {parts.page}
      </Page.Body>
    </div>
  );
};
