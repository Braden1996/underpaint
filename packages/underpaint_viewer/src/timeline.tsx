import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useRef } from "react";

import { GroupTrack } from "./groups.tsx";
import { names } from "./names.stylex.ts";
import { Playhead } from "./playhead.tsx";
import { Sounds } from "./sounds.tsx";
import { usePresent, useStretch, useStudio } from "./studio.ts";
import { Keys, Ruler, Scenes, Shots } from "./tracks.tsx";
import { Transport } from "./transport.tsx";
import { useZoom } from "./zoom.ts";

const styles = stylex.create({
  timeline: { display: "flex", flexDirection: "column", height: "100%" },
  scroll: { flex: "1", minHeight: 0, overflow: "auto", overscrollBehavior: "contain" },
  inside: (zoom: number) => ({ position: "relative", width: `${zoom * 100}%`, minHeight: "100%", userSelect: "none" }),
  over: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: `calc(${names.width} + ${space.s6})`,
    right: space.s12,
    pointerEvents: "none",
    zIndex: 4,
  },
  ghost: { position: "absolute", top: 0, bottom: 0, left: 0, width: "1px", backgroundColor: color.edge, opacity: 0 },
});

/** Who does what, and when. A drag anywhere on it moves the clock. */
export const Timeline = (): ReactElement => {
  const { movie, player, hidden, show, scope } = useStudio();
  const stretch = useStretch();
  const groups = usePresent(stretch);
  const scroll = useRef<HTMLDivElement>(null);
  const { zoom, fit } = useZoom(scroll, player, stretch, Number.parseFloat(names.width));
  const over = useRef<HTMLDivElement>(null);
  const ghost = useRef<HTMLDivElement>(null);
  const [from, to] = stretch;

  const shareAt = (event: PointerEvent): number => {
    const box = over.current?.getBoundingClientRect();
    return box ? Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) : 0;
  };
  const scrub = (event: PointerEvent): void => {
    player.seek(from + shareAt(event) * (to - from - 0.002));
  };
  return (
    <section aria-label="Timeline" {...stylex.props(styles.timeline)}>
      <Transport zoomed={zoom > 1.01} fit={fit} />
      <div ref={scroll} {...stylex.props(styles.scroll)}>
        <div
          onPointerDown={(event) => {
            if ((event.target as Element).closest("button")) return;
            event.currentTarget.setPointerCapture(event.pointerId);
            player.pause();
            show({ chosen: undefined });
            scrub(event);
          }}
          onPointerMove={(event) => {
            const line = ghost.current;
            if (line) [line.style.left, line.style.opacity] = [`${shareAt(event) * 100}%`, "1"];
            if (event.currentTarget.hasPointerCapture(event.pointerId)) scrub(event);
          }}
          onPointerLeave={() => {
            if (ghost.current) ghost.current.style.opacity = "0";
          }}
          {...stylex.props(styles.inside(zoom))}
        >
          <Ruler of={stretch} zoom={zoom} />
          {scope === "movie" && movie.scenes.length > 1 && !hidden.has("scenes") ? (
            <Scenes of={stretch} zoom={zoom} />
          ) : undefined}
          {hidden.has("shots") ? undefined : <Shots of={stretch} zoom={zoom} />}
          {hidden.has("keys") ? undefined : <Keys of={stretch} />}
          {hidden.has("sounds") ? undefined : <Sounds of={stretch} />}
          {groups
            .filter(({ role }) => !hidden.has(role))
            .map(({ role, all }) => (
              <GroupTrack key={role} role={role} all={all} of={stretch} zoom={zoom} />
            ))}
          <div ref={over} {...stylex.props(styles.over)}>
            <div ref={ghost} {...stylex.props(styles.ghost)} />
            <Playhead from={from} to={to} />
          </div>
        </div>
      </div>
    </section>
  );
};
