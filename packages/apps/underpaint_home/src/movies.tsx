import { Icon, Menu, Scroll, Text, Tile } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { app, type Movie } from "./app.ts";
import { count, near } from "./words.ts";

const styles = stylex.create({
  head: { paddingInline: space.s24, paddingTop: space.s24, paddingBottom: space.s16 },
  grid: { paddingInline: space.s24, paddingBottom: space.s24 },
  none: {
    display: "grid",
    placeContent: "center",
    justifyItems: "center",
    gap: space.s4,
    flex: "1",
    margin: space.s24,
    borderRadius: corner.sheet,
    borderWidth: "1px",
    borderStyle: "dashed",
    borderColor: color.edge,
    textAlign: "center",
  },
  icon: { color: color.quiet, marginBottom: space.s8 },
  blank: {
    display: "grid",
    placeItems: "center",
    aspectRatio: "2.39",
    backgroundColor: color.well,
    color: color.faint,
  },
});

interface Props {
  movies: readonly Movie[];
  attempt: (what: Promise<void>) => void;
}

/** The movies that were opened before, newest first, each with a frame of its own film. */
export const Movies = ({ movies, attempt }: Props): ReactElement => {
  if (movies.length === 0) return <None />;
  return (
    <Scroll>
      <div data-tauri-drag-region {...stylex.props(styles.head)}>
        <Text look="strong" as="h2">
          Movies
        </Text>
      </div>
      <div {...stylex.props(styles.grid)}>
        <Tile.Grid least={260}>
          {movies.map((movie) => (
            <Poster key={movie.folder} movie={movie} attempt={attempt} />
          ))}
        </Tile.Grid>
      </div>
    </Scroll>
  );
};

const Poster = ({ movie, attempt }: { movie: Movie } & Pick<Props, "attempt">): ReactElement => {
  const { folder, title, scenes, poster } = movie;
  return (
    <Menu.Context
      menu={
        <Menu.Item icon="close" onClick={() => attempt(app.forget(folder))}>
          Take off this list
        </Menu.Item>
      }
    >
      <div>
        <Tile.Root>
          {poster === null ? (
            <div {...stylex.props(styles.blank)}>
              <Icon name="scene" size={24} />
            </div>
          ) : (
            <Tile.Picture src={`/posters/${poster}`} shape={2.39} />
          )}
          <Tile.Words>
            <Tile.Title onClick={() => attempt(app.open(folder))}>{title}</Tile.Title>
            <Tile.Meta>
              <span title={folder}>{near(folder)}</span>
              <span>{count(scenes)}</span>
            </Tile.Meta>
          </Tile.Words>
        </Tile.Root>
      </div>
    </Menu.Context>
  );
};

const None = (): ReactElement => (
  <div {...stylex.props(styles.none)}>
    <span {...stylex.props(styles.icon)}>
      <Icon name="scene" size={28} />
    </span>
    <Text look="strong" as="h2">
      Drop the folder of a movie here
    </Text>
    <Text look="note">A movie is a folder of scenes. The ones you open stay on this page.</Text>
  </div>
);
