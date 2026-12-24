import { Card, Icon, Row, Shelf } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useMemo } from "react";

import { clock, type Heard, heardAs, named, type Shot } from "./desk.ts";
import { GroupName } from "./groups.tsx";
import { lay } from "./lanes.ts";
import type { Scene } from "./movie.ts";
import { useMoment } from "./player.ts";
import { useStudio } from "./studio.ts";
import { isIn, LANE, shareIn, styles, Track, type TrackProps, wideIn } from "./track.tsx";

/** What is heard besides the lines. Folded it is one line of low and high bars, and unfolded every sound has its words. */
export const Sounds = ({ of }: TrackProps): ReactElement | undefined => {
  const { movie, folded, loud, show } = useStudio();
  const [from, to] = of;
  const isFolded = folded.has("sounds");
  const all = useMemo(
    () => movie.scenes.flatMap(({ sounds }) => sounds).filter(({ start, end }) => isIn([from, to], start, end - 0.01)),
    [movie, from, to],
  );
  const laid = useMemo(() => (isFolded ? [] : lay(all, to)), [all, to, isFolded]);
  if (all.length === 0) return undefined;
  const lanes = Math.max(1, ...laid.map(({ lane }) => lane + 1));
  return (
    <Track
      height={isFolded ? 30 : lanes * LANE + 6}
      name={<GroupName of="sounds" name="Sounds" count={all.length} />}
      eye={{
        of: "sounds",
        icon: "sound",
        off: !loud,
        onChange: () => {
          show({ loud: !loud });
        },
      }}
    >
      {isFolded
        ? all.map((sound) => <Bar key={`${sound.start} ${heardAs(sound)}`} sound={sound} of={of} />)
        : laid.map(({ what, lane }) => (
            <Block key={`${what.start} ${heardAs(what)}`} sound={what} of={of} top={lane * LANE + 5} />
          ))}
    </Track>
  );
};

/** Pixels of a bar in the folded line: the louder, the higher. */
const HIGH = { bed: 5, main: 12, peak: 20 } as const;

const Bar = ({ sound, of }: TrackProps & { sound: Heard }): ReactElement => {
  const { player, seek } = useStudio();
  const { start, end, level } = sound;
  const now = useMoment(player, (time) => time >= start && time < end);
  return (
    <button
      type="button"
      title={named(heardAs(sound))}
      onClick={() => {
        seek(start);
      }}
      {...stylex.props(
        styles.bar,
        styles.high(HIGH[level]),
        styles.at(shareIn(of, start)),
        styles.exactly(wideIn(of, end - start)),
        now && styles.barNow,
      )}
    />
  );
};

const Block = ({ sound, of, top }: TrackProps & { sound: Heard; top: number }): ReactElement => {
  const { player, seek } = useStudio();
  const { start, end, level, how } = sound;
  const now = useMoment(player, (time) => time >= start && time < end);
  return (
    <button
      type="button"
      title={how ?? named(heardAs(sound))}
      onClick={() => {
        seek(start);
      }}
      {...stylex.props(
        styles.block,
        styles.at(shareIn(of, start)),
        styles.wide(wideIn(of, end - start)),
        styles.down(top),
        styles[level],
        now && styles.heard,
      )}
    >
      <span {...stylex.props(styles.does)}>{heardAs(sound)}</span>
    </button>
  );
};

/** What is heard during these shots, and when. A press goes to that second. */
export const SoundsCard = ({ scene, of }: { scene: Scene; of: readonly Shot[] }): ReactElement | undefined => {
  const [from, to] = [of.at(0)?.start ?? 0, of.at(-1)?.end ?? 0];
  const sounds = scene.sounds.filter(({ start, end }) => start < to - 0.01 && end > from + 0.01);
  if (sounds.length === 0) return undefined;
  return (
    <Card.Root title="Sound" span={Shelf.across(sounds.length)}>
      <Card.Rows>
        {sounds.map((sound) => (
          <SoundLine key={`${sound.start} ${heardAs(sound)}`} sound={sound} from={from} />
        ))}
      </Card.Rows>
    </Card.Root>
  );
};

const SoundLine = ({ sound, from }: { sound: Heard; from: number }): ReactElement => {
  const { player, seek } = useStudio();
  const now = useMoment(player, (time) => time >= sound.start && time < sound.end);
  return (
    <Row.Root now={now}>
      <Row.Lead>
        <Icon name="sound" size={14} />
      </Row.Lead>
      <Row.Title
        title={sound.how ?? named(heardAs(sound))}
        onClick={() => {
          seek(Math.max(from, sound.start));
        }}
      >
        {named(heardAs(sound))}
      </Row.Title>
      <Row.End>{clock(sound.start)}</Row.End>
    </Row.Root>
  );
};
