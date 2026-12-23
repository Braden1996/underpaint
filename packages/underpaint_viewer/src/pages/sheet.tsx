import { IconButton, Page } from "@underpaint/design";
import type { ReactElement, ReactNode } from "react";

import { named } from "../desk.ts";
import { describe } from "../marks.tsx";
import { isPicture, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { Board } from "./board.tsx";
import { Brief, BriefRail } from "./brief.tsx";
import { KeyPage, KeyRail, KeySteps } from "./key.tsx";
import { PersonPage, PersonRail } from "./person.tsx";
import { Problems } from "./problems.tsx";
import { ShotPage, ShotRail } from "./shot.tsx";
import { ShotList } from "./shots.tsx";
import { StageRail, StageTools, TakeTools, Viewport } from "./viewport.tsx";

/** The page in front: where it is, what can be done with it, itself, and the cards about it. */
export const Sheet = (): ReactElement => {
  const studio = useStudio();
  const { place, desk, rail, show, open } = studio;
  const narrow = useNarrow();
  const { name, icon } = describe(studio, place);
  const beside = railOf(studio.place);
  const isInShot = place.kind === "key" ? desk.keys[place.at]?.shot : undefined;
  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <Page.Bar
        end={
          <>
            {place.kind === "key" ? <KeySteps at={place.at} /> : undefined}
            {beside && !narrow ? (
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
            open({ kind: "brief" });
          }}
        >
          {named(desk.scene.id)}
        </Page.Crumb>
        {isInShot === undefined ? undefined : (
          <Page.Crumb
            onClick={() => {
              open({ kind: "shot", id: isInShot });
            }}
          >
            {named(isInShot)}
          </Page.Crumb>
        )}
        <Page.Crumb icon={icon}>{name}</Page.Crumb>
      </Page.Bar>
      {place.kind === "stage" ? <StageTools /> : undefined}
      {place.kind === "take" ? <TakeTools /> : undefined}
      <Page.Body flush={isPicture(place)} rail={rail && !narrow ? beside : undefined}>
        {isPicture(place) ? <Viewport /> : <Reading />}
      </Page.Body>
    </div>
  );
};

const railOf = (place: ReturnType<typeof useStudio>["place"]): ReactNode => {
  switch (place.kind) {
    case "stage":
      return <StageRail />;
    case "shot":
      return <ShotRail id={place.id} />;
    case "key":
      return <KeyRail at={place.at} />;
    case "person":
      return <PersonRail id={place.id} />;
    case "brief":
      return <BriefRail />;
    default:
      return undefined;
  }
};

const Reading = (): ReactElement | undefined => {
  const { place } = useStudio();
  switch (place.kind) {
    case "board":
      return <Board />;
    case "shots":
      return <ShotList />;
    case "brief":
      return <Brief />;
    case "problems":
      return <Problems />;
    case "shot":
      return <ShotPage key={place.id} id={place.id} />;
    case "key":
      return <KeyPage at={place.at} />;
    case "person":
      return <PersonPage key={place.id} id={place.id} />;
    default:
      return undefined;
  }
};
