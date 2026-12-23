import { Avatar, Button, Facts, Icon, Inset, Row, Section, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useState } from "react";

import { clock, named, pictureOf, seconds, shotAt, type Told } from "./desk.ts";
import { iconOf, nameOfKind } from "./kinds.ts";
import { useMoment } from "./player.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  panel: { height: "100%", overflowY: "auto", backgroundColor: color.sheet },
  picture: { width: "100%", backgroundColor: color.well, objectFit: "cover" },
  portrait: { height: "188px", objectPosition: "50% 5%" },
  head: { display: "flex", flexDirection: "column", gap: space.s4, padding: space.s16, paddingBottom: space.s4 },
  kind: { display: "flex", alignItems: "center", gap: space.s4, color: color.key },
  strip: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: space.s6, paddingInline: space.s8 },
  thumb: {
    borderRadius: corner.small,
    overflow: "hidden",
    outlineColor: color.ink,
    boxShadow: { default: `0 0 0 1px ${color.line}`, ":hover": `0 0 0 1px ${color.edge}` },
  },
  prompt: { whiteSpace: "pre-wrap", overflowWrap: "anywhere", userSelect: "text" },
});

/** Everything about what is chosen, or about the shot that is playing. */
export const Inspector = (): ReactElement => {
  const { choice, desk, player } = useStudio();
  const playing = useMoment(player, (time) => shotAt(desk, time).id);
  const inside = (): ReactNode => {
    if (choice?.kind === "scene") return <Scene />;
    if (choice?.kind === "person") return <Person key={choice.id} id={choice.id} />;
    if (choice?.kind === "key") return <Key at={choice.at} />;
    return <Shot id={choice?.id ?? playing} />;
  };
  return <aside {...stylex.props(styles.panel)}>{inside()}</aside>;
};

const Head = ({ title, children }: { title: string; children?: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.head)}>
    <Text as="h2" look="title">
      {title}
    </Text>
    {children}
  </div>
);

const Deeds = ({ deeds, whose = false }: { deeds: readonly Told[]; whose?: boolean }): ReactElement => (
  <>
    {deeds.map((deed) => (
      <Deed key={`${deed.start} ${deed.who} ${deed.does}`} deed={deed} whose={whose} />
    ))}
  </>
);

const Deed = ({ deed, whose }: { deed: Told; whose: boolean }): ReactElement => {
  const { player, people } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.05 && time < (deed.end ?? deed.start + 0.5));
  const person = people.find(({ name }) => name === deed.who);
  return (
    <Row
      whole
      now={now}
      lead={whose && person ? <Avatar {...person} width={18} /> : undefined}
      trail={<Text look="time">{clock(deed.start)}</Text>}
      onClick={() => {
        player.pause();
        player.seek(deed.start);
      }}
    >
      {named(deed.does)}
    </Row>
  );
};

/** The key frames that somebody or something is in. */
const Strip = ({ keys }: { keys: readonly number[] }): ReactElement => {
  const { desk, go } = useStudio();
  return (
    <div {...stylex.props(styles.strip)}>
      {keys.map((at) => (
        <button
          key={at}
          type="button"
          onClick={() => {
            go(desk.keys[at]?.film ?? 0, { kind: "key", at });
          }}
          {...stylex.props(styles.thumb)}
        >
          <img src={desk.stills[at]} alt={desk.keys[at]?.why} {...stylex.props(styles.picture)} />
        </button>
      ))}
    </div>
  );
};

const Person = ({ id }: { id: string }): ReactElement => {
  const { desk, people } = useStudio();
  const person = people.find((one) => one.id === id);
  const cast = desk.scene.cast.find((one) => one.id === id);
  const deeds = desk.shots.flatMap((shot) => shot.deeds.filter((deed) => deed.who === named(id)));
  const keys = desk.keys.flatMap((key, at) => (key.people.includes(id) ? [at] : []));
  return (
    <>
      {person?.picture === undefined ? undefined : (
        <img src={person.picture} alt={person.name} {...stylex.props(styles.picture, styles.portrait)} />
      )}
      <Head title={named(id)}>
        <Text>{cast?.look}</Text>
        <Text look="note">{`${cast?.height.toFixed(2) ?? "?"} m tall`}</Text>
      </Head>
      <Section title="What they do">
        <Deeds deeds={deeds} />
      </Section>
      {keys.length > 0 ? (
        <Section title="Key frames">
          <Strip keys={keys} />
        </Section>
      ) : undefined}
    </>
  );
};

