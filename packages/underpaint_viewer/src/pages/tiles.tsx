import { IconButton, Span, Status, Text, Tile } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { clock, type Deed, lasting, named, type Shot } from "../desk.ts";
import { keysOf } from "../find.ts";
import { CraftMark, Faces, KeyMark, KeyPeek } from "../marks.tsx";
import { About } from "../menus.tsx";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { facesIn, stateOf } from "../states.ts";
import { howOf, isAt, reach, useStudio } from "../studio.ts";

const styles = stylex.create({
  bar: { paddingInline: space.s8, paddingBlock: space.s6 },
  gist: { display: "flex", alignItems: "flex-start", gap: space.s6 },
});

/** From this width on, a tile has room for words of its own. */
const ROOMY = 250;

const WEIGHT = ["blocking", "performance", "business", "dialogue"];

/** The one thing that a reader has to know about a shot: a line, or else what somebody does with a thing. */
const gistOf = ({ deeds }: Shot): Deed | undefined =>
  deeds.toSorted((a, b) => WEIGHT.indexOf(b.craft) - WEIGHT.indexOf(a.craft)).at(0);

/** What happens in a shot, in one line. */
export const Gist = ({ of, lines = 1 }: { of: Shot; lines?: number }): ReactElement | undefined => {
  const gist = gistOf(of);
  if (!gist) return undefined;
  return (
    <div {...stylex.props(styles.gist)}>
      <CraftMark of={gist.craft} />
      <Text look="note" lines={lines}>
        {gist.line === undefined ? `${gist.who} ${gist.does}` : `${gist.who}: “${gist.line}”`}
      </Text>
    </div>
  );
};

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
  /** The least width that the tiles around it have. */
  least?: number;
}

/** A shot as its picture. The pointer turns its key frames over, and a press plays it. */
export const ShotTile = ({ scene, shot, about, least = 0 }: Props): ReactElement => {
  const studio = useStudio();
  const [share, point] = useState<number>();
  const now = useMoment(studio.player, (time) => time >= shot.start && time < shot.end);
  const keys = keysOf(scene, shot.id);
  const at = keys.at(Math.min(keys.length - 1, Math.floor((share ?? 0) * keys.length)));
  const [wide, high] = scene.scene.picture;
  const plan = scene.scene.shots.find(({ id }) => id === shot.id);
  const state = stateOf(scene, shot);
  const place = { kind: "shot", scene: scene.script, id: shot.id } as const;
  return (
    <About place={place}>
      <Tile.Root now={now} onPoint={point}>
        <Tile.Over>
          <IconButton
            icon="arrow-right"
            label="Open its page"
            small
            look="floating"
            onClick={(event) => {
              studio.open(place, howOf(event));
            }}
          />
        </Tile.Over>
        <Tile.Labelled
          picture={<Tile.Picture src={at === undefined ? undefined : scene.thumbs.at(at)} shape={wide / high} />}
          {...(state.progress === "waiting" ? {} : { icon: <Status of={state.progress} share={state.share} /> })}
          end={lasting(shot.end - shot.start)}
          onClick={(event) => {
            reach(studio, place, event);
          }}
        >
          {named(shot.id)}
        </Tile.Labelled>
        <div {...stylex.props(styles.bar)}>
          <ShotBar scene={scene} shot={shot} {...(about === undefined ? {} : { about })} />
        </div>
        {least < ROOMY ? undefined : (
          <Tile.Words>
            <Gist of={shot} lines={2} />
            <Tile.Foot>
              <Faces of={facesIn(scene, shot)} />
              <Text as="span" look="time">
                {`${named(plan?.size ?? "")}, ${plan?.lens ?? 35} mm`}
              </Text>
            </Tile.Foot>
          </Tile.Words>
        )}
      </Tile.Root>
    </About>
  );
};

/** A key frame as its picture, with the reason on it. The rest of it is in a card that comes with the pointer. */
export const KeyTile = ({ scene, at }: { scene: Scene; at: number }): ReactElement | undefined => {
  const studio = useStudio();
  const key = scene.keys.at(at);
  const now = useMoment(studio.player, (time) => key !== undefined && isAt(time, key.film));
  if (!key) return undefined;
  const [wide, high] = scene.scene.picture;
  const place = { kind: "key", scene: scene.script, at } as const;
  return (
    <About place={place}>
      <Tile.Root now={now}>
        <KeyPeek scene={scene} at={at}>
          <div>
            <Tile.Labelled
              picture={<Tile.Picture src={scene.thumbs.at(at)} shape={wide / high} />}
              icon={<KeyMark of={key} size={12} />}
              end={clock(key.film)}
              onClick={(event) => {
                // In the window over the desk the film is already here.
                if (studio.cinema && howOf(event) === "here") studio.seek(key.film);
                else reach(studio, place, event);
              }}
            >
              {key.why}
            </Tile.Labelled>
          </div>
        </KeyPeek>
      </Tile.Root>
    </About>
  );
};

export const KeyTiles = ({ scene, of }: { scene: Scene; of: readonly number[] }): ReactElement => (
  <Tile.Grid least={150}>
    {of.map((at) => (
      <KeyTile key={at} scene={scene} at={at} />
    ))}
  </Tile.Grid>
);
