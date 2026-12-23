import { Avatar, FileIcon, Icon, Row, Section, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useRef } from "react";

import { type Desk, named, type Shot, shotAt } from "./desk.ts";
import { useMoment } from "./player.ts";
import { type Choice, useStudio } from "./studio.ts";

const styles = stylex.create({
  list: { height: "100%", overflowY: "auto", paddingBlock: space.s4, backgroundColor: color.sheet },
  key: { color: color.key },
  under: { paddingLeft: space.s16 },
  take: {
    display: "block",
    width: "100%",
    padding: space.s8,
    borderRadius: corner.row,
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineOffset: "-2px",
    outlineColor: color.ink,
  },
  on: { backgroundColor: { default: color.chosen, ":hover": color.chosen } },
  film: { width: "100%", borderRadius: corner.small, backgroundColor: color.well, objectFit: "cover" },
  name: { display: "flex", justifyContent: "space-between", paddingTop: space.s6 },
});

const isChosen = (now: Choice | undefined, kind: Choice["kind"], id: string | number): boolean =>
  now?.kind === kind && (("id" in now && now.id === id) || ("at" in now && now.at === id));

/** What the scene is made of. */
export const Navigator = (): ReactElement => {
  const { desk, people, choice, show } = useStudio();
  return (
    <nav aria-label="Contents" {...stylex.props(styles.list)}>
      <Section>
        <Row
          pressed={choice?.kind === "scene"}
          lead={<FileIcon name={desk.script} />}
          onClick={() => {
            show({ choice: { kind: "scene" } });
          }}
        >
          {named(desk.scene.id)}
        </Row>
      </Section>
      <Section title="Shots">
        {desk.shots.map((shot) => (
          <ShotRows key={shot.id} shot={shot} desk={desk} />
        ))}
      </Section>
      <Section title="Cast">
        {people.map((person) => (
          <Row
            key={person.id}
            pressed={isChosen(choice, "person", person.id)}
            lead={<Avatar {...person} />}
            onClick={() => {
              show({ choice: { kind: "person", id: person.id } });
            }}
          >
            {person.name}
          </Row>
        ))}
      </Section>
      {desk.takes.length > 0 ? (
        <Section title="Takes">
          {desk.takes.map((take) => (
            <Take key={take.name} {...take} />
          ))}
        </Section>
      ) : undefined}
    </nav>
  );
};

const ShotRows = ({ shot, desk }: { shot: Shot; desk: Desk }): ReactElement => {
  const { choice, go, player } = useStudio();
  const now = useMoment(player, (time) => shotAt(desk, time).id === shot.id);
  const keys = desk.keys.flatMap((key, at) => (key.shot === shot.id ? [{ key, at }] : []));
  return (
    <>
      <Row
        pressed={isChosen(choice, "shot", shot.id)}
        now={now}
        lead={<Icon name="camera" />}
        trail={<Text look="time">{`${(shot.end - shot.start).toFixed(1)} s`}</Text>}
        onClick={() => {
          go(shot.start, { kind: "shot", id: shot.id });
        }}
      >
        {named(shot.id)}
      </Row>
      <div {...stylex.props(styles.under)}>
        {keys.map(({ key, at }) => (
          <Row
            key={key.film}
            pressed={isChosen(choice, "key", at)}
            lead={
              <span {...stylex.props(styles.key)}>
                <Icon name="diamond" size={12} />
              </span>
            }
            trail={<Text look="time">{key.film.toFixed(1)}</Text>}
            onClick={() => {
              go(key.film, { kind: "key", at });
            }}
          >
            {key.why}
          </Row>
        ))}
      </div>
    </>
  );
};

/** A finished film. The pointer runs through it, and a click puts it beside the stage. */
const Take = ({ name, file }: { name: string; file: string }): ReactElement => {
  const { desk, take, show } = useStudio();
  const film = useRef<HTMLVideoElement>(null);
  const [wide, high] = desk.scene.picture;
  const on = take === name;
  return (
    <button
      type="button"
      aria-pressed={on}
      onPointerMove={(event) => {
        const box = event.currentTarget.getBoundingClientRect();
        const video = film.current;
        if (video?.duration) video.currentTime = ((event.clientX - box.left) / box.width) * video.duration;
      }}
      onClick={() => {
        show(on ? { take: undefined } : { take: name, view: "stage", through: true });
      }}
      {...stylex.props(styles.take, on && styles.on)}
    >
      <video
        ref={film}
        src={`${file}#t=1`}
        muted
        playsInline
        preload="metadata"
        style={{ aspectRatio: `${wide} / ${high}` }}
        {...stylex.props(styles.film)}
      />
      <span {...stylex.props(styles.name)}>
        <Text as="span" look="strong">
          {name}
        </Text>
      </span>
    </button>
  );
};
