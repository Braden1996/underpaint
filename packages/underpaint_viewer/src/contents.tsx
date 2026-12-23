import { Avatar, Icon, IconButton, Row, Sidebar, Text, Tree } from "@underpaint/design";
import { color, corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { type Key, named, type Shot, shotAt } from "./desk.ts";
import { things } from "./kinds.ts";
import { KeyPeek, KindMark, ShotMark } from "./marks.tsx";
import { About, SceneMenu } from "./menus.tsx";
import { isSame, type Place } from "./places.ts";
import { useMoment } from "./player.ts";
import { howOf, useStudio } from "./studio.ts";

const styles = stylex.create({
  gap: { flex: "1" },
  live: { display: "grid", placeItems: "center", width: "16px" },
  dot: { width: "6px", height: "6px", borderRadius: corner.round, backgroundColor: color.ready },
  broken: { backgroundColor: color.fault },
  still: { backgroundColor: color.faint },
  foot: { display: "flex", alignItems: "center", gap: "8px", paddingLeft: "8px" },
});

const VIEWS = ["stage", "board", "shots", "brief"] as const;

/** What the scene is made of. A click opens it as the page. */
export const Contents = (): ReactElement => {
  const { desk, people, show, live, fault } = useStudio();
  const problems = desk.findings.length + (fault === undefined ? 0 : 1);
  return (
    <Sidebar.Root label="Contents">
      <Sidebar.Head>
        <SceneMenu />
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
      <Sidebar.Scroll>
        <Sidebar.Links>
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
        <Sidebar.Group title="Shots">
          <Tree.Root label="Shots">
            {desk.shots.map((shot) => (
              <ShotItem key={shot.id} shot={shot} />
            ))}
          </Tree.Root>
        </Sidebar.Group>
        <Sidebar.Group title="Cast">
          <Sidebar.Links>
            {people.map((person) => (
              <Line
                key={person.id}
                place={{ kind: "person", id: person.id }}
                icon={<Avatar {...person} width={16} />}
                menu
              >
                {person.name}
              </Line>
            ))}
          </Sidebar.Links>
        </Sidebar.Group>
        {desk.takes.length > 0 ? (
          <Sidebar.Group title="Takes">
            <Sidebar.Links>
              {desk.takes.map(({ name }) => (
                <Line key={name} place={{ kind: "take", id: name }} icon={<Icon name="take" />} menu>
                  {name}
                </Line>
              ))}
            </Sidebar.Links>
          </Sidebar.Group>
        ) : undefined}
      </Sidebar.Scroll>
      <Sidebar.Foot>
        <span {...stylex.props(styles.foot)}>
          <span {...stylex.props(styles.live)}>
            <i {...stylex.props(styles.dot, !live && styles.still, fault !== undefined && styles.broken)} />
          </span>
          <Text as="span" look="note" cut>
            {desk.script}
          </Text>
        </span>
      </Sidebar.Foot>
    </Sidebar.Root>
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
  const row = (
    <Row.Root current={current}>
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

const ShotItem = ({ shot }: { shot: Shot }): ReactElement => {
  const { desk, player, place: here, open } = useStudio();
  const now = useMoment(player, (time) => shotAt(desk, time).id === shot.id);
  const place: Place = { kind: "shot", id: shot.id };
  const current = isSame(here, place);
  const keys = desk.keys.flatMap((key, at) => (key.shot === shot.id ? [{ key, at }] : []));
  return (
    <Tree.Item
      row={
        <About place={place}>
          <Row.Root current={current} now={now}>
            <Row.Lead>
              <ShotMark shot={shot} />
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
            <Row.End>{`${(shot.end - shot.start).toFixed(1)} s`}</Row.End>
          </Row.Root>
        </About>
      }
    >
      <Tree.Children>
        {keys.map(({ key, at }) => (
          <Tree.Item key={key.film} row={<KeyLine at={at} of={key} />} />
        ))}
      </Tree.Children>
    </Tree.Item>
  );
};

const KeyLine = ({ at, of }: { at: number; of: Key }): ReactElement => {
  const { place: here, open } = useStudio();
  const place: Place = { kind: "key", at };
  const current = isSame(here, place);
  return (
    <About place={place}>
      <Row.Root current={current}>
        <Row.Lead>
          <KindMark of={of} gold />
        </Row.Lead>
        <KeyPeek at={at} side="right">
          <Row.Title
            current={current}
            onClick={(event) => {
              open(place, howOf(event));
            }}
          >
            {of.why}
          </Row.Title>
        </KeyPeek>
      </Row.Root>
    </About>
  );
};
