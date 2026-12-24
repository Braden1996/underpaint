import { Avatar, BadgeIcon, type Found, Icon, IconButton, Row, Sidebar, Text, Tree } from "@underpaint/design";
import { color, corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type RefObject, useEffect, useRef } from "react";

import { lasting, named, type Shot } from "./desk.ts";
import { badges, roles, things } from "./kinds.ts";
import { describe, KeyPeek, KindMark, SceneMark, ShotMark } from "./marks.tsx";
import { About, MovieMenu } from "./menus.tsx";
import { keysOf, sceneAt, shotAt } from "./find.ts";
import { faceOf } from "./faces.ts";
import { isPerson, ordered, type Role, type Scene, type Subject } from "./movie.ts";
import { isSame, type Place } from "./places.ts";
import { useMoment } from "./player.ts";
import { howOf, type Studio, useStudio } from "./studio.ts";

const styles = stylex.create({
  gap: { flex: "1" },
  live: { display: "grid", placeItems: "center", width: "16px" },
  dot: { width: "6px", height: "6px", borderRadius: corner.round, backgroundColor: color.ready },
  broken: { backgroundColor: color.fault },
  still: { backgroundColor: color.faint },
  foot: { display: "flex", alignItems: "center", gap: "8px", paddingLeft: "8px" },
  number: { color: color.faint, fontVariantNumeric: "tabular-nums", paddingRight: "6px" },
});

const VIEWS = ["stage", "board", "brief"] as const;

/** A page, as the window that finds things shows it. */
const foundOf = (studio: Studio, place: Place, group: string, trail?: string): Found => {
  const { name, icon, trail: own } = describe(studio, place);
  return {
    id: JSON.stringify(place),
    group,
    label: name,
    lead: icon,
    trail: <Text look="time">{trail ?? own}</Text>,
    run: () => {
      studio.open(place);
    },
  };
};

/** Every scene with its shots. */
const scenesOf = (studio: Studio): Found[] =>
  studio.movie.scenes.flatMap(({ script, number, name, shots }) => [
    foundOf(studio, { kind: "scene", scene: script }, `${number}. ${name}`),
    ...shots.map(({ id }) => foundOf(studio, { kind: "shot", scene: script, id }, `${number}. ${name}`)),
  ]);

/** The whole movie: its scenes with their shots and key frames, its cast and its props. A press opens a page. */
export const Contents = (): ReactElement => {
  const studio = useStudio();
  const { movie, show, live, faults, order } = studio;
  const problems = movie.scenes.reduce((sum, { findings }) => sum + findings.length, faults.size);
  const all = ordered([...movie.cast, ...movie.props, ...movie.dressing], order);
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
            show({ finding: "here" });
          }}
        />
      </Sidebar.Head>
      <Sidebar.Lists>
        <Sidebar.Links apart>
          {VIEWS.map((kind) => (
            <Line key={kind} place={{ kind }} icon={<Icon name={things[kind].icon} />}>
              {things[kind].name}
            </Line>
          ))}
          {problems > 0 ? (
            <Line place={{ kind: "problems" }} icon={<Icon name="fault" />} end={String(problems)}>
              {things.problems.name}
            </Line>
          ) : undefined}
        </Sidebar.Links>
        <Sidebar.Group title="Scenes" icon="scene" count={movie.scenes.length} weight={2} all={() => scenesOf(studio)}>
          <Tree.Root label="Scenes">
            {movie.scenes.map((scene) => (
              <SceneItem key={scene.script} scene={scene} />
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
            {live ? "Follows the scripts" : `${movie.scenes.length} scenes, ${lasting(movie.seconds)}`}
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
      open={role === "cast" || role === "prop"}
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
            menu
          >
            {one.name}
          </Line>
        ))}
      </Sidebar.Links>
    </Sidebar.Group>
  );
};

interface LineProps {
  place: Place;
  icon: ReactElement;
  end?: string;
  /** Whether the other button of the mouse opens a menu. */
  menu?: boolean;
  children: string;
}

const Line = ({ place, icon, end, menu = false, children }: LineProps): ReactElement => {
  const studio = useStudio();
  const current = isSame(studio.place, place);
  const own = useShown(current);
  const row = (
    <Row.Root ref={own} current={current}>
      <Row.Lead>{icon}</Row.Lead>
      <Row.Title
        current={current}
        onClick={(event) => {
          studio.open(place, howOf(event));
        }}
      >
        {children}
      </Row.Title>
      {end === undefined ? undefined : <Row.End>{end}</Row.End>}
    </Row.Root>
  );
  return menu ? <About place={place}>{row}</About> : row;
};

/** Brings the row of the page in front into sight. */
const useShown = (current: boolean): RefObject<HTMLDivElement | null> => {
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (current) row.current?.scrollIntoView({ block: "nearest" });
  }, [current]);
  return row;
};

const SceneItem = ({ scene }: { scene: Scene }): ReactElement => {
  const { movie, player, place: here, open } = useStudio();
  const now = useMoment(player, (time) => sceneAt(movie, time) === scene);
  const place: Place = { kind: "scene", scene: scene.script };
  const current = isSame(here, place);
  const own = useShown(current);
  const holds = "scene" in here && here.scene === scene.script;
  return (
    <Tree.Item
      open={scene.number === 1}
      holds={holds}
      row={
        <About place={place}>
          <Row.Root ref={own} current={current} now={now}>
            <Row.Lead>
              <SceneMark scene={scene} />
            </Row.Lead>
            <Row.Title
              current={current}
              onClick={(event) => {
                open(place, howOf(event));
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
              <Line place={{ kind: "take", scene: scene.script, id: name }} icon={<Icon name="take" />} menu>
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
  const { movie, player, place: here, open } = useStudio();
  const now = useMoment(player, (time) => sceneAt(movie, time) === scene && shotAt(scene, time).id === shot.id);
  const place: Place = { kind: "shot", scene: scene.script, id: shot.id };
  const current = isSame(here, place);
  const keys = keysOf(scene, shot.id);
  const own = useShown(current);
  const holds = here.kind === "key" && here.scene === scene.script && keys.includes(here.at);
  return (
    <Tree.Item
      open={false}
      holds={holds}
      row={
        <About place={place}>
          <Row.Root ref={own} current={current} now={now}>
            <Row.Lead>
              <ShotMark scene={scene} shot={shot} />
            </Row.Lead>
            <Row.Title
              current={current}
              onClick={(event) => {
                open(place, howOf(event));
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
  const { place: here, open } = useStudio();
  const key = scene.keys.at(at);
  const place: Place = { kind: "key", scene: scene.script, at };
  const current = isSame(here, place);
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
            onClick={(event) => {
              open(place, howOf(event));
            }}
          >
            {key.why}
          </Row.Title>
        </KeyPeek>
      </Row.Root>
    </About>
  );
};
