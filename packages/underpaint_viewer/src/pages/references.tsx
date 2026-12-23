import { Page, Status, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useState } from "react";

import { Copy } from "../copy.tsx";
import { type Dressed, isPerson, type Scene, type Subject } from "../movie.ts";
import { useStudio } from "../studio.ts";

const styles = stylex.create({
  card: {
    marginBottom: space.s8,
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.card,
    boxShadow: color.lift,
  },
  sheet: { display: "block", width: "100%", minHeight: "120px", backgroundColor: color.ground },
  foot: { display: "flex", alignItems: "center", gap: space.s8, padding: space.s12 },
  words: { flex: "1", userSelect: "text" },
  pictures: { display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(200px, 1fr))", gap: space.s8 },
  picture: {
    width: "100%",
    maxHeight: "420px",
    objectFit: "contain",
    borderRadius: corner.row,
    backgroundColor: color.well,
    boxShadow: color.lift,
  },
  none: { display: "flex", alignItems: "center", gap: space.s8 },
});

/** "Scene 1", or "Scenes 1, 2 and 18". */
export const inScenes = (scenes: readonly Scene[]): string => {
  const numbers = scenes.map(({ number }) => String(number));
  const last = numbers.pop() ?? "";
  return numbers.length === 0 ? `Scene ${last}` : `Scenes ${numbers.join(", ")} and ${last}`;
};

/** How many pictures say how they look. */
export const referencesOf = ({ pictures, looks }: Subject): number =>
  pictures.length + looks.filter(({ drawn }) => drawn).length;

/** Everything that fixes how somebody or something looks: the finished pictures, and a sheet drawn from the script. */
export const References = ({ of }: { of: Subject }): ReactElement => (
  <>
    <Page.Part title="Finished pictures">
      {of.pictures.length === 0 ? (
        <div {...stylex.props(styles.none)}>
          <Status of="waiting" />
          <Text look="note">
            None yet. A picture that the script names as an image stands here, and goes to the video model.
          </Text>
        </div>
      ) : (
        <div {...stylex.props(styles.pictures)}>
          {of.pictures.map((picture) => (
            <img key={picture} src={picture} alt={of.name} {...stylex.props(styles.picture)} />
          ))}
        </div>
      )}
    </Page.Part>
    <Page.Part title={isPerson(of) ? "Model sheet, from all sides" : "All sides"}>
      {of.looks.map((look) => (
        <Sheet key={look.scenes.at(0)?.script} of={of} look={look} />
      ))}
    </Page.Part>
  </>
);

const Sheet = ({ of, look }: { of: Subject; look: Dressed }): ReactElement | undefined => {
  const { sheet } = useStudio();
  const [src, find] = useState<string>();
  const { drawn, scenes } = look;
  const { words } = look.look;
  useEffect(() => {
    if (!drawn) return undefined;
    let isHere = true;
    const read = async (): Promise<void> => {
      const found = await sheet(drawn, of.id);
      if (isHere) find(found);
    };
    void read().catch(() => undefined);
    return () => {
      isHere = false;
    };
  }, [sheet, drawn, of.id]);
  if (!drawn) return undefined;
  return (
    <figure {...stylex.props(styles.card)}>
      <img src={src} alt={`${of.name} from four sides`} {...stylex.props(styles.sheet)} />
      <figcaption {...stylex.props(styles.foot)}>
        <div {...stylex.props(styles.words)}>
          <Text look="note">{inScenes(scenes)}</Text>
          {words === undefined ? undefined : <Text>{words}</Text>}
        </div>
        {words === undefined ? undefined : <Copy text={words} label="Copy the words" />}
      </figcaption>
    </figure>
  );
};
