import { Avatar, Button, IconButton, type IconName, Menu, Options, Text, Tree } from "@underpaint/design";
import { color, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useEffect, useLayoutEffect, useRef, useState } from "react";

import { clock, named } from "./desk.ts";
import { sceneAt, shotAt } from "./find.ts";
import { names } from "./names.stylex.ts";
import { useNotes } from "./notes.ts";
import { Playhead } from "./playhead.tsx";
import { type Player, type Stretch, useLoop, useMoment, usePlaying } from "./player.ts";
import { isPicture, type Scope, step, turnDock, usePresent, useStretch, useStudio } from "./studio.ts";
import { Keys, NoteTrack, PersonTrack, Ruler, Scenes, Shots } from "./tracks.tsx";
import { useNarrow } from "./width.ts";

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
    left: `calc(${names.width} + ${space.s6})`,
    right: space.s12,
    pointerEvents: "none",
    zIndex: 4,
  },
  ghost: { position: "absolute", top: 0, bottom: 0, left: 0, width: "1px", backgroundColor: color.edge, opacity: 0 },
  mark: { display: "flex", alignItems: "center", gap: space.s8, overflow: "hidden" },
});

/** Who does what, and when. A drag anywhere on it moves the clock. */
export const Timeline = (): ReactElement => {
  const { movie, player, notes, hidden, show, scope } = useStudio();
  const stretch = useStretch();
  const people = usePresent(stretch);
  useNotes(notes);
  const [zoom, magnify] = useState(1);
  const scroll = useRef<HTMLDivElement>(null);
  /** The second under the pointer stays there while the film is magnified. */
  const held = useRef<{ x: number; share: number }>(undefined);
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
  useFollow(player, scroll, stretch, zoom);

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
          <Ruler of={stretch} zoom={zoom} />
          {scope === "movie" && movie.scenes.length > 1 && !hidden.has("scenes") ? (
            <Scenes of={stretch} zoom={zoom} />
          ) : undefined}
          {hidden.has("shots") ? undefined : <Shots of={stretch} zoom={zoom} />}
          {hidden.has("keys") ? undefined : <Keys of={stretch} />}
          {hidden.has("notes") ? undefined : <NoteTrack of={stretch} />}
          {people
            .filter(({ id }) => !hidden.has(id))
            .map((person) => (
              <PersonTrack key={person.id} person={person} of={stretch} zoom={zoom} />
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

/** Keeps the line in sight while a magnified film plays. */
const useFollow = (
  player: Player,
  scroll: { readonly current: HTMLDivElement | null },
  [from, to]: Stretch,
  zoom: number,
): void => {
  useEffect(() => {
    if (zoom <= 1.01) return undefined;
    return player.watch(() => {
      const box = scroll.current;
      if (!box) return;
      const first = Number.parseFloat(names.width);
      const at = first + ((player.time - from) / (to - from)) * (box.scrollWidth - first);
      const seen = at - box.scrollLeft;
      if (seen < first || seen > box.clientWidth - 24) box.scrollLeft = at - box.clientWidth * 0.3;
    });
  }, [player, scroll, from, to, zoom]);
};

const SCOPES: Record<Scope, { icon: IconName; name: string; means: string }> = {
  movie: { icon: "take", name: "Movie", means: "The whole movie" },
  scene: { icon: "scene", name: "Scene", means: "Only this scene" },
  shot: { icon: "camera", name: "Shot", means: "Only this shot" },
};

/** How much of the movie plays, and how much of it the tracks show. */
const ScopeMenu = (): ReactElement => {
  const { scope, show } = useStudio();
  return (
    <Menu.Root>
      <Menu.Trigger
        render={
          <Button icon={SCOPES[scope].icon} detail={SCOPES[scope].name} opens>
            Play
          </Button>
        }
      />
      <Menu.Content align="end">
        <Menu.Choices
          value={scope}
          onChange={(next) => {
            show({ scope: next === "scene" || next === "shot" ? next : "movie" });
          }}
        >
          {(["movie", "scene", "shot"] as const).map((one) => (
            <Menu.Choice key={one} value={one} icon={SCOPES[one].icon}>
              {SCOPES[one].means}
            </Menu.Choice>
          ))}
        </Menu.Choices>
      </Menu.Content>
    </Menu.Root>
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
  const { movie, player, place, dock } = studio;
  const narrow = useNarrow();
  const playing = usePlaying(player);
  const loop = useLoop(player);
  const scene = useMoment(player, (time) => sceneAt(movie, time));
  const shot = useMoment(player, (time) => shotAt(scene, time).id);
  const [from, to] = useStretch();
  // A shot that plays alone has a clock of its own.
  const now = useMoment(player, (time) => clock(Math.max(0, time - from)));
  const isOpen = isPicture(place) ? dock.picture : dock.read;
  return (
    <div {...stylex.props(styles.bar, narrow && styles.tight)}>
      <div {...stylex.props(!narrow && styles.shot)}>
        {narrow ? undefined : (
          <div {...stylex.props(styles.mark)}>
            <Text look="strong" cut>
              {named(shot)}
            </Text>
            <Text look="note" cut>
              {`${scene.number}. ${scene.name}`}
            </Text>
          </div>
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
        <IconButton
          icon="loop"
          label={loop ? "Stop at the end" : "Play round and round"}
          hotkey="L"
          pressed={loop}
          onClick={() => {
            player.repeat(!loop);
          }}
        />
      </div>
      <div {...stylex.props(styles.end)}>
        <span {...stylex.props(styles.now)}>{now}</span>
        {narrow ? undefined : (
          <Text as="span" look="time">
            {clock(to - from)}
          </Text>
        )}
        {zoomed && fit ? <IconButton icon="fit" label="Show all of it" onClick={fit} /> : undefined}
        {narrow ? undefined : <ScopeMenu />}
        {isOpen && !narrow ? <TrackOptions /> : undefined}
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
  const { movie, notes, hidden, show, scope } = useStudio();
  const people = usePresent(useStretch());
  const turn = (ids: readonly string[], on: boolean): void => {
    const next = new Set(hidden);
    for (const id of ids) {
      if (on) next.delete(id);
      else next.add(id);
    }
    show({ hidden: next });
  };
  const cast = people.map(({ id }) => id);
  const isLong = scope === "movie" && movie.scenes.length > 1;
  const all = [...(isLong ? ["scenes"] : []), "shots", "keys", ...(notes.list.length > 0 ? ["notes"] : []), ...cast];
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
        {isLong ? (
          <Options.Switch icon="scene" {...one("scenes")}>
            Scenes
          </Options.Switch>
        ) : undefined}
        <Options.Switch icon="camera" {...one("shots")}>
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
