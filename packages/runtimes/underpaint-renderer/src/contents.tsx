import { Avatar, BadgeIcon, type Found, Icon, IconButton, Row, Sidebar, Text, Tree } from "@underpaint/design";
import { color, corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type RefObject, useEffect, useRef } from "react";

import { lasting, named, type Shot } from "./desk.ts";
import { badges, roles } from "./kinds.ts";
import { describe, KeyPeek, KindMark, SceneMark, ShotMark } from "./marks.tsx";
import { About, MovieMenu } from "./menus.tsx";
import { keysOf, sceneAt, shotAt } from "./find.ts";
import { faceOf } from "./faces.ts";
import { isPerson, ordered, type Role, type Scene, type Subject } from "./movie.ts";
import { isSame, type Place, type Windowed } from "./places.ts";
import { useMoment } from "./player.ts";
import { isAt, reach, type Studio, useStudio } from "./studio.ts";
import { press } from "./twice.ts";

const styles = stylex.create({
  gap: { flex: "1" },
  live: { display: "grid", placeItems: "center", width: "16px" },
  dot: { width: "6px", height: "6px", borderRadius: corner.round, backgroundColor: color.ready },
  broken: { backgroundColor: color.fault },
  fault: { display: "grid", color: color.fault },
  still: { backgroundColor: color.faint },
  foot: { display: "flex", alignItems: "center", gap: "8px", paddingLeft: "8px" },
  number: { color: color.faint, fontVariantNumeric: "tabular-nums", paddingRight: "6px" },
});

/** Anything in the movie, as the window that finds things shows it. */
const foundOf = (studio: Studio, place: Place, group: string, trail?: string): Found => {
  const { name, icon, trail: own } = describe(studio, place);
  return {
    id: JSON.stringify(place),
    group,
    label: name,
    lead: icon,
    trail: <Text look="time">{trail ?? own}</Text>,
    run: () => {
      reach(studio, place);
    },
  };
};

/** Every scene with its shots. */
const scenesOf = (studio: Studio): Found[] =>
  studio.movie.scenes.flatMap(({ script, number, name, shots }) => [
    foundOf(studio, { kind: "scene", scene: script }, `${number}. ${name}`),
    ...shots.map(({ id }) => foundOf(studio, { kind: "shot", scene: script, id }, `${number}. ${name}`)),
  ]);

/** The whole movie: its scenes with their shots and key frames, its cast and its props. The scenes get most of the room, and go along with the film. */
export const Contents = (): ReactElement => {
  const studio = useStudio();
  const { movie, send, live, faults } = studio;
  // A script that ran before stays in the movie as it was. The others are nowhere but here.
  const missing = [...faults.keys()].filter((script) => movie.scenes.every((scene) => scene.script !== script));
  const all = ordered([...movie.cast, ...movie.props, ...movie.dressing]);
  return (
    <Sidebar.Root label="Contents">
      <Sidebar.Head>
        <MovieMenu />
        <span {...stylex.props(styles.gap)} />
        <IconButton
          icon="search"
          label="Go to"
          hotkey="⌘ K"
          onClick={() => {
            send({ type: "find" });
          }}
        />
      </Sidebar.Head>
      <Sidebar.Lists>
        <Sidebar.Group title="Scenes" icon="scene" count={movie.scenes.length} weight={6} all={() => scenesOf(studio)}>
          <Tree.Root label="Scenes">
            {movie.scenes.map((scene) => (
              <SceneItem key={scene.script} scene={scene} />
            ))}
            {missing.map((script) => (
              <Missing key={script} script={script} />
            ))}
          </Tree.Root>
        </Sidebar.Group>
        {(["cast", "extra", "prop", "dressing"] as const).map((role) => (
          <Subjects key={role} role={role} of={all.filter((one) => one.role === role)} />
        ))}
      </Sidebar.Lists>
      <Sidebar.Foot>
        <span {...stylex.props(styles.foot)}>
          <span {...stylex.props(styles.live)}>
            <i {...stylex.props(styles.dot, !live && styles.still, faults.size > 0 && styles.broken)} />
          </span>
          <Text as="span" look="note" cut>
            {faults.size > 0
              ? `${faults.size} ${faults.size === 1 ? "script does" : "scripts do"} not run`
              : live
                ? "Follows the scripts"
                : `${movie.scenes.length} scenes, ${lasting(movie.seconds)}`}
          </Text>
        </span>
      </Sidebar.Foot>
    </Sidebar.Root>
  );
};

const Subjects = ({ role, of }: { role: Role; of: readonly Subject[] }): ReactElement | undefined => {
  const studio = useStudio();
  if (of.length === 0) return undefined;
  const { icon, tone } = badges[role];
  return (
    <Sidebar.Group
      title={roles[role].all}
      icon={<BadgeIcon icon={icon} tone={tone} />}
      count={of.length}
      open={false}
      all={() =>
        of.map((one) =>
          foundOf(studio, { kind: isPerson(one) ? "person" : "prop", id: one.id }, roles[role].all, lasting(one.seen)),
        )
      }
    >
      <Sidebar.Links>
        {of.map((one) => (
          <Line
            key={one.id}
            place={{ kind: isPerson(one) ? "person" : "prop", id: one.id }}
            icon={<Avatar {...faceOf(one)} badge={undefined} />}
            end={lasting(one.seen)}
          >
            {one.name}
          </Line>
        ))}
      </Sidebar.Links>
    </Sidebar.Group>
  );
};

