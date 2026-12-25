import { Card } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { saidBy, wordsOf } from "../library.ts";
import type { Scene } from "../movie.ts";
import { useStudio } from "../studio.ts";
import { Said } from "./library.tsx";
import { Frames } from "./pictures.tsx";

const styles = stylex.create({
  body: {
    display: "flex",
    flexDirection: "column",
    gap: space.s12,
    paddingInline: space.s12,
    paddingBottom: space.s12,
  },
});

/** Where and when a scene happens, with the pictures of its place and its sky. */
export const SettingCard = ({ scene }: { scene: Scene }): ReactElement | undefined => {
  const { library } = useStudio().movie;
  const where = library?.places.find((one) => one.scene === scene.script);
  const words = where ? [...wordsOf(where.setting), ...(where.style ? saidBy(where.style) : [])] : [];
  const pictures = [...(where?.setting.pictures ?? []), ...(where?.style?.pictures ?? [])];
  if (words.length + pictures.length === 0) return undefined;
  return (
    <Card.Root title="Where and when">
      <div {...stylex.props(styles.body)}>
        <Said of={words} />
        <Frames of={pictures} />
      </div>
    </Card.Root>
  );
};
