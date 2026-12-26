import { Avatar, Button, Floating, IconButton, Ring, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import {
  type PointerEvent,
  type ReactElement,
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";

import { Captions } from "./captions.tsx";
import { Fit } from "./fit.tsx";
import { Speaking } from "./marks.tsx";
import { keyAt, shotAt } from "./find.ts";
import { faceOf } from "./faces.ts";
import { useTime } from "./player.ts";
import { poseAt } from "@underpaint/block-in-stage/pose.ts";
import { markOf, useTracks } from "./reels.ts";
import { Set3D } from "@underpaint/block-in-stage/set.ts";
import type { Look } from "./machine.ts";
import { useScene, useStudio } from "./studio.ts";
import { Theatre } from "./theatre.ts";

const styles = stylex.create({
  whole: { position: "relative", width: "100%", height: "100%" },
  canvas: { position: "absolute", inset: 0, width: "100%", height: "100%", touchAction: "none", cursor: "grab" },
  still: { cursor: "default" },
  second: { width: "100%", height: "100%" },
  /** The picture of the scene before. */
  gone: { visibility: "hidden" },
  /** Until the movement of a scene is here. */
  wait: {
    position: "absolute",
    inset: 0,
    width: "100%",
    height: "100%",
    objectFit: "contain",
    backgroundColor: color.well,
  },
  ring: { position: "absolute", right: space.s12, bottom: space.s12, color: color.ink },
  name: {
    position: "absolute",
    top: 0,
    left: 0,
    display: "flex",
    alignItems: "center",
    gap: space.s4,
    height: "24px",
    paddingLeft: "3px",
    paddingRight: space.s8,
    borderRadius: corner.round,
    backgroundColor: color.float,
    boxShadow: { default: color.shadow, ":is([aria-pressed='true'])": `0 0 0 1.5px ${color.accent}` },
    outlineColor: color.accent,
  },
  /** Somebody of the crowd has a face and no name. */
  small: { paddingRight: "3px", opacity: { default: 0.75, ":hover": 1 } },
  /** It is there only while the viewer holds the view. */
  again: {
    position: "absolute",
    zIndex: 2,
    left: space.s12,
    bottom: space.s12,
    borderRadius: corner.row,
    backgroundColor: color.float,
    boxShadow: color.shadow,
  },
  fault: { display: "grid", placeItems: "center", height: "100%", padding: space.s24 },
});

const NONE: ReadonlySet<string> = new Set();

interface Props {
  look: Look;
  /** Whether the other view may float over it. */
  double?: boolean;
  /** Looks at one person or thing, and goes along with it. */
  about?: string;
  /** Shows nothing but that. */
  alone?: boolean;
  /** The film on the whole screen: exactly what it is, whatever somebody took off the stage. */
  cinema?: boolean;
}

/** The scene in three dimensions, at the second of the clock. */
export const Stage = ({ look, double = false, about, alone = false, cinema = false }: Props): ReactElement => {
  const studio = useStudio();
  const { movie, player, reels, chosen, second, follows, windows, isCinema, level, show, send } = studio;
  const dress = cinema ? "animatic" : studio.dress;
  const hidden = cinema ? NONE : studio.hidden;
  const through = look === "camera";
  const canvas = useRef<HTMLCanvasElement>(null);
  const small = useRef<HTMLCanvasElement>(null);
  const names = useRef(new Map<string, HTMLButtonElement>());
  const theatre = useRef<Theatre>(undefined);
  const set = useRef<Set3D>(undefined);
  const down = useRef([0, 0]);
  const [fault, fail] = useState(false);
  const time = useTime(player);
  const scene = useScene();
  const tracks = useTracks(reels, scene);
  const mark = markOf(scene);
  // Another scene object with the same mark says the same, so the set stays as it is.
  const [built, build] = useState(scene);
  if (markOf(built) !== mark) build(scene);
  const follow = useEffectEvent((on: boolean) => {
    show({ follows: on });
  });
  const isDouble = double && second.on;
  // Under a window nobody sees the stage, and two of them would take twice the time.
  const isCovered = (isCinema ? 1 : windows.length) > level;

  const cast = useMemo(
    () => scene.people.flatMap(({ id }) => movie.cast.find((person) => person.id === id) ?? []),
    [scene, movie],
  );

  // Everything below needs it, so it is made before the first of them runs.
  useLayoutEffect(() => {
    const place = canvas.current;
    const frame = place?.parentElement;
    if (!place || !frame) return undefined;
    let made: Theatre;
    try {
      made = new Theatre(place);
    } catch {
      fail(true);
      return undefined;
    }
    theatre.current = made;
    const sizes = new ResizeObserver(() => {
      made.size(frame.clientWidth, frame.clientHeight);
    });
    sizes.observe(frame);
    return () => {
      sizes.disconnect();
      theatre.current = undefined;
      set.current = undefined;
      made.end();
    };
  }, []);
  useEffect(() => {
    player.stages += 1;
    return () => {
      player.stages -= 1;
    };
  }, [player]);
  useEffect(() => {
    if (!theatre.current || !tracks) return;
    set.current = new Set3D(built, tracks);
    theatre.current.put(set.current);
  }, [built, tracks]);
  useEffect(() => {
    set.current?.wear(dress);
    theatre.current?.draw();
  }, [dress, mark, tracks]);
  useEffect(() => theatre.current?.look(look), [look, mark, tracks]);
  useEffect(() => {
    const roles = cast.flatMap(({ id, role }) => (hidden.has(role) ? [id] : []));
    const props = movie.props.flatMap(({ id, role }) => (hidden.has(role) ? [id] : []));
    // Whoever has a window of their own is seen there.
    set.current?.hide(new Set([...hidden, ...roles, ...props].filter((id) => id !== about)));
    theatre.current?.draw();
  }, [hidden, cast, movie, about, mark, tracks]);
  useEffect(() => {
    if (about === undefined) follow(true);
  }, [scene.script, about]);
  useEffect(() => {
    if (about === undefined) theatre.current?.follow(follows);
  }, [follows, about]);
  useLayoutEffect(() => {
    theatre.current?.also(isDouble ? (small.current ?? undefined) : undefined);
  }, [isDouble, second.width, mark, tracks]);
  useEffect(() => {
    const { current: made } = theatre;
    if (isCovered || !made || !tracks || time < scene.start || time >= scene.end) return;
    const shot = shotAt(scene, time);
    const track = tracks.at(scene.shots.indexOf(shot));
    if (!track) return;
    set.current?.pose(poseAt(shot, track, time), shot, about === undefined ? chosen : undefined);
    made.hurries = player.playing;
    made.moved();
  }, [scene, tracks, time, chosen, about, player, isCovered]);
  useEffect(() => {
    set.current?.alone(alone ? about : undefined);
    if (about !== undefined) theatre.current?.goTo(about, true);
  }, [about, alone, mark, tracks]);
  useEffect(() => {
    if (chosen !== undefined && about === undefined && !through) theatre.current?.goTo(chosen);
  }, [chosen, about, through]);
  useLayoutEffect(() => {
    const [made, frame] = [theatre.current, canvas.current?.parentElement];
    if (!made || !frame) return;
    made.onTurn = () => {
      if (about === undefined) follow(false);
    };
    made.onDraw = (heads) => {
      for (const [index, { id }] of cast.entries()) {
        const [head, tag] = [heads.at(index), names.current.get(id)];
        if (!tag) continue;
        tag.style.visibility = head ? "visible" : "hidden";
        if (!head) continue;
        const [x, y] = [head[0] * frame.clientWidth, head[1] * frame.clientHeight];
        tag.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
      }
    };
    made.draw();
  }, [cast, through, about, tracks]);

  const release = (event: PointerEvent): void => {
    const [x = 0, y = 0] = down.current;
    // A drag turns the view and chooses nobody.
    if (about !== undefined || Math.hypot(event.clientX - x, event.clientY - y) > 5) return;
    const box = event.currentTarget.getBoundingClientRect();
    const across = ((event.clientX - box.left) / box.width) * 2 - 1;
    const id = theatre.current?.whoAt(across, 1 - ((event.clientY - box.top) / box.height) * 2);
    send({ type: "choose", id });
  };

  const [wide, high] = scene.scene.picture;
  if (fault) {
    return (
      <div {...stylex.props(styles.fault)}>
        <Text>This browser cannot draw in 3D. The storyboard, the brief and the takes still work.</Text>
      </div>
    );
  }
  return (
    <div {...stylex.props(styles.whole)}>
      <Fit shape={through ? wide / high : undefined} bare={cinema}>
        <canvas
          ref={canvas}
          aria-label="The stage in three dimensions"
          onPointerDown={(event) => {
            down.current = [event.clientX, event.clientY];
          }}
          onPointerUp={release}
          {...stylex.props(styles.canvas, through && styles.still)}
        />
        {through || about !== undefined
          ? undefined
          : cast.map((person) => (
              <button
                key={person.id}
                ref={(tag) => {
                  if (tag) names.current.set(person.id, tag);
                  else names.current.delete(person.id);
                }}
                type="button"
                aria-label={person.name}
                aria-pressed={person.id === chosen}
                onClick={() => {
                  // In a window there is no room beside the stage for what is said of somebody. They get a window of their own.
                  if (level > 0) send({ type: "open", place: { kind: "person", id: person.id } });
                  else send({ type: "choose", id: person.id === chosen ? undefined : person.id });
                }}
                onDoubleClick={() => {
                  send({ type: "open", place: { kind: "person", id: person.id } });
                }}
                {...stylex.props(styles.name, person.role === "extra" && styles.small)}
              >
                <Avatar {...faceOf(person)} badge={undefined} width={18} />
                {person.role === "cast" ? (
                  <Text as="span" look={person.id === chosen ? "strong" : "body"}>
                    {person.name}
                  </Text>
                ) : undefined}
                <Speaking of={person} />
              </button>
            ))}
        {tracks ? undefined : (
          <>
            <img src={scene.thumbs.at(keyAt(scene, time))} alt="" {...stylex.props(styles.wait)} />
            <span {...stylex.props(styles.ring)}>
              <Ring share={0.3} />
            </span>
          </>
        )}
        {about === undefined ? <Captions large={cinema} /> : undefined}
        {follows || through || about !== undefined ? undefined : (
          <span {...stylex.props(styles.again)}>
            <Button
              icon="follow"
              small
              onClick={() => {
                show({ follows: true });
              }}
            >
              {look === "ride" ? "Back behind the camera" : "Follow the film again"}
            </Button>
          </span>
        )}
      </Fit>
      {isDouble ? (
        <Floating
          title={through ? "Orbit" : "Camera"}
          shape={through ? 1.7 : wide / high}
          seat={second}
          onSeat={(seat) => {
            show({ second: { ...second, ...seat } });
          }}
          tools={
            <>
              <IconButton
                icon="swap"
                label="Swap the two views"
                hotkey="C"
                small
                look="floating"
                onClick={() => {
                  show({ look: through ? "orbit" : "camera" });
                }}
              />
              <IconButton
                icon="close"
                label="Hide this view"
                hotkey="V"
                small
                look="floating"
                onClick={() => {
                  show({ second: { ...second, on: false } });
                }}
              />
            </>
          }
        >
          <canvas ref={small} aria-label="The other view" {...stylex.props(styles.second, !tracks && styles.gone)} />
        </Floating>
      ) : undefined}
    </div>
  );
};
