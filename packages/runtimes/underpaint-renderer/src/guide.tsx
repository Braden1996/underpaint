import { Button, Icon, type IconName, Popover, Text } from "@underpaint/design";
import { corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { begin } from "./begin.ts";
import { type Choice, type Likeness, named, type Shot, type Shown } from "./desk.ts";
import { GroupName } from "./groups.tsx";
import type { Character, Scene } from "./movie.ts";
import { useMoment } from "./player.ts";
import { useStudio } from "./studio.ts";
import { isIn, LANE, shareIn, styles, Track, type TrackProps, wideIn } from "./track.tsx";

const own = stylex.create({
  card: { display: "flex", flexDirection: "column", gap: space.s8, padding: space.s4 },
  row: { display: "flex", flexWrap: "wrap", gap: space.s4 },
  /** Where Underpaint makes somebody soft for a moment. */
  soft: {
    position: "absolute",
    top: 0,
    bottom: 0,
    borderRadius: corner.small,
    backgroundImage: "repeating-linear-gradient(120deg, currentColor 0 1px, transparent 1px 5px)",
    opacity: 0.35,
    pointerEvents: "none",
  },
});

/** What each shape is good for, in the words of the card. */
const SHAPES: Record<Likeness, { name: string; icon: IconName; means: string }> = {
  box: { name: "Box", icon: "box", means: "Only place and size. For fights, falls and rescues." },
  blob: { name: "Blob", icon: "blob", means: "A head shows which way they look. For talk and calm moves." },
  body: { name: "Body", icon: "person", means: "Arms and legs. The film copies this pose, stiffness and all." },
};
const LIKENESSES = ["box", "blob", "body"] as const;
const BLURS = [0, 0.25, 0.5, 0.75, 1] as const;
const REACHES = [
  { reach: "shot", name: "This shot" },
  { reach: "scene", name: "This scene" },
  { reach: "film", name: "Whole film" },
] as const;

interface Piece {
  scene: Scene;
  shot: Shot;
  shown: Shown;
  person: Character;
  lane: number;
}

const percent = (blur: number): string => `${Math.round(blur * 100)}%`;

const wordsOf = ({ shape, blur, blurByHand }: Shown): string =>
  blurByHand && blur > 0 ? `${SHAPES[shape].name}, ${percent(blur)} soft` : SHAPES[shape].name;

/** What the guide film shows of everybody, shot by shot. Folded it is one line of colours, and unfolded a press changes one. */
export const GuideTrack = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement | undefined => {
  const { movie, folded } = useStudio();
  const isFolded = folded.has("guide");
  const pieces = movie.scenes.flatMap((scene) =>
    scene.shots.flatMap((shot) => {
      if (!isIn(of, shot.start, shot.end - 0.01)) return [];
      // The same person keeps the same height in every shot, as far as those above them are there too.
      const here = movie.cast.flatMap((person) => {
        const shown = scene.shown.find((one) => one.who === person.id && one.shot === shot.id);
        return shown ? [{ person, shown }] : [];
      });
      return here.map((one, lane): Piece => ({ person: one.person, shown: one.shown, scene, shot, lane }));
    }),
  );
  if (pieces.length === 0) return undefined;
  const lanes = Math.max(...pieces.map(({ lane }) => lane + 1));
  return (
    <Track
      height={isFolded ? 30 : lanes * LANE + 6}
      name={<GroupName of="guide" name="Guide" count={new Set(pieces.map(({ person }) => person.id)).size} />}
    >
      {pieces.map((piece) => {
        const key = `${piece.scene.script} ${piece.shot.id} ${piece.person.id}`;
        return isFolded ? (
          <Stripe key={key} {...piece} of={of} lanes={lanes} />
        ) : (
          <Block key={key} {...piece} of={of} zoom={zoom} />
        );
      })}
    </Track>
  );
};

const Stripe = ({ shot, person, shown, lane, lanes, of }: Piece & TrackProps & { lanes: number }): ReactElement => (
  <i
    title={`${person.name}: ${wordsOf(shown)}`}
    {...stylex.props(
      styles.sight,
      styles.at(shareIn(of, shot.start)),
      styles.wide(wideIn(of, shot.end - shot.start)),
      styles.down(5 + (lane * 20) / lanes),
      styles.high(Math.max(1, 20 / lanes - 1)),
      styles.hue(person.hue),
    )}
  />
);

const Block = (props: Piece & TrackProps & { zoom: number }): ReactElement => {
  const { scene, shot, person, shown, lane, of, zoom } = props;
  const { player } = useStudio();
  const [open, turn] = useState(false);
  const now = useMoment(player, (time) => time >= shot.start && time < shot.end);
  const long = shot.end - shot.start;
  const from = scene.scene.shots.find(({ id }) => id === shot.id)?.from ?? 0;
  const byHand = shown.shapeByHand || shown.blurByHand;
  const label = `${person.name} in ${named(shot.id)}: ${wordsOf(shown)}${byHand ? ", by hand" : ""}. ${shown.why}`;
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
            styles.at(shareIn(of, shot.start)),
            styles.wide(wideIn(of, long)),
            styles.down(lane * LANE + 5),
            styles.deed(person.hue),
            (now || open) && styles.lit(person.hue),
          )}
        >
          {shown.soft.map(([start, end]) => (
            <i
              key={start}
              {...stylex.props(
                own.soft,
                styles.at(Math.max(0, (start - from) / long)),
                styles.exactly((Math.min(end, from + long) - Math.max(start, from)) / long),
              )}
            />
          ))}
          <Icon name={SHAPES[shown.shape].icon} size={12} />
          {wideIn(of, long) * zoom > 0.07 ? (
            <span {...stylex.props(styles.does)}>
              {`${person.name}, ${wordsOf(shown).toLowerCase()}${byHand ? " (set)" : ""}`}
            </span>
          ) : undefined}
        </button>
      </Popover.Trigger>
      <Popover.Content>
        <GuideCard scene={scene} shot={shot} person={person} shown={shown} />
      </Popover.Content>
    </Popover.Root>
  );
};