interface LineProps {
  place: Windowed;
  icon: ReactElement;
  end?: string;
  children: string;
}

const Line = ({ place, icon, end, children }: LineProps): ReactElement => {
  const studio = useStudio();
  const front = studio.windows.at(-1);
  const current = front !== undefined && isSame(front, place);
  const own = useShown(current);
  return (
    <About place={place}>
      <Row.Root ref={own} current={current}>
        <Row.Lead>{icon}</Row.Lead>
        <Row.Title
          current={current}
          onClick={() => {
            studio.send({ type: "open", place });
          }}
        >
          {children}
        </Row.Title>
        {end === undefined ? undefined : <Row.End>{end}</Row.End>}
      </Row.Root>
    </About>
  );
};

/**
 * Brings the row of what is showing into sight. It leaves the list alone while the pointer is on it, because somebody is
 * looking for something there.
 */
const useShown = (now: boolean): RefObject<HTMLDivElement | null> => {
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!now || row.current?.closest("section")?.matches(":hover") === true) return undefined;
    // The scene before may be folding away. After that the row is where it stays.
    const wait = setTimeout(() => row.current?.scrollIntoView({ block: "center", behavior: "smooth" }), 180);
    return () => {
      clearTimeout(wait);
    };
  }, [now]);
  return row;
};

/** A scene whose script never ran. What is wrong with it is among the problems. */
const Missing = ({ script }: { script: string }): ReactElement => {
  const { send } = useStudio();
  return (
    <Tree.Item
      row={
        <Row.Root>
          <Row.Lead>
            <span {...stylex.props(styles.fault)}>
              <Icon name="fault" />
            </span>
          </Row.Lead>
          <Row.Title
            onClick={() => {
              send({ type: "view", view: "problems" });
            }}
          >
            {script}
          </Row.Title>
          <Row.End>Does not run</Row.End>
        </Row.Root>
      }
    />
  );
};

const SceneItem = ({ scene }: { scene: Scene }): ReactElement => {
  const studio = useStudio();
  const { movie, player, scope } = studio;
  const now = useMoment(player, (time) => sceneAt(movie, time) === scene);
  const place = { kind: "scene", scene: scene.script } as const;
  const current = now && scope === "scene";
  const own = useShown(now);
  return (
    <Tree.Item
      open={false}
      holds={now}
      row={
        <About place={place}>
          <Row.Root ref={own} current={current} now={now}>
            <Row.Lead>
              <SceneMark scene={scene} />
            </Row.Lead>
            <Row.Title
              current={current}
              onClick={(event) => {
                press(studio, place, event);
              }}
            >
              <span {...stylex.props(styles.number)}>{scene.number}</span>
              {scene.name}
            </Row.Title>
            <Tree.Toggle of={scene.name} />
            <Row.End>{lasting(scene.end - scene.start)}</Row.End>
          </Row.Root>
        </About>
      }
    >
      <Tree.Children>
        {scene.shots.map((shot) => (
          <ShotItem key={shot.id} scene={scene} shot={shot} />
        ))}
        {scene.takes.map(({ name }) => (
          <Tree.Item
            key={name}
            row={
              <Line place={{ kind: "take", scene: scene.script, id: name }} icon={<Icon name="take" />}>
                {name}
              </Line>
            }
          />
        ))}
      </Tree.Children>
    </Tree.Item>
  );
};

const ShotItem = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => {
  const studio = useStudio();
  const { movie, player, scope } = studio;
  const now = useMoment(player, (time) => sceneAt(movie, time) === scene && shotAt(scene, time).id === shot.id);
  const place = { kind: "shot", scene: scene.script, id: shot.id } as const;
  const current = now && scope === "shot";
  const keys = keysOf(scene, shot.id);
  const own = useShown(now);
  return (
    <Tree.Item
      open={false}
      row={
        <About place={place}>
          <Row.Root ref={own} current={current} now={now}>
            <Row.Lead>
              <ShotMark scene={scene} shot={shot} />
            </Row.Lead>
            <Row.Title
              current={current}
              onClick={(event) => {
                press(studio, place, event);
              }}
            >
              {named(shot.id)}
            </Row.Title>
            <Tree.Toggle of={named(shot.id)} />
            <Row.End>{lasting(shot.end - shot.start)}</Row.End>
          </Row.Root>
        </About>
      }
    >
      <Tree.Children>
        {keys.map((at) => (
          <Tree.Item key={at} row={<KeyLine scene={scene} at={at} />} />
        ))}
      </Tree.Children>
    </Tree.Item>
  );
};

const KeyLine = ({ scene, at }: { scene: Scene; at: number }): ReactElement | undefined => {
  const { player, send } = useStudio();
  const key = scene.keys.at(at);
  const place = { kind: "key", scene: scene.script, at } as const;
  const current = useMoment(player, (time) => key !== undefined && isAt(time, key.film));
  if (!key) return undefined;
  return (
    <About place={place}>
      <Row.Root current={current}>
        <Row.Lead>
          <KindMark of={key} gold />
        </Row.Lead>
        <KeyPeek scene={scene} at={at} side="right">
          <Row.Title
            current={current}
            onClick={() => {
              send({ type: "go", place });
            }}
          >
            {key.why}
          </Row.Title>
        </KeyPeek>
      </Row.Root>
    </About>
  );
};
