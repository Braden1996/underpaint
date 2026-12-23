import { IconButton, Segments, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useLayoutEffect, useRef, useState } from "react";

import { Board } from "./board.tsx";
import { useNotes } from "./notes.ts";
import { Stage } from "./stage.tsx";
import { CAMERA, STAGE, useStudio } from "./studio.ts";
import { Take } from "./take.tsx";

const styles = stylex.create({
  area: { position: "relative", display: "flex", gap: "1px", height: "100%", backgroundColor: color.line },
  above: { flexDirection: "column" },
  pane: { position: "relative", flex: "1 1 0", minHeight: 0, backgroundColor: color.well, overflow: "hidden" },
  tools: { position: "absolute", top: space.s8, zIndex: 3, display: "flex", gap: space.s6 },
  left: { left: space.s8 },
  right: { right: space.s8 },
  chip: {
    display: "flex",
    alignItems: "center",
    gap: space.s4,
    height: "28px",
    paddingLeft: space.s8,
    borderRadius: corner.row,
    backgroundColor: color.float,
    boxShadow: color.shadow,
  },
  lone: { paddingLeft: 0 },
});

/** The stage, with a finished take beside it when one is open, or the storyboard. */
export const Viewport = (): ReactElement => {
  const { view, through, take, desk, notes, show } = useStudio();
  useNotes(notes);
  const area = useRef<HTMLDivElement>(null);
  const [above, stack] = useState(false);
  const film = desk.takes.find((one) => one.name === take);
  const [wide, high] = desk.scene.picture;
  useLayoutEffect(() => {
    const box = area.current;
    if (!box) return undefined;
    const sizes = new ResizeObserver(() => {
      // Two pictures stand the way that leaves them larger.
      const { clientWidth, clientHeight } = box;
      const beside = Math.min(clientWidth / 2, (clientHeight * wide) / high);
      stack(Math.min(clientWidth, ((clientHeight / 2) * wide) / high) > beside);
    });
    sizes.observe(box);
    return () => {
      sizes.disconnect();
    };
  }, [wide, high, view]);
  if (view === "board") return <Board />;
  return (
    <div ref={area} {...stylex.props(styles.area, above && styles.above)}>
      <Pane
        left={
          <Segments
            label="Seen from"
            floating
            value={through ? "camera" : "round"}
            choices={[
              { value: "round", label: "Orbit", icon: "stage" },
              { value: "camera", label: "Camera", icon: "camera" },
            ]}
            onChange={(from) => {
              show({ through: from === "camera" });
            }}
          />
        }
        right={
          notes.ready ? (
            <span {...stylex.props(styles.chip, styles.lone)}>
              <IconButton
                icon="note"
                label="Note on a picture"
                hotkey="N"
                pressed={notes.placing}
                onClick={() => {
                  notes.toggle();
                }}
              />
            </span>
          ) : undefined
        }
      >
        <Stage name={through ? CAMERA : STAGE} />
      </Pane>
      {film ? (
        <Pane
          left={
            <span {...stylex.props(styles.chip)}>
              <Text as="span" look="strong">
                {film.name}
              </Text>
              <IconButton
                icon="close"
                label="Close the take"
                onClick={() => {
                  show({ take: undefined });
                }}
              />
            </span>
          }
        >
          <Take key={film.file} name={film.name} file={film.file} />
        </Pane>
      ) : undefined}
    </div>
  );
};

const Pane = ({ left, right, children }: { left: ReactNode; right?: ReactNode; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.pane)}>
    <div {...stylex.props(styles.tools, styles.left)}>{left}</div>
    <div {...stylex.props(styles.tools, styles.right)}>{right}</div>
    {children}
  </div>
);
