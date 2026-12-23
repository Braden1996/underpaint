import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, use } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { Room } from "../icons/room.ts";

const styles = stylex.create({
  slot: (room: number) => ({
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: `${room}px`,
    height: `${room}px`,
  }),
});

/** Whatever stands before words to say what they are about: an icon by its name, a status, a face, a small picture. */
export type Adorned = IconName | ReactElement;

interface Props {
  /** Pixels across. Without it the adornment takes the room of the one that it stands in. */
  room?: number | undefined;
  of?: Adorned | undefined;
  children?: ReactNode;
}

/**
 * The place of an adornment. A row, a chip, a tab or a menu says once how large it is, and whatever is put into it takes
 * its size from here. A face fills the place, and an icon keeps some air round it.
 */
export const Adornment = ({ room, of, children }: Props): ReactElement => {
  const around = use(Room);
  const own = room ?? around;
  return (
    <span {...stylex.props(styles.slot(own))}>
      <Room value={own}>{typeof of === "string" ? <Icon name={of} /> : (of ?? children)}</Room>
    </span>
  );
};
