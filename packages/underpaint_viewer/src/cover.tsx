import { type MouseEvent, type ReactNode, useEffect, useRef } from "react";

import { clock, type Desk, keyAt, named, shotAt } from "./desk.ts";
import { type Notes, type Spot, useNotes } from "./notes.ts";
import type { Player } from "./player.ts";
import { boxOf, poseAt } from "./pose.ts";

interface Props {
  desk: Desk;
  player: Player;
  notes: Notes;
  view: string;
}

/** Lies over a picture while somebody picks the place of a note. */
export const Cover = ({ desk, player, notes, view }: Props): ReactNode => {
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
    void notes.write(spot, screen, wordsFor(desk, spot));
  };
  return (
    <button
      ref={cover}
      type="button"
      className="cover"
      hidden={!notes.placing}
      aria-label={`Note on ${view}`}
      onClick={click}
    />
  );
};

/** What the plan says about a spot, for the agent that reads the note. */
const wordsFor = (desk: Desk, { view, time }: Spot): { label: string; detail: string } => {
  const shot = shotAt(desk, time);
  const pose = poseAt(shot, time);
  const [wide, high] = desk.scene.picture;
  const seen = desk.people.filter((_, index) => boxOf(pose.people[index] ?? [], pose.camera, wide / high));
  const now = shot.deeds.filter((deed) => deed.start <= time && (deed.end ?? deed.start + 0.5) >= time);
  const detail = [
    `Shot ${shot.id}, ${(time - shot.start).toFixed(2)} s after it starts, key frame ${keyAt(desk, time) + 1}`,
    `Planned in the picture: ${seen.map((person) => person.id).join(", ") || "nobody"}`,
    `Planned now: ${now.map((deed) => `${deed.who} ${deed.does}`).join("; ") || "nothing"}`,
  ];
  return { label: `${view}, ${named(shot.id)}, ${clock(time)}`, detail: detail.join(". ").slice(0, 480) };
};
