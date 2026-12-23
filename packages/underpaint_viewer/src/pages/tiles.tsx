import { IconButton, Span, Text, Tile } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { type Deed, lasting, named, type Shot } from "../desk.ts";
import { CraftMark, Faces, ShotMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { keysOf } from "../find.ts";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { facesIn } from "../states.ts";
import { howOf, playAlone, useStudio } from "../studio.ts";

const styles = stylex.create({
  bar: { paddingInline: space.s12, paddingTop: space.s8 },
  gist: { display: "flex", alignItems: "flex-start", gap: space.s6 },
});

const WEIGHT = ["blocking", "performance", "business", "dialogue"];

/** The one thing that a reader has to know about a shot: a line, or else what somebody does with a thing. */
const gistOf = ({ deeds }: Shot): Deed | undefined =>
  deeds.toSorted((a, b) => WEIGHT.indexOf(b.craft) - WEIGHT.indexOf(a.craft)).at(0);

/** A shot over its own seconds: who speaks when, and its key frames. */
export const ShotBar = ({ scene, shot, about }: { scene: Scene; shot: Shot; about?: string }): ReactElement => {
  const { movie } = useStudio();
  const share = (time: number): number => (time - shot.start) / (shot.end - shot.start);
  const hueOf = (name: string): number | undefined => movie.cast.find((one) => one.name === name)?.hue;
  const seen = shot.sights.filter(({ of }) => of === about);
  const lines = shot.deeds.filter(({ craft }) => craft === "dialogue");
  const hue = movie.cast.find(({ id }) => id === about)?.hue;
  return (
    <Span.Root label={`${lines.length} spoken lines, ${keysOf(scene, shot.id).length} key frames`}>
      {seen.map(({ start, end }) => (
        <Span.Part key={start} from={share(start)} to={share(end)} hue={hue} />
      ))}
      {lines.map(({ who, start, end = start + 1 }) => (
        <Span.Part key={`${who} ${start}`} from={share(start)} to={Math.min(1, share(end))} hue={hueOf(who)} loud />
      ))}
      {about === undefined
        ? keysOf(scene, shot.id).map((at) => <Span.Mark key={at} at={share(scene.keys.at(at)?.film ?? 0)} />)
        : undefined}
    </Span.Root>
  );
};

interface Props {
  scene: Scene;
  shot: Shot;
  /** Marks when this person or thing is in the picture. */
  about?: string;
}

/** A shot as a card of the storyboard. The pointer turns its key frames over. */
export const ShotTile = ({ scene, shot, about }: Props): ReactElement => {
  const studio = useStudio();
  const [share, point] = useState<number>();
  const now = useMoment(studio.player, (time) => time >= shot.start && time < shot.end);
  const keys = keysOf(scene, shot.id);
  const at = keys.at(Math.min(keys.length - 1, Math.floor((share ?? 0) * keys.length)));
  const [wide, high] = scene.scene.picture;
  const plan = scene.scene.shots.find(({ id }) => id === shot.id);
  const gist = gistOf(shot);
  const place = { kind: "shot", scene: scene.script, id: shot.id } as const;
  return (
    <About place={place}>
      <Tile.Root now={now} onPoint={point}>
        <Tile.Picture src={at === undefined ? undefined : scene.thumbs.at(at)} shape={wide / high} />
        <Tile.Over>
          <IconButton
            icon="play"
            label="Play this shot alone"
            small
            look="floating"
            onClick={() => {
              playAlone(studio, place);
            }}
          />
        </Tile.Over>
        <div {...stylex.props(styles.bar)}>
          <ShotBar scene={scene} shot={shot} {...(about === undefined ? {} : { about })} />
        </div>
        <Tile.Words>
          <Tile.Meta>
            <Text as="span" look="time">
              {`${scene.number}.${scene.shots.indexOf(shot) + 1}`}
            </Text>
            <Text as="span" look="time">
              {lasting(shot.end - shot.start)}
            </Text>
          </Tile.Meta>
          <Tile.Title
            icon={<ShotMark scene={scene} shot={shot} />}
            onClick={(event) => {
              studio.open(place, howOf(event));
            }}
          >
            {named(shot.id)}
          </Tile.Title>
          {gist ? (
            <div {...stylex.props(styles.gist)}>
              <CraftMark of={gist.craft} />
              <Text look="note" lines={2}>
                {gist.line === undefined ? `${gist.who} ${gist.does}` : `${gist.who}: “${gist.line}”`}
              </Text>
            </div>
          ) : undefined}
          <Tile.Foot>
            <Faces of={facesIn(scene, shot)} />
            <Text as="span" look="time">
              {`${named(plan?.size ?? "")}, ${plan?.lens ?? 35} mm`}
            </Text>
          </Tile.Foot>
        </Tile.Words>
      </Tile.Root>
    </About>
  );
};
