import { Avatar, Button, IconButton, Options, Text, Tree } from "@underpaint/design";
import { color, corner, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useEffect, useLayoutEffect, useRef, useState } from "react";

import { clock, named, seconds, shotAt } from "./desk.ts";
import { names } from "./names.stylex.ts";
import { useNotes } from "./notes.ts";
import { type Player, useMoment, usePlaying } from "./player.ts";
import { isPicture, step, turnDock, useStudio } from "./studio.ts";
import { useNarrow } from "./width.ts";
import { Keys, NoteTrack, PersonTrack, Ruler, Shots } from "./tracks.tsx";

const styles = stylex.create({
  timeline: { display: "flex", flexDirection: "column", height: "100%" },
  bar: {
    display: "grid",
    gridTemplateColumns: "1fr auto 1fr",
    alignItems: "center",
    flex: "none",
    height: "44px",
    paddingInline: space.s8,
  },
  /** On a phone the page says where the clock stands. */
  tight: { gridTemplateColumns: "0 auto 1fr" },
  shot: { overflow: "hidden", paddingLeft: space.s8 },
  play: { display: "flex", alignItems: "center", gap: space.s6 },
  end: { display: "flex", alignItems: "center", justifyContent: "flex-end", gap: space.s8 },
  now: { fontSize: size.text, fontWeight: 500, fontVariantNumeric: "tabular-nums", color: color.ink },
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
  const { desk, player, people, notes, hidden, show } = useStudio();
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
          <Ruler total={total} zoom={zoom} />
          {hidden.has("shots") ? undefined : <Shots />}
          {hidden.has("keys") ? undefined : <Keys />}
          {hidden.has("notes") ? undefined : <NoteTrack />}
          {people
            .filter(({ id }) => !hidden.has(id))
            .map((person) => (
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

interface TransportProps {
  /** Whether the film is wider than the window. */
  zoomed?: boolean;
  /** Shows all of it again. */
  fit?: () => void;
}

/** Plays, stops, and goes from key to key. It is there on every page. */
export const Transport = ({ zoomed = false, fit }: TransportProps): ReactElement => {
  const studio = useStudio();
  const { desk, player, place, dock } = studio;
  const narrow = useNarrow();
  const playing = usePlaying(player);
  const shot = useMoment(player, (time) => shotAt(desk, time).id);
  const now = useMoment(player, clock);
  const isOpen = isPicture(place) ? dock.picture : dock.read;
  return (
    <div {...stylex.props(styles.bar, narrow && styles.tight)}>
      <div {...stylex.props(!narrow && styles.shot)}>
        {narrow ? undefined : (
          <Text look="strong" cut>
            {named(shot)}
          </Text>
        )}
      </div>
      <div {...stylex.props(styles.play)}>
        <IconButton
          icon="previous"
          label="Key frame before"
          hotkey="↑"
          onClick={() => {
            step(studio, -1);
          }}
        />
        <IconButton
          icon={playing ? "pause" : "play"}
          label={playing ? "Pause" : "Play"}
          hotkey="Space"
          look="pill"
          pressed={playing}
          onClick={() => {
            player.toggle();
          }}
        />
        <IconButton
          icon="next"
          label="Next key frame"
          hotkey="↓"
          onClick={() => {
            step(studio, 1);
          }}
        />
      </div>
      <div {...stylex.props(styles.end)}>
        <span {...stylex.props(styles.now)}>{now}</span>
        {narrow ? undefined : (
          <Text as="span" look="time">
            {clock(seconds(desk))}
          </Text>
        )}
        {zoomed && fit ? <IconButton icon="fit" label="Show the whole film" onClick={fit} /> : undefined}
        {isOpen ? <TrackOptions /> : undefined}
        <IconButton
          icon="dock"
          label={isOpen ? "Put the tracks away" : "Show the tracks"}
          hotkey="T"
          pressed={isOpen}
          onClick={() => {
            turnDock(studio);
          }}
        />
      </div>
    </div>
  );
};

/** Which tracks are in sight. The cast can go one by one, or all at once. */
const TrackOptions = (): ReactElement => {
  const { people, notes, hidden, show } = useStudio();
  const turn = (ids: readonly string[], on: boolean): void => {
    const next = new Set(hidden);
    for (const id of ids) {
      if (on) next.delete(id);
      else next.add(id);
    }
    show({ hidden: next });
  };
  const cast = people.map(({ id }) => id);
  const all = ["shots", "keys", ...(notes.list.length > 0 ? ["notes"] : []), ...cast];
  const seen = all.filter((id) => !hidden.has(id)).length;
  const one = (id: string): { on: boolean; onChange: (on: boolean) => void } => ({
    on: !hidden.has(id),
    onChange: (on) => {
      turn([id], on);
    },
  });
  return (
    <Options.Root>
      <Options.Trigger
        render={
          <Button icon="tune" detail={seen === all.length ? "All" : String(seen)} opens>
            Tracks
          </Button>
        }
      />
      <Options.Content>
        <Options.Switch icon="shots" {...one("shots")}>
          Shots
        </Options.Switch>
        <Options.Switch icon="diamond" {...one("keys")}>
          Key frames
        </Options.Switch>
        {notes.list.length > 0 ? (
          <Options.Switch icon="note" {...one("notes")}>
            Notes
          </Options.Switch>
        ) : undefined}
        <Options.Separator />
        <Tree.Root label="Cast">
          <Tree.Item
            row={
              <Options.Switch
                icon="person"
                on={cast.some((id) => !hidden.has(id))}
                onChange={(on) => {
                  turn(cast, on);
                }}
              >
                Cast
              </Options.Switch>
            }
          >
            <Tree.Children row={32}>
              {people.map((person) => (
                <Tree.Item
                  key={person.id}
                  row={
                    <Options.Check lead={<Avatar {...person} width={16} />} {...one(person.id)}>
                      {person.name}
                    </Options.Check>
                  }
                />
              ))}
            </Tree.Children>
          </Tree.Item>
        </Tree.Root>
      </Options.Content>
    </Options.Root>
  );
};
