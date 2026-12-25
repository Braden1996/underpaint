import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color } from "../tokens.stylex.ts";
import { useIconSize } from "./room.ts";

/**
 * How far something is. The icon fills as the work goes on, so a list of them reads as progress before anybody reads
 * a word: a broken ring, a ring, a ring that fills, and a full disc with a tick.
 */
export type Progress = "idea" | "waiting" | "going" | "ready" | "done" | "fault";

const RING = 2 * Math.PI * 6;
const PIE = 2 * Math.PI * 1.75;

const styles = stylex.create({
  icon: { flex: "none" },
  idea: { color: color.quiet },
  waiting: { color: color.quiet },
  going: { color: color.going },
  ready: { color: color.ready },
  done: { color: color.accentInk },
  fault: { color: color.fault },
  cut: { stroke: color.sheet },
  low: { opacity: 0.35 },
});

interface Props {
  of: Progress;
  /** From 0 to 1, for what is under way. */
  share?: number;
  /** Said aloud. Leave it out where the words stand beside it. */
  label?: string;
}

export const Status = ({ of, share = of === "ready" ? 0.75 : 0.5, label }: Props): ReactElement => {
  const wide = useIconSize(undefined, 0.7);
  return (
    <svg
      width={wide}
      height={wide}
      viewBox="0 0 14 14"
      fill="none"
      role={label === undefined ? undefined : "img"}
      aria-label={label}
      aria-hidden={label === undefined || undefined}
      {...stylex.props(styles.icon, styles[of])}
    >
      {of === "done" || of === "fault" ? (
        <>
          <circle cx={7} cy={7} r={6.75} fill="currentColor" />
          <path
            d={of === "done" ? "M4.2 7.3 6.2 9.3 9.9 5.1" : "M7 3.9V7.6M7 10V10.05"}
            strokeWidth={1.6}
            strokeLinecap="round"
            strokeLinejoin="round"
            {...stylex.props(styles.cut)}
          />
        </>
      ) : (
        <circle
          cx={7}
          cy={7}
          r={6}
          stroke="currentColor"
          strokeWidth={1.5}
          strokeDasharray={of === "idea" ? `${RING / 24} ${RING / 24}` : undefined}
        />
      )}
      {of === "going" || of === "ready" ? (
        <circle
          cx={7}
          cy={7}
          r={1.75}
          stroke="currentColor"
          strokeWidth={3.5}
          strokeDasharray={`${PIE * share} ${PIE}`}
          transform="rotate(-90 7 7)"
        />
      ) : undefined}
    </svg>
  );
};

/** How much something counts: one, two or three bars. */
export const Weight = ({ of, label }: { of: 1 | 2 | 3; label?: string }): ReactElement => {
  const wide = useIconSize(undefined, 0.7);
  return (
    <svg
      width={wide}
      height={wide}
      viewBox="0 0 14 14"
      fill="currentColor"
      role={label === undefined ? undefined : "img"}
      aria-label={label}
      aria-hidden={label === undefined || undefined}
      {...stylex.props(styles.icon)}
    >
      <rect x={1} y={8} width={3} height={5} rx={1} />
      <rect x={5.5} y={5} width={3} height={8} rx={1} {...stylex.props(of < 2 && styles.low)} />
      <rect x={10} y={2} width={3} height={11} rx={1} {...stylex.props(of < 3 && styles.low)} />
    </svg>
  );
};

/** A share of a whole as a ring, for a count such as 2 of 5. */
export const Ring = ({ share }: { share: number }): ReactElement => {
  const wide = useIconSize(undefined, 0.7);
  return (
    <svg width={wide} height={wide} viewBox="0 0 14 14" fill="none" aria-hidden="true" {...stylex.props(styles.icon)}>
      <circle cx={7} cy={7} r={6} stroke="currentColor" strokeWidth={1.5} {...stylex.props(styles.low)} />
      <circle
        cx={7}
        cy={7}
        r={6}
        stroke="currentColor"
        strokeWidth={1.5}
        strokeLinecap="round"
        strokeDasharray={`${RING * share} ${RING}`}
        transform="rotate(-90 7 7)"
        {...stylex.props(styles.done, share === 0 && styles.low)}
      />
    </svg>
  );
};
