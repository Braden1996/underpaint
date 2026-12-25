import { Button, Hotkey, Mark, Row, Sidebar, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useState } from "react";

import { type About, hello, home } from "@underpaint/bridge";

const styles = stylex.create({
  /** It stands where the name of a movie stands on its desk. */
  name: { display: "flex", alignItems: "center", gap: space.s6, paddingLeft: space.s8, color: color.ink },
  words: { display: "grid", gap: space.s2 },
  body: { display: "flex", flexDirection: "column", flex: "1", paddingInline: space.s12 },
  gap: { flex: "1" },
  agent: {
    display: "grid",
    justifyItems: "start",
    gap: space.s12,
    padding: space.s12,
    borderRadius: corner.sheet,
    backgroundColor: color.card,
    boxShadow: color.lift,
  },
  foot: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    width: "100%",
    paddingLeft: space.s8,
  },
});

interface Props {
  about: About | undefined;
  attempt: (what: Promise<void>) => void;
}

/** The keys of the menus, as this system writes them. */
const keyed = (letter: string): string => (hello()?.system === "macos" ? `⌘ ${letter}` : `Ctrl ${letter}`);

/** What a person can begin with. */
export const Begin = ({ about, attempt }: Props): ReactElement => (
  <Sidebar.Root label="Begin">
    <Sidebar.Head>
      <span {...stylex.props(styles.name)}>
        <Mark size={16} />
        <Text look="strong" as="span">
          Underpaint
        </Text>
      </span>
    </Sidebar.Head>
    <div {...stylex.props(styles.body)}>
      <Sidebar.Links>
        <Way icon="scene" name="Open a movie" hotkey={keyed("O")} onClick={() => attempt(home.pick())} />
        <Way icon="plus" name="New movie" hotkey={keyed("N")} onClick={() => attempt(home.create())} />
        <Way icon="take" name="See the examples" onClick={() => attempt(home.example())} />
      </Sidebar.Links>
      <span {...stylex.props(styles.gap)} />
      <Agent attempt={attempt} />
    </div>
    <Sidebar.Foot>
      <span {...stylex.props(styles.foot)}>
        <Text look="time" as="span">
          {about === undefined || about.version === "0.0.0" ? "" : `Version ${about.version}`}
        </Text>
        {typeof about?.update === "string" ? (
          <Button look="filled" small onClick={() => attempt(home.install())}>
            {`Install ${about.update}`}
          </Button>
        ) : undefined}
      </span>
    </Sidebar.Foot>
  </Sidebar.Root>
);

interface WayProps {
  icon: "scene" | "plus" | "take";
  name: string;
  hotkey?: string;
  onClick: () => void;
}

const Way = ({ icon, name, hotkey, onClick }: WayProps): ReactElement => (
  <Row.Root>
    <Row.Lead icon={icon} />
    <Row.Title onClick={onClick}>{name}</Row.Title>
    {hotkey === undefined ? undefined : (
      <Row.End>
        <Hotkey>{hotkey}</Hotkey>
      </Row.End>
    )}
  </Row.Root>
);

/** Nobody writes a scene in this app, so it says who does. */
const Agent = ({ attempt }: Pick<Props, "attempt">): ReactElement => {
  const [copied, mark] = useState(false);
  useEffect(() => {
    if (!copied) return undefined;
    const wait = setTimeout(() => {
      mark(false);
    }, 2400);
    return () => {
      clearTimeout(wait);
    };
  }, [copied]);
  return (
    <div {...stylex.props(styles.agent)}>
      <div {...stylex.props(styles.words)}>
        <Text look="strong">Start with your agent</Text>
        <Text look="note">These words tell it where Underpaint is and how to plan a film with it.</Text>
      </div>
      <Button
        icon={copied ? "check" : "copy"}
        onClick={() => {
          attempt(home.copyWords());
          mark(true);
        }}
      >
        {copied ? "Copied" : "Copy for your agent"}
      </Button>
    </div>
  );
};