const Key = ({ at }: { at: number }): ReactElement | undefined => {
  const { desk, people, show } = useStudio();
  const key = desk.keys[at];
  if (!key) return undefined;
  return (
    <>
      <img src={desk.stills[at]} alt={key.why} {...stylex.props(styles.picture)} />
      <Head title={key.why}>
        <span {...stylex.props(styles.kind)}>
          <Icon name={iconOf[key.kind]} />
          <Text as="span" look="note">
            {nameOfKind[key.kind]}
          </Text>
        </span>
      </Head>
      <Section title="What the picture settles">
        <Inset>
          <Text>{key.fixes}</Text>
        </Inset>
      </Section>
      <Section title="In the picture">
        {people
          .filter(({ id }) => key.people.includes(id))
          .map((person) => (
            <Row
              key={person.id}
              lead={<Avatar {...person} />}
              onClick={() => {
                show({ choice: { kind: "person", id: person.id } });
              }}
            >
              {person.name}
            </Row>
          ))}
      </Section>
    </>
  );
};

const Shot = ({ id }: { id: string }): ReactElement | undefined => {
  const { desk } = useStudio();
  const shot = desk.shots.find((one) => one.id === id);
  const plan = desk.scene.shots.find((one) => one.id === id);
  if (!shot || !plan) return undefined;
  const room = pictureOf(desk, id);
  return (
    <>
      <Head title={named(id)} />
      <Section>
        <Facts
          facts={[
            ["Time", `${clock(shot.start)} to ${clock(shot.end)}`],
            ["Size", named(plan.size)],
            ["Lens", `${plan.lens} mm`],
            ["Angle", plan.angle && named(plan.angle)],
            ["Side", plan.side && named(plan.side)],
            ["Camera", named(plan.operator ?? "tripod")],
          ]}
        />
      </Section>
      <Section title="What happens">
        <Deeds deeds={shot.deeds} whose />
      </Section>
      {room === undefined ? undefined : (
        <Section title="The room from this camera">
          <Inset>
            <img src={room} alt="The empty room" {...stylex.props(styles.picture)} />
          </Inset>
        </Section>
      )}
    </>
  );
};

const Scene = (): ReactElement => {
  const { desk } = useStudio();
  const place = pictureOf(desk, "place");
  return (
    <>
      {place === undefined ? undefined : <img src={place} alt="The place" {...stylex.props(styles.picture)} />}
      <Head title={named(desk.scene.id)}>
        <Text>{desk.scene.look}</Text>
      </Head>
      <Section>
        <Facts
          facts={[
            ["Script", desk.script],
            ["Length", `${seconds(desk).toFixed(1)} s`],
            ["Picture", desk.scene.picture.join(" by ")],
          ]}
        />
      </Section>
      <Section title="Words for the video model" aside={<Copy text={desk.prompt} />}>
        <Inset>
          <div {...stylex.props(styles.prompt)}>
            <Text>{desk.prompt}</Text>
          </div>
        </Inset>
      </Section>
    </>
  );
};

const Copy = ({ text }: { text: string }): ReactElement => {
  const [done, finish] = useState(false);
  const copy = async (): Promise<void> => {
    try {
      await navigator.clipboard.writeText(text);
      finish(true);
      setTimeout(finish, 1500, false);
    } catch {
      // A page inside another page may not have the right to copy. The words can still be selected.
    }
  };
  return (
    <Button
      onClick={() => {
        void copy();
      }}
    >
      {done ? "Copied" : "Copy"}
    </Button>
  );
};