/** What the guide shows of somebody, why, and the buttons that change it. */
const GuideCard = ({ scene, shot, person, shown }: Omit<Piece, "lane">): ReactElement => {
  const { choose } = useStudio();
  const [reach, aim] = useState<Choice["reach"]>("shot");
  const [fault, tell] = useState<string>();
  const set = (what: Choice["set"]): void => {
    if (!choose) return;
    tell(undefined);
    const choice = { scene: scene.script, shot: shot.id, who: person.id, reach, set: what };
    begin(
      choose(choice).catch((error: unknown) => {
        tell(error instanceof Error ? error.message : String(error));
      }),
    );
  };
  return (
    <div {...stylex.props(own.card)}>
      <Text look="strong">{`${person.name} in ${named(shot.id)}`}</Text>
      <Text look="note">{`${wordsOf(shown)}: ${shown.why}. ${SHAPES[shown.shape].means}`}</Text>
      {choose ? (
        <>
          <div role="group" aria-label="Where it counts" {...stylex.props(own.row)}>
            {REACHES.map((one) => (
              <Button
                key={one.reach}
                small
                look="plain"
                pressed={reach === one.reach}
                onClick={() => {
                  aim(one.reach);
                }}
              >
                {one.name}
              </Button>
            ))}
          </div>
          <Text look="strong">Shape</Text>
          <div role="group" aria-label="Shape" {...stylex.props(own.row)}>
            <Button
              small
              pressed={!shown.shapeByHand}
              onClick={() => {
                set({ shape: null });
              }}
            >
              Auto
            </Button>
            {LIKENESSES.map((shape) => (
              <Button
                key={shape}
                small
                icon={SHAPES[shape].icon}
                pressed={shown.shapeByHand && shown.shape === shape}
                onClick={() => {
                  set({ shape });
                }}
              >
                {SHAPES[shape].name}
              </Button>
            ))}
          </div>
          <Text look="strong">Blur</Text>
          <div role="group" aria-label="Blur" {...stylex.props(own.row)}>
            <Button
              small
              pressed={!shown.blurByHand}
              onClick={() => {
                set({ blur: null });
              }}
            >
              Auto
            </Button>
            {BLURS.map((blur) => (
              <Button
                key={blur}
                small
                pressed={shown.blurByHand && Math.abs(shown.blur - blur) < 0.01}
                onClick={() => {
                  set({ blur });
                }}
              >
                {blur === 0 ? "Sharp" : percent(blur)}
              </Button>
            ))}
          </div>
        </>
      ) : undefined}
      {fault === undefined ? undefined : <Text look="note">{fault}</Text>}
    </div>
  );
};
