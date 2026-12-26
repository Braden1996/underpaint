import { Popover, Text } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { named, type Shot } from "./desk.ts";
import type { Scene } from "./movie.ts";
import { useStudio } from "./studio.ts";
import { isIn, shareIn, styles, Track, type TrackProps, wideIn } from "./track.tsx";

const own = stylex.create({
  card: { display: "flex", flexDirection: "column", gap: space.s8, padding: space.s4 },
  /** The filled part of a shot is the part of its look that is decided. */
  fill: { position: "absolute", left: 0, top: 0, bottom: 0, backgroundColor: color.fillOver },
  over: { position: "relative", fontVariantNumeric: "tabular-nums" },
});

const sentence = (words: string): string => `${words.charAt(0).toUpperCase()}${words.slice(1)}`;

/** Things that the card names. The others come up once these are settled. */
const MOST = 3;

/** How far the look of each shot is decided. A press says what to settle first. */
export const LookTrack = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const { movie } = useStudio();
  return (
    <Track height={28} name={<span {...stylex.props(styles.name)}>Look</span>}>
      {movie.scenes.flatMap((scene) =>
        scene.shots.flatMap((shot) =>
          isIn(of, shot.start, shot.end - 0.01)
            ? [<Score key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} of={of} zoom={zoom} />]
            : [],
        ),
      )}
    </Track>
  );
};

const Score = ({ scene, shot, of, zoom }: TrackProps & { scene: Scene; shot: Shot; zoom: number }): ReactElement => {
  const [open, turn] = useState(false);
  const found = scene.look.shots.find((one) => one.shot === shot.id);
  const score = Math.round(found?.score ?? 0);
  const gaps = scene.look.gaps.filter(({ shots }) => shots.includes(shot.id));
  const wide = wideIn(of, shot.end - shot.start);
  const label = `The look of ${named(shot.id)} is ${score} of 100 decided`;
  return (
    <Popover.Root open={open} onOpenChange={turn}>
      <Popover.Trigger>
        <button
          type="button"
          title={label}
          aria-label={label}
          onClick={() => {
            turn(!open);
          }}
          {...stylex.props(
            styles.block,
            styles.bed,
            styles.at(shareIn(of, shot.start)),
            styles.wide(wide),
            styles.down(4),
          )}
        >
          <i {...stylex.props(own.fill, styles.exactly(score / 100))} />
          {wide * zoom > 0.03 ? <span {...stylex.props(own.over)}>{score}</span> : undefined}
        </button>
      </Popover.Trigger>
      <Popover.Content>
        <div {...stylex.props(own.card)}>
          <Text look="strong">{label}</Text>
          <Text look="note">
            {found?.parts.map(([part, points]) => `${named(part)} ${Math.round(points)}`).join(", ")}
          </Text>
          {gaps.slice(0, MOST).map(({ message, fix }) => (
            <div key={message}>
              <Text>{sentence(message)}</Text>
              <Text look="note">{sentence(fix)}</Text>
            </div>
          ))}
          {gaps.length === 0 ? <Text>Light, materials, place and depth are all decided.</Text> : undefined}
        </div>
      </Popover.Content>
    </Popover.Root>
  );
};
