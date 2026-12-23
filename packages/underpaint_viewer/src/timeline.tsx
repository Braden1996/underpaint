import { IconButton, Text } from "@underpaint/design";
import { color, corner, size, space, type } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useEffect, useLayoutEffect, useRef, useState } from "react";

import { clock, named, seconds, shotAt } from "./desk.ts";
import { names } from "./names.stylex.ts";
import { useNotes } from "./notes.ts";
import { type Player, useMoment, usePlaying } from "./player.ts";
import { nextKey, useStudio } from "./studio.ts";
import { Keys, NoteTrack, PersonTrack, Ruler, Shots } from "./tracks.tsx";

const styles = stylex.create({
  timeline: { display: "flex", flexDirection: "column", height: "100%", backgroundColor: color.sheet },
  bar: {
    display: "grid",
    gridTemplateColumns: "1fr auto 1fr",
    alignItems: "center",
    flex: "none",
    height: "44px",
    paddingInline: space.s8,
    borderBottom: `1px solid ${color.line}`,
  },
  shot: { paddingLeft: space.s8 },
  play: { display: "flex", alignItems: "center", gap: space.s6 },
  end: { display: "flex", alignItems: "center", justifyContent: "flex-end", gap: space.s8 },
  now: { fontFamily: type.mono, fontSize: size.head, fontVariantNumeric: "tabular-nums", color: color.ink },
  scroll: { flex: "1", minHeight: 0, overflow: "auto", overscrollBehavior: "contain" },
  inside: (zoom: number) => ({ position: "relative", width: `${zoom * 100}%`, minHeight: "100%", userSelect: "none" }),
  over: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: names.width,
    right: space.s12,
    pointerEvents: "none",
    zIndex: 4,
  },
  line: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: 0,
    width: "1px",
    marginLeft: "-0.5px",
    backgroundColor: color.ink,
  },
  grip: {
    position: "absolute",
    top: "3px",
    left: "50%",
    width: "9px",
    height: "14px",
    translate: "-50% 0",
    borderRadius: corner.small,
    borderBottomLeftRadius: "5px",
    borderBottomRightRadius: "5px",
    backgroundColor: color.ink,
  },
  ghost: { width: "1px", backgroundColor: color.edge, opacity: 0 },
});

