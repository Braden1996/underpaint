import { Button } from "@underpaint/design";
import { color, corner, leading, media, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useMemo, useRef } from "react";

import { sceneAt, stillsOf } from "./find.ts";
import type { Scene } from "./movie.ts";
import { useMoment } from "./player.ts";
import { Playhead } from "./playhead.tsx";
import { useStudio } from "./studio.ts";
import { Clock } from "./transport.tsx";
import { useNarrow } from "./width.ts";
import { useZoom } from "./zoom.ts";

const styles = stylex.create({
  root: { flex: "none", paddingInline: space.s16, paddingTop: space.s12, paddingBottom: space.s4 },
  scroll: { overflowX: "auto", overflowY: "hidden", overscrollBehavior: "contain", scrollbarWidth: "none" },
  wide: (zoom: number) => ({ width: `${zoom * 100}%`, touchAction: "none" }),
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
  shot: (share: number) => ({
    display: "flex",
    flex: `${share} ${share} 0`,
    overflow: "hidden",
    backgroundColor: color.well,
  }),
  still: { flex: "1 1 0", width: 0, height: "100%", objectFit: "cover", opacity: 0.8 },
  ends: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    minHeight: "28px",
    paddingTop: space.s4,
  },
  time: { fontSize: size.note, lineHeight: leading.note, color: color.faint, fontVariantNumeric: "tabular-nums" },
  /** A phone has no trackpad. */
  hint: { display: { default: "inline", [media.phone]: "none" } },
});

/**
 * The whole movie, as long as it is: every scene and every shot takes the room of its seconds. A drag moves the clock, and
 * two fingers that part make it longer.
 */
export const Filmstrip = ({ onScene }: { onScene: (scene: Scene) => void }): ReactElement => {
  const { movie, player } = useStudio();
  const strip = useRef<HTMLDivElement>(null);
  const scroll = useRef<HTMLDivElement>(null);
  const whole = useMemo(() => [0, movie.seconds] as const, [movie]);
  const { zoom, fit } = useZoom(scroll, player, whole);
  const scrub = (event: PointerEvent): void => {
    const box = strip.current?.getBoundingClientRect();
    if (box) player.seek(((event.clientX - box.left) / box.width) * movie.seconds);
  };
  return (
    <div {...stylex.props(styles.root)}>
      <div ref={scroll} {...stylex.props(styles.scroll)}>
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
          {...stylex.props(styles.wide(zoom))}
        >
          <div ref={strip} {...stylex.props(styles.strip)}>
            {movie.scenes.map((scene) => (
              <Reel key={scene.script} scene={scene} zoom={zoom} />
            ))}
            <Playhead from={0} to={movie.seconds} />
          </div>
        </div>
      </div>
      <div {...stylex.props(styles.ends)}>
        <Clock />
        {zoom > 1.01 ? (
          <Button small icon="fit" look="plain" onClick={fit}>
            Show all of it
          </Button>
        ) : (
          <span {...stylex.props(styles.time, styles.hint)}>Pinch, or ⌘ and scroll, to look closer</span>
        )}
      </div>
    </div>
  );
};

const Reel = ({ scene, zoom }: { scene: Scene; zoom: number }): ReactElement => {
  const { movie, player } = useStudio();
  const narrow = useNarrow();
  const now = useMoment(player, (time) => time >= scene.start && time < scene.end);
  return (
    <div title={`${scene.number}. ${scene.name}`} {...stylex.props(styles.scene(scene.end - scene.start))}>
      <div {...stylex.props(styles.head, now && styles.now)}>
        <span>{scene.number}</span>
        {!narrow && ((scene.end - scene.start) / movie.seconds) * zoom > 0.045 ? (
          <span {...stylex.props(styles.name)}>{scene.name}</span>
        ) : undefined}
      </div>
      <div {...stylex.props(styles.shots)}>
        {scene.shots.map((shot) => (
          <div key={shot.id} {...stylex.props(styles.shot(shot.end - shot.start))}>
            {[
              ...stillsOf(scene, shot, Math.round(((shot.end - shot.start) / movie.seconds) * zoom * 14)).entries(),
            ].map(([index, at]) => (
              <img
                key={`${index} ${at}`}
                src={scene.thumbs.at(at)}
                alt=""
                draggable={false}
                {...stylex.props(styles.still)}
              />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
};
