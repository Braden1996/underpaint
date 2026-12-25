import { Card, Chip, Page, Properties, Text } from "@underpaint/design";
import { color, corner, leading, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useState } from "react";

import { Copy } from "../copy.tsx";
import { lasting, short } from "../desk.ts";
import { type Line, linesIn } from "../markdown.ts";
import { type Scene, total } from "../movie.ts";
import type { Place } from "../places.ts";
import { useStudio } from "../studio.ts";
import { press } from "../twice.ts";
import { begin } from "../begin.ts";

const styles = stylex.create({
  intro: { display: "flex", alignItems: "center", gap: space.s16, paddingBottom: space.s16 },
  words: { flex: "1" },
  body: { userSelect: "text", overflowWrap: "anywhere" },
  head: {
    paddingTop: space.s24,
    paddingBottom: space.s8,
    fontSize: size.read,
    lineHeight: leading.read,
    fontWeight: 600,
    color: color.ink,
  },
  item: { paddingBlock: "3px", paddingLeft: "14px", textIndent: "-14px" },
  deeper: { marginLeft: "20px" },
  text: { paddingBottom: space.s12 },
  link: {
    fontWeight: 600,
    color: { default: color.ink, ":hover": color.accentInk },
    borderRadius: corner.small,
    outlineColor: color.accent,
  },
  shots: { display: "flex", gap: space.s4, paddingBottom: space.s12 },
  shot: (share: number) => ({ flex: `${share} ${share} 0` }),
  still: { width: "100%", height: "72px", objectFit: "cover", borderRadius: corner.small, backgroundColor: color.well },
});

/** The whole movie in words, as a video model gets it. Nobody writes it: it is worked out from the scripts every time. */
export const Brief = (): ReactElement => {
  const { movie, brief, live } = useStudio();
  const [words, put] = useState<string>();
  useEffect(() => {
    let late = false;
    const read = async (): Promise<void> => {
      const next = await brief();
      if (!late) put(next);
    };
    begin(read());
    return () => {
      late = true;
    };
    // Another movie object means that a script has changed.
  }, [brief, movie]);
  return (
    <Page.Column>
      <div {...stylex.props(styles.intro)}>
        <div {...stylex.props(styles.words)}>
          <Text look="note">
            {live
              ? "Worked out from the scenes, just now. Nobody writes it, so it always says what the movie does."
              : "Worked out from the scenes when this page was made. Nobody writes it."}
          </Text>
        </div>
        <Copy text={brief} label="Copy the brief" />
      </div>
      <div {...stylex.props(styles.body)}>
        {words === undefined ? <Text look="note">Reading every scene…</Text> : undefined}
        {[...linesIn(words ?? "").entries()].map(([at, line]) => (
          // The lines have no names, and the whole of it is new after every change.
          <Said key={`${at} ${line.kind}`} line={line} />
        ))}
      </div>
    </Page.Column>
  );
};

const Said = ({ line }: { line: Line }): ReactElement => {
  const { movie } = useStudio();
  const { kind, words } = line;
  if (kind === "title") {
    return (
      <Text as="h2" look="title">
        {words}
      </Text>
    );
  }
  if (kind === "head") {
    const scene = movie.scenes.find(({ number }) => words.startsWith(`Scene ${number}.`));
    return (
      <>
        <h3 {...stylex.props(styles.head)}>{scene ? <Link to={sceneOf(scene)}>{words}</Link> : words}</h3>
        {scene ? <Stills of={scene} /> : undefined}
      </>
    );
  }
  if (kind === "text") {
    return (
      <div {...stylex.props(styles.text)}>
        <Text>{words}</Text>
      </div>
    );
  }
  const { name } = line;
  const person = movie.cast.find((one) => one.name === name);
  const thing = [...movie.props, ...movie.dressing].find((one) => one.name === name);
  const place: Place | undefined = person ? { kind: "person", id: person.id } : thing && { kind: "prop", id: thing.id };
  return (
    <div {...stylex.props(styles.item, line.deep && styles.deeper)}>
      <Text>
        {"– "}
        {name === undefined ? undefined : place ? <Link to={place}>{name}</Link> : <strong>{name}</strong>}
        {words}
      </Text>
    </div>
  );
};

const sceneOf = ({ script }: Scene): Place => ({ kind: "scene", scene: script });

const Link = ({ to, children }: { to: Place; children: string }): ReactElement => {
  const studio = useStudio();
  return (
    <button
      type="button"
      onClick={(event) => {
        press(studio, to, event);
      }}
      {...stylex.props(styles.link)}
    >
      {children}
    </button>
  );
};

/** The first picture of each shot, as wide as the shot is long. */
const Stills = ({ of }: { of: Scene }): ReactElement => (
  <div {...stylex.props(styles.shots)}>
    {of.shots.map((shot) => (
      <div key={shot.id} {...stylex.props(styles.shot(shot.end - shot.start))}>
        <img
          src={of.thumbs.at(of.keys.findIndex((key) => key.shot === shot.id))}
          alt=""
          loading="lazy"
          {...stylex.props(styles.still)}
        />
      </div>
    ))}
  </div>
);

export const BriefRail = (): ReactElement => {
  const { movie, send } = useStudio();
  const shots = movie.scenes.flatMap((scene) => scene.shots);
  const paint = movie.frames.filter(({ key }) => key.paint).length;
  const billed = movie.cast.filter((person) => person.role === "cast").length;
  const spoken = movie.cast.reduce((sum, { speaks }) => sum + speaks, 0);
  const facts = [
    ["Duration", "clock", short(movie.seconds)],
    ["Scenes", "scene", String(movie.scenes.length)],
    ["Shots", "camera", `${shots.length}, ${lasting(total(shots) / Math.max(1, shots.length))} on average`],
    ["Key frames", "diamond", `${movie.frames.length}, ${paint} for the model`],
    ["Cast", "person", `${billed}, and ${movie.cast.length - billed} extras`],
    ["Props", "prop", `${movie.props.length}, ${movie.dressing.length} on the set`],
    ["Speaking", "line", spoken > 0 ? lasting(spoken) : "Nobody speaks"],
  ] as const;
  return (
    <>
      <Card.Root title="The movie">
        <Properties.Root>
          {facts.map(([name, icon, value]) => (
            <Properties.Item key={name} name={name}>
              <Chip
                look="bare"
                icon={icon}
                onClick={
                  name === "Shots" || name === "Scenes"
                    ? () => {
                        send({ type: "view", view: "board" });
                      }
                    : undefined
                }
              >
                {value}
              </Chip>
            </Properties.Item>
          ))}
        </Properties.Root>
      </Card.Root>
      {movie.look === "" ? undefined : (
        <Card.Root title="Look of every scene">
          <Card.Body>
            <Text>{movie.look}</Text>
          </Card.Body>
        </Card.Root>
      )}
    </>
  );
};
