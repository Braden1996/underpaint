import { Avatar, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useEffect, useRef, useState } from "react";

import { Cover } from "./cover.tsx";
import { shotAt } from "./desk.ts";
import { Fit } from "./fit.tsx";
import { useTime } from "./player.ts";
import { poseAt } from "./pose.ts";
import { Set3D } from "./set.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  canvas: { position: "absolute", inset: 0, width: "100%", height: "100%", touchAction: "none", cursor: "grab" },
  still: { cursor: "default" },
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
  fault: { display: "grid", placeItems: "center", height: "100%" },
});

type Stand = Set3D["stand"];

/** The scene in three dimensions, at the second of the clock. */
export const Stage = ({ name, through }: { name: string; through: boolean }): ReactElement => {
  const { desk, player, people, chosen, show, open } = useStudio();
  const canvas = useRef<HTMLCanvasElement>(null);
  const names = useRef<(HTMLButtonElement | null)[]>([]);
  const set = useRef<Set3D>(undefined);
  const kept = useRef<{ scene: string; stand: Stand }>(undefined);
  const down = useRef([0, 0]);
  const [fault, fail] = useState(false);
  const time = useTime(player);

  useEffect(() => {
    const place = canvas.current;
    const frame = place?.parentElement;
    if (!place || !frame) return undefined;
    let made: Set3D;
    try {
      made = new Set3D(place, desk);
    } catch {
      fail(true);
      return undefined;
    }
    set.current = made;
    // A change to the script leaves the viewer where they stand.
    if (kept.current?.scene === desk.scene.id) made.stand = kept.current.stand;
    made.onDraw = (heads) => {
      for (const [index, tag] of names.current.entries()) {
        const head = heads[index];
        if (!tag) continue;
        tag.style.visibility = head ? "visible" : "hidden";
        if (head) {
          const [x, y] = [head[0] * frame.clientWidth, head[1] * frame.clientHeight];
          tag.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
        }
      }
    };
    const sizes = new ResizeObserver(() => {
      made.size(frame.clientWidth, frame.clientHeight);
    });
    sizes.observe(frame);
    return () => {
      sizes.disconnect();
      kept.current = { scene: desk.scene.id, stand: made.stand };
      set.current = undefined;
      made.end();
    };
  }, [desk]);
  useEffect(() => set.current?.look(through), [through, desk]);
  useEffect(() => {
    const shot = shotAt(desk, time);
    set.current?.pose(poseAt(shot, time), shot, chosen);
  }, [desk, time, chosen]);
  useEffect(() => {
    if (chosen !== undefined) set.current?.goTo(chosen);
  }, [chosen]);

  const choose = (id: string | undefined): void => {
    show({ chosen: id });
  };
  const release = (event: PointerEvent): void => {
    const [x = 0, y = 0] = down.current;
    // A drag turns the view and chooses nobody.
    if (Math.hypot(event.clientX - x, event.clientY - y) > 5) return;
    const box = event.currentTarget.getBoundingClientRect();
    const across = ((event.clientX - box.left) / box.width) * 2 - 1;
    choose(set.current?.whoAt(across, 1 - ((event.clientY - box.top) / box.height) * 2));
  };

  const [wide, high] = desk.scene.picture;
  if (fault) {
    return (
      <div {...stylex.props(styles.fault)}>
        <Text>This browser cannot draw in 3D. The takes and the storyboard still work.</Text>
      </div>
    );
  }
  return (
    <Fit shape={through ? wide / high : undefined}>
      <canvas
        ref={canvas}
        aria-label="The stage in three dimensions"
        onPointerDown={(event) => {
          down.current = [event.clientX, event.clientY];
        }}
        onPointerUp={release}
        {...stylex.props(styles.canvas, through && styles.still)}
      />
      {through
        ? undefined
        : people.map((person, index) => (
            <button
              key={person.id}
              ref={(tag) => {
                names.current[index] = tag;
              }}
              type="button"
              aria-pressed={person.id === chosen}
              onClick={() => {
                choose(person.id === chosen ? undefined : person.id);
              }}
              onDoubleClick={() => {
                open({ kind: "person", id: person.id });
              }}
              {...stylex.props(styles.name)}
            >
              <Avatar {...person} width={18} />
              <Text as="span" look={person.id === chosen ? "strong" : "body"}>
                {person.name}
              </Text>
            </button>
          ))}
      <Cover view={name} />
    </Fit>
  );
};
