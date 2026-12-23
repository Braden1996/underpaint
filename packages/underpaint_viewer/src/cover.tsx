import { color } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type MouseEvent, type ReactElement, useEffect, useRef } from "react";

import { clock, named } from "./desk.ts";
import { keyAt, sceneAt, shotAt } from "./find.ts";
import type { Movie } from "./movie.ts";
import { type Spot, useNotes } from "./notes.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  cover: {
    position: "absolute",
    inset: 0,
    zIndex: 2,
    width: "100%",
    cursor: "crosshair",
    boxShadow: `inset 0 0 0 2px ${color.accent}`,
    outlineColor: color.accent,
  },
});

/** Lies over a picture while somebody picks the place of a note. */
export const Cover = ({ view }: { view: string }): ReactElement => {
  const { movie, player, notes } = useStudio();
  const cover = useRef<HTMLButtonElement>(null);
  useNotes(notes);
  useEffect(() => {
    const screen = cover.current?.parentElement;
    return screen ? notes.shows(screen, view) : undefined;
  }, [notes, view]);
  const click = (event: MouseEvent<HTMLButtonElement>): void => {
    const screen = cover.current?.parentElement;
    if (!screen) return;
    const box = screen.getBoundingClientRect();
    // The keyboard has no place, so it means the middle.
    const [x, y] =
      event.detail === 0
        ? [0.5, 0.5]
        : [(event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height];
    const spot = { view, time: player.time, across: x, down: y };
    void notes.write(spot, screen, wordsFor(movie, spot));
  };
  return (
    <button
      ref={cover}
      type="button"
      style={{ display: notes.placing ? undefined : "none" }}
      aria-label={`Note on ${view}`}
      onClick={click}
      {...stylex.props(styles.cover)}
    />
  );
};

/** What the plan says about a spot, for the agent that reads the note. */
const wordsFor = (movie: Movie, { view, time }: Spot): { label: string; detail: string } => {
  const scene = sceneAt(movie, time);
  const shot = shotAt(scene, time);
  const seen = shot.sights.filter(({ start, end }) => time >= start && time < end);
  const now = shot.deeds.filter((deed) => deed.start <= time && (deed.end ?? deed.start + 0.5) >= time);
  const detail = [
    `${scene.script}, shot ${shot.id}, ${(time - shot.start).toFixed(2)} s after it starts, key frame ${keyAt(scene, time) + 1}`,
    `Planned in the picture: ${seen.map(({ of }) => of).join(", ") || "nobody"}`,
    `Planned now: ${now.map((deed) => `${deed.who} ${deed.does}`).join("; ") || "nothing"}`,
  ];
  return {
    label: `${view}, ${scene.name}, ${named(shot.id)}, ${clock(time)}`,
    detail: detail.join(". ").slice(0, 480),
  };
};
