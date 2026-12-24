import { color, corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode, Ref } from "react";

const styles = stylex.create({
  area: { containerType: "size", display: "grid", placeItems: "center", width: "100%", height: "100%" },
  picture: (shape: number) => ({
    position: "relative",
    width: `min(100cqw, calc(100cqh * ${shape}))`,
    aspectRatio: String(shape),
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
  }),
  bare: { borderRadius: 0, backgroundColor: "#000" },
  whole: { position: "relative", width: "100%", height: "100%" },
});

interface Props {
  /** Width over height, or nothing to fill the place. */
  shape: number | undefined;
  /** Without round corners, on the whole screen. */
  bare?: boolean;
  ref?: Ref<HTMLDivElement>;
  children: ReactNode;
}

/** As large as the place allows, in the shape of the film. */
export const Fit = ({ shape, bare = false, ref, children }: Props): ReactElement => (
  <div {...stylex.props(styles.area)}>
    <div
      ref={ref}
      {...(shape === undefined ? stylex.props(styles.whole) : stylex.props(styles.picture(shape), bare && styles.bare))}
    >
      {children}
    </div>
  </div>
);
