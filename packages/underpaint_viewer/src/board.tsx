import { Icon, Text } from "@underpaint/design";
import { color, corner, motion, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, type Desk, keyAt, named } from "./desk.ts";
import { useMoment } from "./player.ts";
import { iconOf } from "./kinds.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  board: { height: "100%", overflowY: "auto", padding: space.s16, backgroundColor: color.desk },
  shot: { paddingBottom: space.s24 },
  head: { display: "flex", alignItems: "baseline", gap: space.s8, paddingBottom: space.s8 },
  cards: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fill, minmax(min(280px, 100%), 1fr))",
    gap: space.s16,
  },
  card: { display: "block", textAlign: "start", outline: "none" },
  frame: {
    display: "block",
    position: "relative",
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: {
      default: `0 0 0 1px ${color.line}`,
      ":is(button:hover > *)": `0 0 0 1px ${color.edge}`,
      ":is(button:focus-visible > *)": `0 0 0 2px ${color.ink}`,
    },
    transitionProperty: "box-shadow",
    transitionDuration: motion.quick,
  },
  on: { boxShadow: `0 0 0 2px ${color.key}` },
  picture: { width: "100%" },
  words: { display: "flex", gap: space.s8, paddingTop: space.s8, paddingInline: space.s2 },
  kind: { flex: "none", paddingTop: "1px", color: color.quiet },
  text: { flex: "1" },
});

/** Every key frame, large, in the order of the film. */
export const Board = (): ReactElement => {
  const { desk } = useStudio();
  return (
    <div {...stylex.props(styles.board)}>
      {desk.shots.map((shot) => {
        const plan = desk.scene.shots.find((one) => one.id === shot.id);
        return (
          <section key={shot.id} aria-label={named(shot.id)} {...stylex.props(styles.shot)}>
            <div {...stylex.props(styles.head)}>
              <Text as="h2" look="head">
                {named(shot.id)}
              </Text>
              <Text as="span" look="note">
                {`${named(plan?.size ?? "")}, ${plan?.lens ?? 35} mm, ${(shot.end - shot.start).toFixed(1)} s`}
              </Text>
            </div>
            <div {...stylex.props(styles.cards)}>
              {desk.keys.map((key, at) => (key.shot === shot.id ? <Card key={key.film} desk={desk} at={at} /> : null))}
            </div>
          </section>
        );
      })}
    </div>
  );
};

const Card = ({ desk, at }: { desk: Desk; at: number }): ReactElement | undefined => {
  const { player, go } = useStudio();
  const now = useMoment(player, (time) => keyAt(desk, time) === at);
  const key = desk.keys[at];
  if (!key) return undefined;
  const [wide, high] = desk.scene.picture;
  return (
    <button
      type="button"
      aria-current={now || undefined}
      onClick={() => {
        go(key.film, { kind: "key", at });
      }}
      {...stylex.props(styles.card)}
    >
      <span {...stylex.props(styles.frame, now && styles.on)}>
        <img
          src={desk.stills[at]}
          alt={key.why}
          loading="lazy"
          style={{ aspectRatio: `${wide} / ${high}` }}
          {...stylex.props(styles.picture)}
        />
      </span>
      <span {...stylex.props(styles.words)}>
        <span {...stylex.props(styles.kind)}>
          <Icon name={iconOf[key.kind]} />
        </span>
        <span {...stylex.props(styles.text)}>
          <Text as="span" look="strong">
            {key.why}
          </Text>
        </span>
        <Text as="span" look="time">
          {clock(key.film)}
        </Text>
      </span>
    </button>
  );
};
