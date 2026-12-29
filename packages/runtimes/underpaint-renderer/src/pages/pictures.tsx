import { Status, Tile } from "@underpaint/design";
import { type ReactElement, useEffect, useState } from "react";

import { entries, jobs } from "../kinds.ts";
import { drawnIn, type EntryKind, type Reference, type Shows, type Way } from "../library.ts";
import { useStudio } from "../studio.ts";

/** Across by up. The drawings of people have this shape too, so nothing of them is cut off. */
export const SHAPES: Record<EntryKind, number> = { character: 3 / 5, extras: 3 / 5, prop: 1, set: 16 / 9 };
/** The least width of a tile, in pixels. */
export const LEAST: Record<EntryKind, number> = { character: 138, extras: 138, prop: 138, set: 260 };

/** Which of the four sides of a drawing tells most about a picture that is missing: front, half from the front, side, back. */
const SIDES: Record<Shows, number> = {
  face: 1 / 3,
  whole: 0,
  back: 1,
  detail: 1 / 3,
  place: 0.5,
  sky: 0.5,
  frame: 0.5,
};

/** The grey drawing from the scenes, as long as there is no finished picture. */
export const Drawing = ({
  ways,
  kind,
  shows,
}: {
  ways: readonly Way[];
  kind: EntryKind;
  shows: Shows;
}): ReactElement => {
  const { movie, sheet } = useStudio();
  const [found, find] = useState<string>();
  const drawn = drawnIn(movie, ways);
  const portrait = kind === "set" ? undefined : drawn?.scene.portraits.find(({ of }) => of === drawn.id);
  const scene = drawn?.scene.script ?? "";
  const { of, sheet: file } = portrait ?? {};
  useEffect(() => {
    if (of === undefined || file === undefined) return undefined;
    let late = false;
    const read = async (): Promise<void> => {
      const next = await sheet({ scene, sheet: file }, of);
      if (!late) find(next);
    };
    void read().catch(() => undefined);
    return () => {
      late = true;
    };
  }, [sheet, scene, of, file]);
  const src = kind === "set" ? drawn?.scene.stills.at(0) : found;
  const { icon } = entries[kind];
  return (
    <Tile.Picture
      src={src}
      shape={SHAPES[kind]}
      at={kind === "set" ? 0.5 : SIDES[shows]}
      bare={kind !== "set"}
      icon={icon}
    />
  );
};

const open = (file: string): void => {
  window.open(file, "_blank", "noopener");
};

/** One finished picture, with its job. A press opens the file. */
export const Finished = ({ of, shape }: { of: Reference; shape: number }): ReactElement => (
  <Tile.Root>
    <Tile.Labelled
      picture={<Tile.Picture src={of.file} shape={shape} />}
      icon={<Status of={of.chosen === true ? "done" : "waiting"} />}
      end={of.chosen === true ? undefined : "a try"}
      onClick={() => {
        open(of.file);
      }}
    >
      {of.note ?? jobs[of.shows]}
    </Tile.Labelled>
  </Tile.Root>
);

/** Finished pictures of a place, a sky or a style beside each other. */
export const Frames = ({ of }: { of: readonly Reference[] | undefined }): ReactElement | undefined =>
  of === undefined || of.length === 0 ? undefined : (
    <Tile.Grid least={200}>
      {of.map((picture) => (
        <Finished key={picture.file} of={picture} shape={16 / 9} />
      ))}
    </Tile.Grid>
  );
