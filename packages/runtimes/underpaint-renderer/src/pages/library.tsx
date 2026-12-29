import { Card, Chip, Page, Properties, Status, Text, Tile } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { named } from "../desk.ts";
import { sceneOf } from "../find.ts";
import { entries } from "../kinds.ts";
import {
  coverOf,
  type EntryKind,
  type Item,
  type Library as Shelves,
  missingIn,
  saidBy,
  stretches,
  type Style,
  wordsOf,
} from "../library.ts";
import { About } from "../menus.tsx";
import { useStudio } from "../studio.ts";
import { press } from "../twice.ts";
import { Drawing, Frames, LEAST, SHAPES } from "./pictures.tsx";

const styles = stylex.create({
  page: { paddingInline: space.s8, paddingBottom: space.s32 },
  card: {
    display: "flex",
    flexDirection: "column",
    gap: space.s12,
    padding: space.s12,
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
  },
  cards: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fill, minmax(min(300px, 100%), 1fr))",
    gap: space.s8,
  },
  said: {
    display: "grid",
    gridTemplateColumns: "max-content 1fr",
    columnGap: space.s16,
    rowGap: space.s6,
    margin: 0,
    userSelect: "text",
  },
  value: { margin: 0 },
  scenes: { display: "flex", flexWrap: "wrap", gap: space.s4 },
  dim: { opacity: 0.72 },
});

const KINDS: readonly EntryKind[] = ["character", "extras", "prop", "set"];

/** What a style or a setting says, part by part. */
export const Said = ({ of }: { of: readonly { name: string; value: string }[] }): ReactElement => (
  <dl {...stylex.props(styles.said)}>
    {of.map(({ name, value }) => (
      <div key={name} style={{ display: "contents" }}>
        <dt>
          <Text look="note">{name}</Text>
        </dt>
        <dd {...stylex.props(styles.value)}>
          <Text>{value}</Text>
        </dd>
      </div>
    ))}
  </dl>
);

/** Everybody and everything that the movie shows, in finished pictures, or in grey as long as there is none. */
export const Library = (): ReactElement => {
  const { movie } = useStudio();
  const { library } = movie;
  if (!library) {
    return (
      <Page.Column>
        <Text look="note">Looking through every camera…</Text>
      </Page.Column>
    );
  }
  return (
    <Page.Column wide>
      <div {...stylex.props(styles.page)}>
        <Styled of={library.style} />
        <Settings of={library} />
        {KINDS.map((kind) => (
          <Group key={kind} kind={kind} of={library.items.filter((item) => item.kind === kind)} />
        ))}
      </div>
    </Page.Column>
  );
};

const Styled = ({ of }: { of: Style }): ReactElement => {
  const said = saidBy(of);
  return (
    <Page.Part title="Style of the movie">
      <div {...stylex.props(styles.card)}>
        {said.length === 0 ? (
          <Text look="note">
            Nobody has said yet how this movie is photographed. It stands in movie.ts, as style, and goes into every
            request for a picture or a take.
          </Text>
        ) : (
          <Said of={said} />
        )}
        <Frames of={of.pictures} />
      </div>
    </Page.Part>
  );
};

/** Where and when the scenes happen, one card for each stretch of the movie that shares it. */
const Settings = ({ of }: { of: Shelves }): ReactElement | undefined => {
  const studio = useStudio();
  const all = stretches(of.places);
  if (all.length === 0) return undefined;
  return (
    <Page.Part title="Where and when">
      <div {...stylex.props(styles.cards)}>
        {all.map(({ scene: first, scenes, sequence, setting, style }) => (
          <section key={first} {...stylex.props(styles.card)}>
            {sequence === undefined ? undefined : <Text look="strong">{named(sequence)}</Text>}
            <Said of={[...wordsOf(setting), ...(style ? saidBy(style) : [])]} />
            <Frames of={[...(setting.pictures ?? []), ...(style?.pictures ?? [])]} />
            <div {...stylex.props(styles.scenes)}>
              {scenes.map((script) => {
                const scene = sceneOf(studio.movie, script);
                return (
                  <Chip
                    key={script}
                    onClick={(event) => {
                      press(studio, { kind: "scene", scene: script }, event);
                    }}
                  >
                    {scene ? `${scene.number}. ${scene.name}` : script}
                  </Chip>
                );
              })}
            </div>
          </section>
        ))}
      </div>
    </Page.Part>
  );
};

const Group = ({ kind, of }: { kind: EntryKind; of: readonly Item[] }): ReactElement | undefined => {
  if (of.length === 0) return undefined;
  return (
    <Page.Part title={`${entries[kind].all} ${of.length}`}>
      <Tile.Grid least={LEAST[kind]}>
        {of.map((item) => (
          <ItemTile key={`${item.known} ${item.id}`} of={item} />
        ))}
      </Tile.Grid>
    </Page.Part>
  );
};

const ItemTile = ({ of }: { of: Item }): ReactElement => {
  const studio = useStudio();
  const cover = coverOf(of);
  const missing = missingIn(of);
  const place = { kind: "entry", id: of.id } as const;
  const shows = of.kind === "set" ? "place" : "face";
  return (
    <About place={place}>
      <Tile.Root>
        <Tile.Labelled
          picture={
            cover ? (
              <Tile.Picture src={cover.file} shape={SHAPES[of.kind]} />
            ) : (
              <div {...stylex.props(styles.dim)}>
                <Drawing ways={of.ways} kind={of.kind} shows={shows} />
              </div>
            )
          }
          icon={<Status of={missing === 0 ? "done" : cover?.chosen === true ? "going" : "waiting"} />}
          onClick={(event) => {
            press(studio, place, event);
          }}
        >
          {named(of.id)}
        </Tile.Labelled>
      </Tile.Root>
    </About>
  );
};

/** What the library still needs, in numbers. */
export const LibraryRail = (): ReactElement | undefined => {
  const { movie, send } = useStudio();
  const { library } = movie;
  if (!library) return undefined;
  const { items } = library;
  const whole = items.filter((item) => missingIn(item) === 0).length;
  const strangers = items.filter(({ known }) => !known).length;
  const silent = items.filter(({ described }) => !described).length;
  const next = items.filter((item) => missingIn(item) > 0).slice(0, 8);
  return (
    <>
      <Card.Root title="The library">
        <Properties.Root>
          <Properties.Item name="Complete">
            <Chip look="bare">{`${whole} of ${items.length}`}</Chip>
          </Properties.Item>
          <Properties.Item name="Missing">
            <Chip look="bare">{`${items.reduce((sum, item) => sum + missingIn(item), 0)} pictures`}</Chip>
          </Properties.Item>
          <Properties.Item name="Scenes only">
            <Chip look="bare">{String(strangers)}</Chip>
          </Properties.Item>
          <Properties.Item name="No words">
            <Chip look="bare">{String(silent)}</Chip>
          </Properties.Item>
        </Properties.Root>
      </Card.Root>
      {next.length === 0 ? undefined : (
        <Card.Root title="Most useful next">
          <Properties.Root>
            {next.map((item) => (
              <Properties.Item key={`${item.known} ${item.id}`} name={entries[item.kind].one}>
                <Chip
                  look="bare"
                  icon={entries[item.kind].icon}
                  onClick={() => {
                    send({ type: "open", place: { kind: "entry", id: item.id } });
                  }}
                >
                  {named(item.id)}
                </Chip>
              </Properties.Item>
            ))}
          </Properties.Root>
        </Card.Root>
      )}
    </>
  );
};
