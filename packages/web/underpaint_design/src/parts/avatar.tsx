import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, use } from "react";

import { Icon } from "../icons/icon.tsx";
import { Room } from "../icons/room.ts";
import type { IconName } from "../icons/shapes.ts";
import { color, corner } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: (wide: number) => ({
    position: "relative",
    display: "block",
    flex: "none",
    width: `${wide}px`,
    height: `${wide}px`,
  }),
  face: {
    display: "grid",
    placeItems: "center",
    width: "100%",
    height: "100%",
    borderRadius: corner.round,
    overflow: "hidden",
    lineHeight: 1,
    fontWeight: 600,
    letterSpacing: 0,
  },
  square: { borderRadius: "28%" },
  tint: (hue: number) => ({
    backgroundColor: `oklch(${color.personFill} ${hue})`,
    color: `oklch(${color.personInk} ${hue})`,
  }),
  ground: { backgroundColor: color.ground, color: color.body },
  letter: (wide: number) => ({ fontSize: `${Math.round(wide * 0.52)}px` }),
  picture: { width: "100%", height: "100%", objectFit: "cover" },
  /** A picture from head to foot, of which only the face shows. */
  near: { objectPosition: "50% 0", scale: "3.4", transformOrigin: "50% 3%" },
  /** Room for the badge is cut out of the face, so that it stands on any ground. */
  cut: (from: number, reach: number) => ({
    maskImage: `radial-gradient(circle ${reach}px at ${from}px ${from}px, transparent 97%, #000)`,
  }),
  badge: (at: number, wide: number) => ({
    position: "absolute",
    top: `${at}px`,
    left: `${at}px`,
    display: "grid",
    placeItems: "center",
    width: `${wide}px`,
    height: `${wide}px`,
  }),
  lead: { color: color.lead },
  crowd: { color: color.crowd },
  thing: { color: color.thing },
  place: { color: color.place },
  plain: {},
  alone: { display: "grid" },
  still: { borderRadius: "22%", backgroundColor: color.well },
  stack: { display: "inline-flex", alignItems: "center", flex: "none" },
  over: { marginLeft: "-6px" },
  apart: { boxShadow: `0 0 0 1.5px ${color.sheet}`, borderRadius: corner.round },
});

/** A small mark at the lower right of a face, by which kinds are told apart at a glance. */
export interface Badge {
  icon: IconName;
  tone: "lead" | "crowd" | "thing" | "place";
}

/** The mark alone, where it names a whole kind. */
export const BadgeIcon = ({ icon, tone }: Badge): ReactElement => (
  <span {...stylex.props(styles.alone, styles[tone])}>
    <Icon name={icon} />
  </span>
);

export interface Face {
  name: string;
  /** The hue of this person everywhere on the desk. A thing has none. */
  hue?: number | undefined;
  /** Only the face or the thing, on a ground that lets the hue through. */
  portrait?: string | undefined;
  /** A picture from head to foot. The avatar shows its face. It comes before the portrait. */
  picture?: string | undefined;
  badge?: Badge | undefined;
}

interface BadgedProps {
  wide: number;
  badge: ReactNode;
  tone?: Badge["tone"] | "plain";
  children: (cut: ReturnType<typeof styles.cut> | undefined) => ReactElement;
}

/** Puts a badge at the lower right, and keeps a thin ring round it free. */
const Badged = ({ wide, badge, tone = "plain", children }: BadgedProps): ReactElement => {
  const own = wide < 40 ? Math.max(9, Math.round(wide * 0.5)) : Math.round(wide * 0.36);
  const at = Math.round(wide * 1.12 - own);
  return (
    <span {...stylex.props(styles.root(wide))}>
      {children(badge === undefined ? undefined : styles.cut(at + own / 2, own / 2 + 1.5))}
      {badge === undefined ? undefined : (
        <span {...stylex.props(styles.badge(at, own), styles[tone])}>
          <Room value={own / 0.7}>{badge}</Room>
        </span>
      )}
    </span>
  );
};

/** Who or what it is: a person in a circle and a thing in a square, with a badge that says which kind of them. */
export const Avatar = ({ name, hue, portrait, picture, badge, width }: Face & { width?: number }): ReactElement => {
  const around = use(Room);
  const wide = width ?? around;
  const src = picture ?? portrait;
  return (
    <Badged
      wide={wide}
      tone={badge?.tone ?? "plain"}
      badge={
        badge && (
          <Icon name={badge.icon} size={wide < 40 ? Math.max(10, Math.round(wide * 0.52)) : Math.round(wide * 0.36)} />
        )
      }
    >
      {(cut) => (
        <span
          {...stylex.props(
            styles.face,
            styles.letter(wide),
            hue === undefined ? [styles.square, styles.ground] : styles.tint(hue),
            cut,
          )}
        >
          {src === undefined ? (
            name.charAt(0)
          ) : (
            <img
              src={src}
              alt=""
              loading="lazy"
              draggable={false}
              {...stylex.props(styles.picture, picture !== undefined && hue !== undefined && styles.near)}
            />
          )}
        </span>
      )}
    </Badged>
  );
};

/** A small picture of a piece of film, with a badge that says how far it is. */
export const Shot = ({ src, badge }: { src: string | undefined; badge?: ReactElement | undefined }): ReactElement => (
  <Badged wide={use(Room)} badge={badge}>
    {(cut) => (
      <span {...stylex.props(styles.face, styles.still, cut)}>
        <img src={src} alt="" loading="lazy" draggable={false} {...stylex.props(styles.picture)} />
      </span>
    )}
  </Badged>
);

/** A few people in the room of one, each cut out of the next. */
export const Avatars = ({ of, width = 18 }: { of: readonly Face[]; width?: number }): ReactElement => (
  <span role="img" aria-label={of.map(({ name }) => name).join(", ")} {...stylex.props(styles.stack)}>
    {of.map((face, at) => (
      <span key={face.name} {...stylex.props(styles.apart, at > 0 && styles.over)}>
        <Avatar {...face} badge={undefined} width={width} />
      </span>
    ))}
  </span>
);
