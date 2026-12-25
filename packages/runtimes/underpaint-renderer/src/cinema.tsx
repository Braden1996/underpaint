import { Cinema, IconButton, Text } from "@underpaint/design";
import { color, corner, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useMemo, useRef, useState } from "react";

import { clock } from "./desk.ts";
import { sceneAt } from "./find.ts";
import { useMoment, usePlaying } from "./player.ts";
import { Stage } from "./stage.tsx";
import { type Studio, StudioContext, useStudio } from "./studio.ts";
import { Clock, Plays } from "./transport.tsx";

const styles = stylex.create({
  film: { flex: "1", minWidth: 0 },
  bar: { display: "flex", alignItems: "center", gap: space.s12, height: "40px" },
  side: { display: "flex", alignItems: "center", gap: space.s12, flex: "1 1 0", minWidth: 0 },
  end: { justifyContent: "flex-end" },
  line: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    gap: "2px",
    height: "20px",
    cursor: "pointer",
    touchAction: "none",
  },
  scene: (seconds: number) => ({
    position: "relative",
    flex: `${seconds} 1 0`,
    height: "4px",
    borderRadius: corner.round,
    overflow: "hidden",
    backgroundColor: "rgb(255 255 255 / 0.28)",
  }),
  done: (share: number) => ({ display: "block", width: `${share * 100}%`, height: "100%", backgroundColor: color.ink }),
  name: (share: number) => ({
    position: "absolute",
    bottom: "22px",
    left: `clamp(60px, ${share * 100}%, calc(100% - 60px))`,
    translate: "-50% 0",
    whiteSpace: "nowrap",
    fontSize: size.small,
    fontVariantNumeric: "tabular-nums",
    color: color.ink,
    pointerEvents: "none",
  }),
});

/** The whole movie as people see it, on the whole screen: the film camera, detailed people, voices, sounds and captions. */
export const Watch = (): ReactElement => {
  const studio = useStudio();
  const { movie, player, isCinema, send } = studio;
  const running = usePlaying(player);
  const inside = useMemo((): Studio => ({ ...studio, level: 1 }), [studio]);
  return (
    <Cinema
      open={isCinema}
      label={movie.title}
      running={running}
      onClose={() => {
        send({ type: "close" });
      }}
      controls={<Controls />}
    >
      <div
        onClick={() => {
          player.toggle();
        }}
        {...stylex.props(styles.film)}
      >
        <StudioContext value={inside}>
          <Stage look="camera" cinema />
        </StudioContext>
      </div>
    </Cinema>
  );
};

const Controls = (): ReactElement => {
  const { movie, player, captions, show, send } = useStudio();
  const scene = useMoment(player, (time) => sceneAt(movie, time));
  return (
    <>
      <Line />
      <div {...stylex.props(styles.bar)}>
        <div {...stylex.props(styles.side)}>
          <Clock />
          <Text as="span" look="note" cut>
            {`${scene.number}. ${scene.name}`}
          </Text>
        </div>
        <Plays />
        <div {...stylex.props(styles.side, styles.end)}>
          <IconButton
            icon="caption"
            label={captions ? "Hide the captions" : "Show the captions"}
            pressed={captions}
            onClick={() => {
              show({ captions: !captions });
            }}
          />
          <IconButton
            icon="close"
            label="Back to the desk"
            hotkey="Esc"
            onClick={() => {
              send({ type: "close" });
            }}
          />
        </div>
      </div>
    </>
  );
};

/** The whole movie as one line, with a gap at every scene. A press goes there, and a film that ran goes on. */
const Line = (): ReactElement => {
  const { movie, player } = useStudio();
  const line = useRef<HTMLDivElement>(null);
  const [over, point] = useState<number>();
  const ran = useRef(false);
  // A film has twenty-four pictures in a second, and the line does not have to move oftener than four times.
  const now = useMoment(player, (time) => (player.playing ? Math.floor(time * 4) / 4 : time));
  const at = ({ clientX }: PointerEvent): number => {
    const box = line.current?.getBoundingClientRect();
    if (!box || box.width === 0) return 0;
    return Math.min(0.9999, Math.max(0, (clientX - box.left) / box.width)) * movie.seconds;
  };
  return (
    <div
      ref={line}
      onPointerDown={(event) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        ran.current = player.playing;
        player.pause();
        player.seek(at(event));
      }}
      onPointerMove={(event) => {
        point(at(event));
        if (event.currentTarget.hasPointerCapture(event.pointerId)) player.seek(at(event));
      }}
      onPointerUp={() => {
        if (ran.current && !player.playing) player.toggle();
        ran.current = false;
      }}
      onPointerLeave={() => {
        point(undefined);
      }}
      {...stylex.props(styles.line)}
    >
      {movie.scenes.map(({ script, start, end }) => (
        <span key={script} {...stylex.props(styles.scene(end - start))}>
          <span {...stylex.props(styles.done(Math.min(1, Math.max(0, (now - start) / (end - start)))))} />
        </span>
      ))}
      {over === undefined ? undefined : (
        <span {...stylex.props(styles.name(over / movie.seconds))}>
          {`${sceneAt(movie, over).name}  ${clock(over)}`}
        </span>
      )}
    </div>
  );
};
