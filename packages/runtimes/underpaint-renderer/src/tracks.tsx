import { Button, Popover, Text } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { clock, named, type Shot, short } from "./desk.ts";
import { KeyCard, KeyMark, KeyPeek } from "./marks.tsx";
import { stillsOf } from "./find.ts";
import type { Frame, Scene } from "./movie.ts";
import { useMoment } from "./player.ts";
import { isAt, useStudio } from "./studio.ts";
import { isIn, shareIn, styles, Track, type TrackProps, wideIn } from "./track.tsx";
import { press } from "./twice.ts";
import { useNarrow } from "./width.ts";

const gap = (one?: Frame, other?: Frame): number =>
  one && other ? Math.abs(other.key.film - one.key.film) : Number.POSITIVE_INFINITY;

/** Seconds between two numbers, so that they never touch. */
const stepOf = (long: number, zoom: number): number =>
  [0.5, 1, 2, 5, 10, 15, 30].find((step) => long / zoom / step <= 14) ?? 60;

export const Ruler = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const long = of[1] - of[0];
  const step = stepOf(long, useNarrow() ? zoom / 3 : zoom);
  const ticks = Array.from({ length: Math.floor((long / step) * 5) + 1 }, (_, index) => index);
  return (
    <>
      <span {...stylex.props(styles.corner)} />
      <div {...stylex.props(styles.track, styles.ruler)}>
        <span {...stylex.props(styles.side)} />
        <div {...stylex.props(styles.lane)}>
          {ticks.map((tick) => {
            const time = (tick * step) / 5;
            const whole = tick % 5 === 0;
            return (
              <span key={tick}>
                <i {...stylex.props(styles.tick, whole && styles.second, styles.at(time / long))} />
                {whole && time < long - step * 0.4 ? (
                  <span {...stylex.props(styles.number, styles.at(time / long))}>
                    {long > 60 ? short(time) : Number(time.toFixed(1))}
                  </span>
                ) : undefined}
              </span>
            );
          })}
        </div>
      </div>
    </>
  );
};

/** The scenes, over the whole movie. */
export const Scenes = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const { movie } = useStudio();
  return (
    <Track height={28} name={<span {...stylex.props(styles.name)}>Scenes</span>}>
      {movie.scenes.map((scene) => (
        <SceneBlock key={scene.script} scene={scene} of={of} zoom={zoom} />
      ))}
    </Track>
  );
};

const SceneBlock = ({ scene, of, zoom }: TrackProps & { scene: Scene; zoom: number }): ReactElement => {
  const studio = useStudio();
  const { player } = studio;
  const now = useMoment(player, (time) => time >= scene.start && time < scene.end);
  const wide = wideIn(of, scene.end - scene.start);
  const narrow = useNarrow();
  return (
    <button
      type="button"
      title={`${scene.number}. ${scene.name}`}
      onClick={(event) => {
        press(studio, { kind: "scene", scene: scene.script }, event);
      }}
      {...stylex.props(
        styles.block,
        styles.scene,
        styles.at(shareIn(of, scene.start)),
        styles.wide(wide),
        styles.down(4),
        now && styles.sceneNow,
      )}
    >
      <span {...stylex.props(styles.does)}>
        {wide * zoom > (narrow ? 0.2 : 0.045) ? `${scene.number} ${scene.name}` : scene.number}
      </span>
    </button>
  );
};

export const Shots = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const { movie } = useStudio();
  return (
    <Track height={52} name={<span {...stylex.props(styles.name)}>Shots</span>}>
      {movie.scenes.flatMap((scene) =>
        scene.shots.flatMap((shot) =>
          isIn(of, shot.start, shot.end - 0.01)
            ? [<Clip key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} of={of} zoom={zoom} />]
            : [],
        ),
      )}
    </Track>
  );
};

const Clip = ({ scene, shot, of, zoom }: TrackProps & { scene: Scene; shot: Shot; zoom: number }): ReactElement => {
  const studio = useStudio();
  const { player } = studio;
  const now = useMoment(player, (time) => time >= shot.start && time < shot.end);
  const wide = wideIn(of, shot.end - shot.start);
  // About one picture for each tenth of the window: the key frame before it, as a film strip shows it.
  const stills = stillsOf(scene, shot, Math.round(wide * zoom * 10));
  return (
    <button
      type="button"
      title={named(shot.id)}
      onClick={(event) => {
        press(studio, { kind: "shot", scene: scene.script, id: shot.id }, event);
      }}
      {...stylex.props(styles.clip, styles.at(shareIn(of, shot.start)), styles.wide(wide), now && styles.playing)}
    >
      {[...stills.entries()].map(([index, at]) => (
        <img
          key={`${index} ${at}`}
          src={scene.thumbs.at(at)}
          alt=""
          draggable={false}
          {...stylex.props(styles.frame)}
        />
      ))}
      {wide * zoom > 0.03 ? <span {...stylex.props(styles.title)}>{named(shot.id)}</span> : undefined}
    </button>
  );
};

export const Keys = ({ of }: TrackProps): ReactElement => {
  const { movie } = useStudio();
  const frames = movie.frames.filter(({ key }) => isIn(of, key.film));
  return (
    <Track height={30} name={<span {...stylex.props(styles.name)}>Key frames</span>}>
      {frames.map((frame, index) => (
        <KeyPoint
          key={`${frame.scene.script} ${frame.at}`}
          frame={frame}
          of={of}
          room={Math.min(gap(frame, frames.at(index + 1)), gap(index > 0 ? frames.at(index - 1) : undefined, frame))}
        />
      ))}
    </Track>
  );
};

/** The first press moves the clock to the key frame. A press on the one where the clock stands says more about it. */
const KeyPoint = ({ frame, of, room }: TrackProps & { frame: Frame; room: number }): ReactElement => {
  const studio = useStudio();
  const { player, seek } = studio;
  const narrow = useNarrow();
  const [told, tell] = useState(false);
  const { scene, at, key } = frame;
  const now = useMoment(player, (time) => isAt(time, key.film));
  const point = (
    <button
      type="button"
      aria-label={`Key frame at ${clock(key.film)}: ${key.why}`}
      onClick={() => {
        if (now) tell(!told);
        else seek(key.film);
      }}
      {...stylex.props(
        styles.key,
        styles.at(shareIn(of, key.film)),
        styles.apart(Math.min(1, wideIn(of, room))),
        now && styles.bright,
      )}
    >
      <span {...stylex.props(styles.through)}>
        <KeyMark of={key} size={narrow ? 10 : 16} />
      </span>
    </button>
  );
  return (
    <Popover.Root open={told} onOpenChange={tell}>
      <KeyPeek scene={scene} at={at} off={told}>
        <Popover.Trigger>{point}</Popover.Trigger>
      </KeyPeek>
      <Popover.Content>
        <KeyCard scene={scene} at={at} />
        <div {...stylex.props(styles.foot)}>
          <Text as="span" look="time">
            {clock(key.film)}
          </Text>
          <Button
            small
            icon="camera"
            onClick={() => {
              tell(false);
              studio.send({ type: "open", place: { kind: "shot", scene: scene.script, id: key.shot } });
            }}
          >
            Open the shot
          </Button>
        </div>
      </Popover.Content>
    </Popover.Root>
  );
};
