import { color, corner, leading, media, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useRef } from "react";

import { short } from "./desk.ts";
import { sceneAt } from "./find.ts";
import type { Scene } from "./movie.ts";
import { useMoment } from "./player.ts";
import { Playhead } from "./playhead.tsx";
import { useStudio } from "./studio.ts";
import { useNarrow } from "./width.ts";

const styles = stylex.create({
  root: { flex: "none", paddingInline: space.s16, paddingTop: space.s12, paddingBottom: space.s8, touchAction: "none" },
  strip: { position: "relative", display: "flex", gap: "3px", userSelect: "none", cursor: "ew-resize" },
  scene: (share: number) => ({ flex: `${share} ${share} 0`, overflow: "hidden" }),
  head: {
    display: "flex",
    gap: space.s4,
    paddingLeft: { default: "6px", [media.phone]: "2px" },
    paddingBottom: space.s4,
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 500,
    color: color.quiet,
    whiteSpace: "nowrap",
    transitionProperty: "color",
    transitionDuration: motion.leave,
  },
  now: { color: color.ink },
  name: { overflow: "hidden", textOverflow: "ellipsis" },
  shots: { display: "flex", gap: "1px", height: "44px", borderRadius: corner.small, overflow: "hidden" },
  shot: (share: number) => ({ flex: `${share} ${share} 0`, overflow: "hidden", backgroundColor: color.well }),
  still: { width: "100%", height: "100%", objectFit: "cover", opacity: 0.8 },
  ends: { display: "flex", justifyContent: "space-between", paddingTop: space.s4 },
  time: { fontSize: size.note, lineHeight: leading.note, color: color.faint, fontVariantNumeric: "tabular-nums" },
});

/** The whole movie, as long as it is: every scene and every shot takes the room of its seconds. A drag moves the clock. */
export const Filmstrip = ({ onScene }: { onScene: (scene: Scene) => void }): ReactElement => {
  const { movie, player } = useStudio();
  const strip = useRef<HTMLDivElement>(null);
  const scrub = (event: PointerEvent): void => {
    const box = strip.current?.getBoundingClientRect();
    if (box) player.seek(((event.clientX - box.left) / box.width) * movie.seconds);
  };
  return (
    <div
      onPointerDown={(event) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        player.pause();
        scrub(event);
      }}
      onPointerMove={(event) => {
        if (event.currentTarget.hasPointerCapture(event.pointerId)) scrub(event);
      }}
      onPointerUp={() => {
        onScene(sceneAt(movie, player.time));
      }}
      {...stylex.props(styles.root)}
    >
      <div ref={strip} {...stylex.props(styles.strip)}>
        {movie.scenes.map((scene) => (
          <Reel key={scene.script} scene={scene} />
        ))}
        <Playhead from={0} to={movie.seconds} />
      </div>
      <div {...stylex.props(styles.ends)}>
        <span {...stylex.props(styles.time)}>0:00</span>
        <span {...stylex.props(styles.time)}>{short(movie.seconds)}</span>
      </div>
    </div>
  );
};

const Reel = ({ scene }: { scene: Scene }): ReactElement => {
  const { movie, player } = useStudio();
  const narrow = useNarrow();
  const now = useMoment(player, (time) => time >= scene.start && time < scene.end);
  return (
    <div title={`${scene.number}. ${scene.name}`} {...stylex.props(styles.scene(scene.end - scene.start))}>
      <div {...stylex.props(styles.head, now && styles.now)}>
        <span>{scene.number}</span>
        {!narrow && (scene.end - scene.start) / movie.seconds > 0.045 ? (
          <span {...stylex.props(styles.name)}>{scene.name}</span>
        ) : undefined}
      </div>
      <div {...stylex.props(styles.shots)}>
        {scene.shots.map((shot) => (
          <div key={shot.id} {...stylex.props(styles.shot(shot.end - shot.start))}>
            <img
              src={scene.thumbs.at(scene.keys.findIndex((key) => key.shot === shot.id))}
              alt=""
              draggable={false}
              {...stylex.props(styles.still)}
            />
          </div>
        ))}
      </div>
    </div>
  );
};
