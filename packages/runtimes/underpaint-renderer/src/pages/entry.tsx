import { Card, Chip, Page, Properties, Status, Text, Tile } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { Copy } from "../copy.tsx";
import { lasting, named } from "../desk.ts";
import { sceneOf } from "../find.ts";
import { entries, jobs } from "../kinds.ts";
import type { Item, Way } from "../library.ts";
import { everything, isPerson } from "../movie.ts";
import type { Being } from "../places.ts";
import { useStudio } from "../studio.ts";
import { press } from "../twice.ts";
import { useNarrow } from "../width.ts";
import { Drawing, Finished, LEAST, SHAPES } from "./pictures.tsx";

const styles = stylex.create({
  page: { paddingInline: space.s8, paddingBottom: space.s24 },
  words: { display: "flex", alignItems: "flex-start", gap: space.s8, paddingBottom: space.s12, userSelect: "text" },
  text: { flex: "1" },
  dim: { opacity: 0.5 },
  body: { paddingInline: space.s12, paddingBottom: space.s12 },
});

/** Somebody or something of the library: its words, and every version with its pictures and those that are missing. */
export const EntryWindow = ({ of }: { of: Item }): ReactElement => {
  const { movie } = useStudio();
  const narrow = useNarrow();
  const called = new Set(of.ways.flatMap(({ names }) => names.map(({ id }) => id)));
  const told = everything(movie)
    .filter(({ id }) => called.has(id))
    .flatMap(({ looks }) => looks.flatMap(({ look }) => look.words ?? []))
    .at(0);
  return (
    <Page.Body rail={narrow ? undefined : <EntryRail of={of} />}>
      <Page.Column wide>
        <div {...stylex.props(styles.page)}>
          <Page.Part title="In every picture">
            <div {...stylex.props(styles.words)}>
              <div {...stylex.props(styles.text)}>
                <Text>{of.look ?? told ?? "Nobody has said yet how this looks."}</Text>
                {of.known ? undefined : (
                  <Text look="note">
                    Only the scenes know this. In the library it would be described and pictured once, for all of them.
                  </Text>
                )}
              </div>
              {of.look === undefined ? undefined : <Copy text={of.look} label="Copy the words" />}
            </div>
            {of.pictures.length === 0 ? undefined : (
              <Tile.Grid least={LEAST[of.kind]}>
                {of.pictures.map((picture) => (
                  <Finished key={picture.file} of={picture} shape={SHAPES[of.kind]} />
                ))}
              </Tile.Grid>
            )}
          </Page.Part>
          {of.ways.map((way) => (
            <Version key={way.version ?? ""} of={way} item={of} />
          ))}
          {narrow ? <EntryRail of={of} /> : undefined}
        </div>
      </Page.Column>
    </Page.Body>
  );
};

/** One version: the pictures that are there, and a grey place for each one that the scenes still ask for. */
const Version = ({ of, item }: { of: Way; item: Item }): ReactElement => (
  <Page.Part title={of.version === undefined ? "Pictures" : named(of.version)}>
    {of.look === undefined ? undefined : (
      <div {...stylex.props(styles.words)}>
        <div {...stylex.props(styles.text)}>
          <Text>{of.look}</Text>
        </div>
        <Copy text={of.look} label="Copy the words" />
      </div>
    )}
    {of.names.length === 0 ? <Text look="note">No camera sees this.</Text> : undefined}
    <Tile.Grid least={LEAST[item.kind]}>
      {of.pictures.map((picture) => (
        <Finished key={picture.file} of={picture} shape={SHAPES[item.kind]} />
      ))}
      {of.missing.map((shows) => (
        <Tile.Root key={shows}>
          <Tile.Frame
            picture={
              <div {...stylex.props(styles.dim)}>
                <Drawing ways={[of]} kind={item.kind} shows={shows} />
              </div>
            }
            icon={<Status of="waiting" />}
            end="missing"
          >
            {jobs[shows]}
          </Tile.Frame>
        </Tile.Root>
      ))}
    </Tile.Grid>
  </Page.Part>
);

/** Where the scenes have it, and what has to be right in every picture. */
const EntryRail = ({ of }: { of: Item }): ReactElement => {
  const studio = useStudio();
  const { movie } = studio;
  const names = of.ways.flatMap((way) => way.names);
  const scenes = [...new Set(names.map(({ scene }) => scene))].flatMap((script) => sceneOf(movie, script) ?? []);
  const called = new Set(names.map(({ id }) => id));
  const there = everything(movie).filter(({ id }) => of.kind !== "set" && called.has(id));
  return (
    <>
      <Card.Root title="Properties">
        <Properties.Root>
          <Properties.Item name="Kind">
            <Chip look="bare" icon={entries[of.kind].icon}>
              {entries[of.kind].one}
            </Chip>
          </Properties.Item>
          <Properties.Item name="On screen">
            <Chip look="bare" icon="eye">
              {lasting(of.ways.reduce((sum, { seconds }) => sum + seconds, 0))}
            </Chip>
          </Properties.Item>
          {scenes.length === 0 ? undefined : (
            <Properties.Item name="Scenes">
              {scenes.map((scene) => (
                <Chip
                  key={scene.script}
                  onClick={(event) => {
                    press(studio, { kind: "scene", scene: scene.script }, event);
                  }}
                >
                  {String(scene.number)}
                </Chip>
              ))}
            </Properties.Item>
          )}
          {there.length === 0 ? undefined : (
            <Properties.Item name="On the stage">
              {there.map((one) => {
                const place: Being = { kind: isPerson(one) ? "person" : "prop", id: one.id };
                return (
                  <Chip
                    key={one.id}
                    onClick={(event) => {
                      press(studio, place, event);
                    }}
                  >
                    {one.name}
                  </Chip>
                );
              })}
            </Properties.Item>
          )}
        </Properties.Root>
      </Card.Root>
      <Lines title="Always" of={of.keep} />
      <Lines title="Never" of={of.avoid} />
    </>
  );
};

const Lines = ({ title, of }: { title: string; of: readonly string[] }): ReactElement | undefined =>
  of.length === 0 ? undefined : (
    <Card.Root title={title}>
      <div {...stylex.props(styles.body)}>
        {of.map((line) => (
          <Text key={line}>{line}</Text>
        ))}
      </div>
    </Card.Root>
  );
