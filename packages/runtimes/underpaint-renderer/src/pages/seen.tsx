import { Avatar, Button, Card, Faces as CardFaces, Icon, Row, type Segment, Segments, Shelf } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { lasting, named, type Shot } from "../desk.ts";
import { keysOf } from "../find.ts";
import { Speaking, SubjectMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { faceOf } from "../faces.ts";
import { everything, isPerson, linesOf, type Scene, type Subject, total } from "../movie.ts";
import type { Being } from "../places.ts";
import { useMoment } from "../player.ts";
import type { Layout } from "../machine.ts";
import { reach, useStudio } from "../studio.ts";
import { press } from "../twice.ts";
import { ShotTile } from "./tiles.tsx";

const styles = stylex.create({
  measure: { display: "inline-flex", alignItems: "center", gap: "3px" },
  more: { paddingInline: space.s8, paddingBottom: space.s8 },
  tiles: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fill, minmax(124px, 1fr))",
    gap: space.s6,
    paddingInline: space.s8,
    paddingBottom: space.s8,
  },
});

/** As many as a card shows before somebody asks for the rest. */
const FEW = 12;

const LAYOUTS: readonly Segment<Layout>[] = [
  { value: "gallery", name: "Gallery", icon: "grid", tip: "Pictures beside each other" },
  { value: "list", name: "List", icon: "rows", tip: "One line for each" },
];

/** The switch between pictures and lines. A card has it in its head, at the right. */
export const LayoutSwitch = ({
  of,
  small = true,
}: {
  of: "board" | "shots" | "seen";
  small?: boolean;
}): ReactElement => {
  const { layouts, show } = useStudio();
  const change = (next: Layout): void => {
    show({
      layouts: {
        board: of === "board" ? next : layouts.board,
        shots: of === "shots" ? next : layouts.shots,
        seen: of === "seen" ? next : layouts.seen,
      },
    });
  };
  const now = of === "board" ? layouts.board : of === "shots" ? layouts.shots : layouts.seen;
  return <Segments label="Layout" of={LAYOUTS} value={now} small={small} onChange={change} />;
};

interface Present {
  one: Subject;
  seen: number;
  speaks: number;
}

/** Everybody and everything in these shots: the cast first, then extras, props and what dresses the set. */
const presentIn = (all: readonly Subject[], shots: readonly Shot[]): Present[] => {
  const present = all
    .map((one) => ({
      one,
      seen: total(shots.flatMap(({ sights }) => sights.filter(({ of }) => of === one.id))),
      speaks: isPerson(one) ? total(shots.flatMap((shot) => linesOf(shot, one.name))) : 0,
    }))
    .filter(({ seen, speaks }) => seen + speaks > 0);
  return (["cast", "extra", "prop", "dressing"] as const).flatMap((role) =>
    present.filter(({ one }) => one.role === role).toSorted((a, b) => b.seen - a.seen),
  );
};

/** Who and what is in these shots, each with a badge that says what they are to the movie. */
export const SeenCard = ({ title, of }: { title: string; of: readonly Shot[] }): ReactElement | undefined => {
  const { movie, layouts } = useStudio();
  const [isAll, showAll] = useState(false);
  const all = presentIn(everything(movie), of);
  const isShelf = Shelf.useShelf();
  if (all.length === 0) return undefined;
  const isCut = !isShelf && all.length > FEW + 1;
  const there = isAll || !isCut ? all : all.slice(0, FEW);
  const span = Shelf.across(all.length, layouts.seen === "gallery" ? CardFaces.EACH : undefined);
  return (
    <Card.Root title={title} end={<LayoutSwitch of="seen" />} span={span}>
      {layouts.seen === "gallery" ? (
        <CardFaces.Grid>
          {there.map((one) => (
            <SeenFace key={one.one.id} {...one} />
          ))}
        </CardFaces.Grid>
      ) : (
        <Card.Rows>
          {there.map((one) => (
            <SeenLine key={one.one.id} {...one} />
          ))}
        </Card.Rows>
      )}
      {isCut ? (
        <div {...stylex.props(styles.more)}>
          <Button
            small
            look="plain"
            onClick={() => {
              showAll(!isAll);
            }}
          >
            {isAll ? "Show fewer" : `Show all ${all.length}`}
          </Button>
        </div>
      ) : undefined}
    </Card.Root>
  );
};

const placeOf = (one: Subject): Being => ({ kind: isPerson(one) ? "person" : "prop", id: one.id });

const SeenFace = ({ one, seen }: Present): ReactElement => {
  const studio = useStudio();
  return (
    <About place={placeOf(one)}>
      <div>
        <CardFaces.One
          icon={<Avatar {...faceOf(one)} />}
          end={
            <>
              {isPerson(one) ? <Speaking of={one} /> : undefined}
              {lasting(seen)}
            </>
          }
          onClick={(event) => {
            reach(studio, placeOf(one), event);
          }}
        >
          {one.name}
        </CardFaces.One>
      </div>
    </About>
  );
};

const SeenLine = ({ one, seen, speaks }: Present): ReactElement => {
  const studio = useStudio();
  return (
    <About place={placeOf(one)}>
      <Row.Root>
        <Row.Lead>
          <SubjectMark of={one} />
        </Row.Lead>
        <Row.Title
          onClick={(event) => {
            reach(studio, placeOf(one), event);
          }}
        >
          {one.name}
        </Row.Title>
        {isPerson(one) ? <Speaking of={one} /> : undefined}
        <Row.End>
          {speaks > 0 ? <Measure icon="line" of={speaks} label="speaking" /> : undefined}
          <Measure icon="eye" of={seen} label="in the picture" />
        </Row.End>
      </Row.Root>
    </About>
  );
};

const Measure = (props: { icon: "eye" | "line"; of: number; label: string }): ReactElement => (
  <span title={`${lasting(props.of)} ${props.label}`} {...stylex.props(styles.measure)}>
    <Icon name={props.icon} size={12} />
    {lasting(props.of)}
  </span>
);

/** The shots of a scene. A press plays one of them. */
export const ShotsCard = ({ scene }: { scene: Scene }): ReactElement => {
  const { layouts } = useStudio();
  const isShelf = Shelf.useShelf();
  return (
    <Card.Root
      title={`Shots in ${scene.name}`}
      end={isShelf ? undefined : <LayoutSwitch of="shots" />}
      span={Shelf.across(scene.shots.length)}
    >
      {layouts.shots === "gallery" && !isShelf ? (
        <div {...stylex.props(styles.tiles)}>
          {scene.shots.map((shot) => (
            <ShotTile key={shot.id} scene={scene} shot={shot} />
          ))}
        </div>
      ) : (
        <Card.Rows>
          {scene.shots.map((shot) => (
            <ShotLine key={shot.id} scene={scene} shot={shot} />
          ))}
        </Card.Rows>
      )}
    </Card.Root>
  );
};

const ShotLine = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => {
  const studio = useStudio();
  const now = useMoment(studio.player, (time) => time >= shot.start && time < shot.end);
  const place = { kind: "shot", scene: scene.script, id: shot.id } as const;
  return (
    <About place={place}>
      <Row.Root current={now}>
        <Row.Thumb src={scene.thumbs.at(keysOf(scene, shot.id).at(0) ?? 0)} />
        <Row.Title
          onClick={(event) => {
            press(studio, place, event);
          }}
        >
          {named(shot.id)}
        </Row.Title>
        <Row.End>{lasting(shot.end - shot.start)}</Row.End>
      </Row.Root>
    </About>
  );
};