/** Who does what, and when. A drag anywhere on it moves the clock. */
export const Timeline = (): ReactElement => {
  const { desk, player, people, notes, show } = useStudio();
  useNotes(notes);
  const [zoom, magnify] = useState(1);
  const scroll = useRef<HTMLDivElement>(null);
  /** The second under the pointer stays there while the film is magnified. */
  const held = useRef<{ x: number; share: number }>(undefined);
  const over = useRef<HTMLDivElement>(null);
  const ghost = useRef<HTMLDivElement>(null);
  const total = seconds(desk);

  const shareAt = (event: PointerEvent): number => {
    const box = over.current?.getBoundingClientRect();
    return box ? Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) : 0;
  };
  const scrub = (event: PointerEvent): void => {
    player.seek(shareAt(event) * total);
  };
  useEffect(() => {
    const box = scroll.current;
    if (!box) return undefined;
    // React listens to the wheel without the right to stop it, and the browser would magnify the page.
    const turn = (event: WheelEvent): void => {
      if (!event.ctrlKey && !event.metaKey) return;
      event.preventDefault();
      const [first, x] = [Number.parseFloat(names.width), event.clientX - box.getBoundingClientRect().left];
      held.current = { x, share: (box.scrollLeft + x - first) / (box.scrollWidth - first) };
      magnify((now) => Math.min(12, Math.max(1, now * Math.exp(-event.deltaY * 0.01))));
    };
    box.addEventListener("wheel", turn, { passive: false });
    return () => {
      box.removeEventListener("wheel", turn);
    };
  }, []);
  useLayoutEffect(() => {
    const [box, hold, first] = [scroll.current, held.current, Number.parseFloat(names.width)];
    if (box && hold) box.scrollLeft = first + hold.share * (box.scrollWidth - first) - hold.x;
  }, [zoom]);
  useFollow(player, scroll, total, zoom);

  return (
    <section aria-label="Timeline" {...stylex.props(styles.timeline)}>
      <Transport
        zoomed={zoom > 1.01}
        fit={() => {
          magnify(1);
        }}
      />
      <div ref={scroll} {...stylex.props(styles.scroll)}>
        <div
          onPointerDown={(event) => {
            if ((event.target as Element).closest("button")) return;
            event.currentTarget.setPointerCapture(event.pointerId);
            player.pause();
            show({ choice: undefined });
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
          <Ruler total={total} zoom={zoom} />
          <Shots />
          <Keys />
          <NoteTrack />
          {people.map((person) => (
            <PersonTrack key={person.id} person={person} />
          ))}
          <div ref={over} {...stylex.props(styles.over)}>
            <div ref={ghost} {...stylex.props(styles.line, styles.ghost)} />
            <Head player={player} total={total} />
          </div>
        </div>
      </div>
    </section>
  );
};

/** Keeps the line in sight while a magnified film plays. */
const useFollow = (
  player: Player,
  scroll: { readonly current: HTMLDivElement | null },
  total: number,
  zoom: number,
): void => {
  useEffect(() => {
    if (zoom <= 1.01) return undefined;
    return player.watch(() => {
      const box = scroll.current;
      if (!box) return;
      const first = Number.parseFloat(names.width);
      const at = first + (player.time / total) * (box.scrollWidth - first);
      const seen = at - box.scrollLeft;
      if (seen < first || seen > box.clientWidth - 24) box.scrollLeft = at - box.clientWidth * 0.3;
    });
  }, [player, scroll, total, zoom]);
};

/** The white line. It moves without drawing the timeline again. */
const Head = ({ player, total }: { player: Player; total: number }): ReactElement => {
  const line = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const move = (): void => {
      if (line.current) line.current.style.left = `${(player.time / total) * 100}%`;
    };
    move();
    return player.watch(move);
  }, [player, total]);
  return (
    <div ref={line} {...stylex.props(styles.line)}>
      <span {...stylex.props(styles.grip)} />
    </div>
  );
};

const Transport = ({ zoomed, fit }: { zoomed: boolean; fit: () => void }): ReactElement => {
  const studio = useStudio();
  const { desk, player, go } = studio;
  const playing = usePlaying(player);
  const shot = useMoment(player, (time) => shotAt(desk, time).id);
  const now = useMoment(player, clock);
  const step = (way: 1 | -1): void => {
    const at = nextKey(studio, way);
    const key = desk.keys[at];
    if (key) go(key.film, { kind: "key", at });
  };
  return (
    <div {...stylex.props(styles.bar)}>
      <div {...stylex.props(styles.shot)}>
        <Text look="strong" cut>
          {named(shot)}
        </Text>
      </div>
      <div {...stylex.props(styles.play)}>
        <IconButton
          icon="previous"
          label="Key frame before"
          hotkey="↑"
          onClick={() => {
            step(-1);
          }}
        />
        <IconButton
          icon={playing ? "pause" : "play"}
          label={playing ? "Pause" : "Play"}
          hotkey="Space"
          look="filled"
          round
          onClick={() => {
            player.toggle();
          }}
        />
        <IconButton
          icon="next"
          label="Next key frame"
          hotkey="↓"
          onClick={() => {
            step(1);
          }}
        />
      </div>
      <div {...stylex.props(styles.end)}>
        {zoomed ? <IconButton icon="fit" label="Show the whole film" onClick={fit} /> : undefined}
        <span {...stylex.props(styles.now)}>{now}</span>
        <Text as="span" look="time">
          {clock(seconds(desk))}
        </Text>
      </div>
    </div>
  );
};
