import { Button, Hotkey, Mark, native, Row, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useState } from "react";

import { type About, app } from "./app.ts";

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    flex: "none",
    width: "300px",
    gap: space.s24,
    paddingInline: space.s16,
    paddingBottom: space.s16,
    /** The buttons of the window stand here on a Mac. */
    paddingTop: { default: space.s24, ":is([data-system=macos] *)": "64px" },
  },
  name: { display: "grid", justifyItems: "start", gap: space.s12, paddingInline: space.s6, color: color.ink },
  words: { display: "grid", gap: space.s2 },
  ways: { display: "grid", gap: space.s2 },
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
    minHeight: "28px",
    paddingInline: space.s6,
  },
});

interface Props {
  about: About | undefined;
  attempt: (what: Promise<void>) => void;
}

/** The keys of the menus, as this system writes them. */
const keyed = (letter: string): string => (native()?.system === "macos" ? `⌘ ${letter}` : `Ctrl ${letter}`);

/** What a person can begin with. */
export const Begin = ({ about, attempt }: Props): ReactElement => (
  <aside data-tauri-drag-region="deep" {...stylex.props(styles.root)}>
    <div {...stylex.props(styles.name)}>
      <Mark size={36} />
      <div {...stylex.props(styles.words)}>
        <Text look="title" as="h1">
          Underpaint
        </Text>
        <Text look="note">Your agent writes the film. You watch it here.</Text>
      </div>
    </div>
    <div {...stylex.props(styles.ways)}>
      <Way icon="scene" name="Open a movie" hotkey={keyed("O")} onClick={() => attempt(app.pick())} />
      <Way icon="plus" name="New movie" hotkey={keyed("N")} onClick={() => attempt(app.create())} />
      <Way icon="take" name="See the examples" onClick={() => attempt(app.example())} />
    </div>
    <span {...stylex.props(styles.gap)} />
    <Agent attempt={attempt} />
    <div {...stylex.props(styles.foot)}>
      <Text look="time" as="span">
        {about?.version ?? ""}
      </Text>
      {typeof about?.update === "string" ? (
        <Button look="filled" small onClick={() => attempt(app.update())}>
          {`Install ${about.update}`}
        </Button>
      ) : undefined}
    </div>
  </aside>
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
          attempt(app.copyWords());
          mark(true);
        }}
      >
        {copied ? "Copied" : "Copy for your agent"}
      </Button>
    </div>
  );
};
