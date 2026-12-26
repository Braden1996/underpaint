import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useRef } from "react";

import { GroupTrack } from "./groups.tsx";
import { GuideTrack } from "./guide.tsx";
import { LookTrack } from "./score.tsx";
import { names } from "./names.stylex.ts";
import { Playhead } from "./playhead.tsx";
import { useScrub } from "./scrub.ts";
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
  /** Where a press lands. It takes the colour of key frames while it sticks to one. */
  ghost: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: 0,
    width: { default: "1px", ":is([data-on-key])": "2px" },
    marginLeft: { default: "-0.5px", ":is([data-on-key])": "-1px" },
    backgroundColor: { default: color.edge, ":is([data-on-key])": color.key },
    opacity: 0,
  },
});

/** Who does what, and when. A press or a drag anywhere on it moves the clock, and it sticks to key frames. */
export const Timeline = (): ReactElement => {
  const { movie, player, scope, send } = useStudio();
  const stretch = useStretch();
  const groups = usePresent(stretch);
  const scroll = useRef<HTMLDivElement>(null);
  const { zoom, fit } = useZoom(scroll, player, stretch, Number.parseFloat(names.width));
  const over = useRef<HTMLDivElement>(null);
  const [from, to] = stretch;

  const { ghost, ...listens } = useScrub(over, stretch, () => {
    send({ type: "choose", id: undefined });
  });
  return (
    <section aria-label="Timeline" {...stylex.props(styles.timeline)}>
      <Transport zoomed={zoom > 1.01} fit={fit} />
      <div ref={scroll} {...stylex.props(styles.scroll)}>
        <div {...listens} {...stylex.props(styles.inside(zoom))}>
          <Ruler of={stretch} zoom={zoom} />
          {scope === "movie" && movie.scenes.length > 1 ? <Scenes of={stretch} zoom={zoom} /> : undefined}
          <Shots of={stretch} zoom={zoom} />
          <Keys of={stretch} />
          <LookTrack of={stretch} zoom={zoom} />
          <GuideTrack of={stretch} zoom={zoom} />
          <Sounds of={stretch} />
          {groups.map(({ role, all }) => (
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
