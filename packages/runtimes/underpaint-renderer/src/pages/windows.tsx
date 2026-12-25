import { IconButton, Steps, Text, Window } from "@underpaint/design";
import { type ReactElement, useMemo, useState } from "react";

import { things } from "../kinds.ts";
import { describe } from "../marks.tsx";
import { itemOf } from "../library.ts";
import { everything } from "../movie.ts";
import { alike, beside, isSame, type Windowed } from "../places.ts";
import { scopeIn, type Studio, StudioContext, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { EntryWindow } from "./entry.tsx";
import { FilmName, FilmWindow } from "./film.tsx";
import { SubjectWindow } from "./subject.tsx";
import { ViewTools } from "./tools.tsx";

/** Windows that are drawn: the one in front, and the edges of those behind it. */
const DEEP = 3;

/**
 * Everything that opens over the desk: scenes, shots, takes, people and things. What is opened from a window lies over it,
 * and the one behind looks out at the top. So whoever goes from a shot to a person, and from there to a prop, sees the way
 * back all the time.
 */
export const Windows = (): ReactElement => {
  const studio = useStudio();
  const { windows, send } = studio;
  // What it showed stays in it while it closes.
  const [last, keep] = useState(windows);
  if (windows.length > 0 && windows !== last) keep(windows);
  const isOpen = windows.length > 0;
  const all = isOpen ? windows : last;
  const front = all.at(-1);
  return (
    <Window.Pile
      open={isOpen}
      label={front ? describe(studio, front).name : ""}
      onClose={() => {
        send({ type: "close" });
      }}
    >
      {[...all.entries()].map(([at, place]) =>
        all.length - at > DEEP ? undefined : <One key={`level ${at}`} place={place} at={at} of={all.length} />,
      )}
    </Window.Pile>
  );
};

interface OneProps {
  place: Windowed;
  /** Its place in the pile, from the lowest at 0. */
  at: number;
  of: number;
}

const One = ({ place, at, of }: OneProps): ReactElement => {
  const studio = useStudio();
  const { movie, send } = studio;
  const inside = useMemo(
    (): Studio => ({ ...studio, scope: scopeIn(place), chosen: undefined, level: at + 1 }),
    [studio, place, at],
  );
  const narrow = useNarrow();
  const { name, icon } = describe(studio, place);
  const row = alike(movie, place);
  const isFilm = place.kind === "scene" || place.kind === "shot" || place.kind === "take";
  const item = place.kind === "entry" ? itemOf(movie, place.id) : undefined;
  const subject = isFilm || item ? undefined : everything(movie).find(({ id }) => id === place.id);
  return (
    <StudioContext value={inside}>
      <Window.Root
        label={name}
        deep={of - at - 1}
        onFront={() => {
          send({ type: "front", at });
        }}
      >
        <Window.Head
          end={
            <>
              {isFilm && !narrow ? <ViewTools /> : undefined}
              {row.length < 2 ? undefined : (
                <Steps
                  of={things[place.kind].name}
                  at={row.findIndex((one) => isSame(one, place)) + 1}
                  count={row.length}
                  {...(place.kind === "scene" ? {} : { hotkeys: ["K", "J"] as const })}
                  onStep={(way) => {
                    const next = beside(movie, place, way);
                    if (next) send({ type: "turn", place: next });
                  }}
                />
              )}
              <IconButton
                icon="close"
                label={of > 1 ? "Close, and go back" : "Close"}
                hotkey="Esc"
                onClick={() => {
                  send({ type: "close" });
                }}
              />
            </>
          }
        >
          {icon}
          {isFilm ? (
            <FilmName place={place} />
          ) : (
            <Text as="h2" look="strong" cut>
              {name}
            </Text>
          )}
        </Window.Head>
        {isFilm && narrow ? (
          <Window.Tabs>
            <ViewTools />
          </Window.Tabs>
        ) : undefined}
        {isFilm ? <FilmWindow place={place} /> : undefined}
        {item ? <EntryWindow key={item.id} of={item} /> : undefined}
        {subject ? <SubjectWindow key={subject.id} of={subject} /> : undefined}
      </Window.Root>
    </StudioContext>
  );
};
